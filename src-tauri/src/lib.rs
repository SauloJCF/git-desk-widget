mod autostart;
mod config;
mod desktop_pin;
mod models;
mod providers;
mod secrets;

use crate::models::{
    AppConfig, ConnectionTestResult, DashboardSnapshot, Provider, RemoteRepoSummary, WindowBounds,
};
use reqwest::Client;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State};
use tokio::sync::RwLock;

struct AppState {
    config: RwLock<AppConfig>,
    last_snapshot: RwLock<Option<DashboardSnapshot>>,
    http: Client,
}

#[tauri::command]
async fn get_config(state: State<'_, Arc<AppState>>) -> Result<AppConfig, String> {
    Ok(state.config.read().await.clone())
}

#[tauri::command]
async fn save_app_config(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    mut new_config: AppConfig,
) -> Result<DashboardSnapshot, String> {
    if new_config.refresh_interval_minutes < 1 {
        new_config.refresh_interval_minutes = 5;
    }

    // Preserva as dimensões/posição atuais da janela se o frontend não enviou
    if new_config.window_bounds.is_none() {
        new_config.window_bounds = state.config.read().await.window_bounds.clone();
    }

    config::save_config(&app, &new_config)?;
    autostart::set_autostart(new_config.start_with_windows)?;
    *state.config.write().await = new_config.clone();

    let snapshot = providers::fetch_dashboard(&state.http, &new_config).await;
    *state.last_snapshot.write().await = Some(snapshot.clone());
    let _ = app.emit("dashboard-updated", &snapshot);

    Ok(snapshot)
}

#[tauri::command]
async fn get_cached_snapshot(
    state: State<'_, Arc<AppState>>,
) -> Result<Option<DashboardSnapshot>, String> {
    Ok(state.last_snapshot.read().await.clone())
}

#[tauri::command]
async fn refresh_dashboard(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<DashboardSnapshot, String> {
    let cfg = state.config.read().await.clone();
    let snapshot = providers::fetch_dashboard(&state.http, &cfg).await;
    *state.last_snapshot.write().await = Some(snapshot.clone());
    let _ = app.emit("dashboard-updated", &snapshot);
    Ok(snapshot)
}

#[tauri::command]
async fn test_connection(
    state: State<'_, Arc<AppState>>,
    provider: Provider,
    token: String,
) -> Result<ConnectionTestResult, String> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return Ok(ConnectionTestResult {
            ok: false,
            username: None,
            error: Some("Informe um token antes de testar.".to_string()),
        });
    }

    let result = match provider {
        Provider::Github => providers::github::fetch_username(&state.http, trimmed).await,
        Provider::Gitlab => providers::gitlab::fetch_username(&state.http, trimmed).await,
    };

    match result {
        Ok(username) => Ok(ConnectionTestResult {
            ok: true,
            username: Some(username),
            error: None,
        }),
        Err(error) => Ok(ConnectionTestResult {
            ok: false,
            username: None,
            error: Some(error),
        }),
    }
}

#[tauri::command]
async fn list_remote_repos(
    state: State<'_, Arc<AppState>>,
    provider: Provider,
    token: String,
    query: String,
) -> Result<Vec<RemoteRepoSummary>, String> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return Err("Informe um token válido primeiro.".to_string());
    }

    match provider {
        Provider::Github => providers::github::list_repos(&state.http, trimmed, &query).await,
        Provider::Gitlab => providers::gitlab::list_repos(&state.http, trimmed, &query).await,
    }
}

#[tauri::command]
async fn set_pinned_mode(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    pinned: bool,
) -> Result<bool, String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "Janela principal não encontrada.".to_string())?;

    desktop_pin::set_desktop_pinned(&window, pinned)?;

    let mut cfg = state.config.write().await;
    cfg.pinned_to_desktop = pinned;

    // Ao fixar novamente, salva posição e tamanho atuais da janela
    if pinned {
        if let (Ok(pos), Ok(size)) = (window.outer_position(), window.outer_size()) {
            cfg.window_bounds = Some(WindowBounds {
                x: pos.x,
                y: pos.y,
                width: size.width,
                height: size.height,
            });
        }
    }

    let _ = config::save_config(&app, &cfg);
    let _ = app.emit("pin-mode-changed", pinned);
    Ok(pinned)
}

#[tauri::command]
fn get_pinned_mode() -> bool {
    desktop_pin::is_desktop_pinned()
}

#[tauri::command]
async fn save_window_bounds(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "Janela principal não encontrada.".to_string())?;

    if let (Ok(pos), Ok(size)) = (window.outer_position(), window.outer_size()) {
        let mut cfg = state.config.write().await;
        cfg.window_bounds = Some(WindowBounds {
            x: pos.x,
            y: pos.y,
            width: size.width,
            height: size.height,
        });
        config::save_config(&app, &cfg)?;
    }
    Ok(())
}

