use serde::{Deserialize, Serialize};

/// Provedor de código suportado pelo widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Github,
    Gitlab,
}

/// Repositório configurado pelo usuário para monitoramento.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoConfig {
    pub provider: Provider,
    /// GitHub: "owner/repo" | GitLab: "group/subgroup/project"
    pub full_name: String,
    /// Rótulo opcional exibido no card (por padrão usa o nome curto do repo).
    #[serde(default)]
    pub label: Option<String>,
}

/// Posição e tamanho salvos da janela do widget na área de trabalho.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Configuração persistida localmente em `%APPDATA%`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub github_token: String,
    #[serde(default)]
    pub gitlab_token: String,
    /// Intervalo de atualização automática em minutos (padrão: 5).
    #[serde(default = "default_refresh_minutes")]
    pub refresh_interval_minutes: u64,
    /// Se verdadeiro, conta merges integrados apenas nos repositórios listados em `repos`.
    #[serde(default)]
    pub merged_only_configured_repos: bool,
    /// Mantém o widget colado no papel de parede ao iniciar.
    #[serde(default = "default_true")]
    pub pinned_to_desktop: bool,
    /// Inicia o widget automaticamente junto com o Windows.
    #[serde(default)]
    pub start_with_windows: bool,
    #[serde(default)]
    pub repos: Vec<RepoConfig>,
    #[serde(default)]
    pub window_bounds: Option<WindowBounds>,
}

fn default_refresh_minutes() -> u64 {
    5
}

fn default_true() -> bool {
    true
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            github_token: String::new(),
            gitlab_token: String::new(),
            refresh_interval_minutes: default_refresh_minutes(),
            merged_only_configured_repos: false,
            pinned_to_desktop: true,
            start_with_windows: false,
            repos: Vec::new(),
            window_bounds: None,
        }
    }
}

/// Estado simplificado do pipeline/CI de um PR ou MR.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PipelineStatus {
    Failed,
    Running,
    Success,
    None,
}

/// Detalhes de um PR/MR aberto pelo próprio usuário.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MyPullRequest {
    pub number: u64,
    pub title: String,
    pub url: String,
    pub draft: bool,
    pub pipeline_status: PipelineStatus,
    pub pending_review: bool,
    pub changes_requested: bool,
    pub updated_at: String,
}

/// Resumo de métricas para um repositório monitorado.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoMetrics {
    pub provider: Provider,
    pub full_name: String,
    pub display_name: String,
    pub repo_url: String,
    pub total_open: usize,
    pub mine_open: usize,
    pub others_without_reviewer: usize,
    pub my_prs: Vec<MyPullRequest>,
    pub error: Option<String>,
}

/// Quantidade de merges do usuário integrados por janela de tempo.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MergedCounts {
    pub last_1h: usize,
    pub last_2h: usize,
    pub last_2d: usize,
}

/// Snapshot completo enviado ao frontend a cada atualização.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSnapshot {
    pub updated_at: String,
    pub github_user: Option<String>,
    pub gitlab_user: Option<String>,
    pub merged: MergedCounts,
    pub repos: Vec<RepoMetrics>,
    pub warnings: Vec<String>,
}

/// Resultado do teste de conexão de um token (GitHub ou GitLab).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionTestResult {
    pub ok: bool,
    pub username: Option<String>,
    pub error: Option<String>,
}

/// Repositório sugerido ao buscar projetos disponíveis na conta do usuário.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteRepoSummary {
    pub provider: Provider,
    pub full_name: String,
    pub description: Option<String>,
    pub private: bool,
}