fn setup_tray(app: &AppHandle, state: Arc<AppState>) -> tauri::Result<()> {
    let refresh_item = MenuItem::with_id(app, "refresh", "Atualizar agora", true, None::<&str>)?;
    let unlock_item = MenuItem::with_id(
        app,
        "unlock",
        "Destravar / Mover widget",
        true,
        None::<&str>,
    )?;
    let pin_item = MenuItem::with_id(
        app,
        "pin",
        "Fixar no papel de parede",
        true,
        None::<&str>,
    )?;
    let settings_item = MenuItem::with_id(app, "settings", "Configurações", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &refresh_item,
            &unlock_item,
            &pin_item,
            &settings_item,
            &sep,
            &quit_item,
        ],
    )?;

    let state_for_menu = Arc::clone(&state);

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .tooltip("Git Desk Widget")
        .show_menu_on_left_click(false)
        .on_menu_event(move |app_handle, event| match event.id.as_ref() {
            "refresh" => {
                let app_clone = app_handle.clone();
                let st = Arc::clone(&state_for_menu);
                tauri::async_runtime::spawn(async move {
                    let cfg = st.config.read().await.clone();
                    let snapshot = providers::fetch_dashboard(&st.http, &cfg).await;
                    *st.last_snapshot.write().await = Some(snapshot.clone());
                    let _ = app_clone.emit("dashboard-updated", &snapshot);
                });
            }
            "unlock" => {
                if let Some(win) = app_handle.get_webview_window("main") {
                    let _ = desktop_pin::set_desktop_pinned(&win, false);
                    let _ = app_handle.emit("pin-mode-changed", false);
                }
            }
            "pin" => {
                if let Some(win) = app_handle.get_webview_window("main") {
                    let _ = desktop_pin::set_desktop_pinned(&win, true);
                    let _ = app_handle.emit("pin-mode-changed", true);
                }
            }
            "settings" => {
                if let Some(win) = app_handle.get_webview_window("main") {
                    let _ = desktop_pin::set_desktop_pinned(&win, false);
                    let _ = app_handle.emit("pin-mode-changed", false);
                    let _ = app_handle.emit("open-settings", ());
                }
            }
            "quit" => {
                app_handle.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(win) = app.get_webview_window("main") {
                    let next_pinned = !desktop_pin::is_desktop_pinned();
                    let _ = desktop_pin::set_desktop_pinned(&win, next_pinned);
                    let _ = app.emit("pin-mode-changed", next_pinned);
                }
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}

/// Loop em background que atualiza o painel automaticamente conforme o intervalo configurado (padrão: 5 min).
fn spawn_polling_loop(app: AppHandle, state: Arc<AppState>) {
    tauri::async_runtime::spawn(async move {
        // Primeira atualização imediata ao iniciar
        {
            let cfg = state.config.read().await.clone();
            let snapshot = providers::fetch_dashboard(&state.http, &cfg).await;
            *state.last_snapshot.write().await = Some(snapshot.clone());
            let _ = app.emit("dashboard-updated", &snapshot);
        }

        loop {
            let interval_mins = state
                .config
                .read()
                .await
                .refresh_interval_minutes
                .max(1);
            tokio::time::sleep(std::time::Duration::from_secs(interval_mins * 60)).await;

            let cfg = state.config.read().await.clone();
            let snapshot = providers::fetch_dashboard(&state.http, &cfg).await;
            *state.last_snapshot.write().await = Some(snapshot.clone());
            let _ = app.emit("dashboard-updated", &snapshot);
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let mut initial_config = config::load_config(app.handle());
            if initial_config.start_with_windows {
                // Garante que o caminho registrado no Windows aponta para o executável atual
                let _ = autostart::set_autostart(true);
            } else if autostart::is_autostart_enabled() {
                initial_config.start_with_windows = true;
            }
            let http = providers::build_http_client()
                .expect("Não foi possível criar cliente HTTP reqwest");

            let state = Arc::new(AppState {
                config: RwLock::new(initial_config.clone()),
                last_snapshot: RwLock::new(None),
                http,
            });

            app.manage(Arc::clone(&state));

            if let Some(window) = app.get_webview_window("main") {
                // Restaura posição e tamanho salvos ou posiciona no canto superior direito
                if let Some(bounds) = &initial_config.window_bounds {
                    let _ = window.set_size(PhysicalSize::new(bounds.width, bounds.height));
                    let _ = window.set_position(PhysicalPosition::new(bounds.x, bounds.y));
                } else if let Ok(Some(monitor)) = window.current_monitor() {
                    let mon_size = monitor.size();
                    let scale = monitor.scale_factor();
                    let win_w = (390.0 * scale) as i32;
                    let margin = (24.0 * scale) as i32;
                    let x = (mon_size.width as i32 - win_w - margin).max(margin);
                    let _ = window.set_position(PhysicalPosition::new(x, margin));
                }

                // Se ainda não há nenhum repositório configurado, inicia destravado para facilitar o setup
                let start_pinned = initial_config.pinned_to_desktop
                    && (!initial_config.github_token.is_empty()
                        || !initial_config.gitlab_token.is_empty());

                let _ = desktop_pin::init_desktop_pin(&window, start_pinned);
            }

            setup_tray(app.handle(), Arc::clone(&state))?;
            spawn_polling_loop(app.handle().clone(), state);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_app_config,
            get_cached_snapshot,
            refresh_dashboard,
            test_connection,
            list_remote_repos,
            set_pinned_mode,
            get_pinned_mode,
            save_window_bounds,
        ])
        .run(tauri::generate_context!())
        .expect("Erro ao executar Git Desk Widget");
}
