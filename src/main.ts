import "./styles.css";
import { api } from "./api";
import type {
  AppConfig,
  DashboardSnapshot,
  MyPullRequest,
  Provider,
  RemoteRepoSummary,
  RepoConfig,
  RepoMetrics,
} from "./types";

interface UiState {
  view: "dashboard" | "settings";
  pinned: boolean;
  loading: boolean;
  saving: boolean;
  config: AppConfig;
  draftConfig: AppConfig;
  snapshot: DashboardSnapshot | null;
  ghTestMsg: { ok: boolean; text: string } | null;
  glTestMsg: { ok: boolean; text: string } | null;
  pickerProvider: Provider;
  pickerQuery: string;
  pickerLoading: boolean;
  pickerError: string | null;
  pickerResults: RemoteRepoSummary[];
  manualProvider: Provider;
  manualFullName: string;
  manualLabel: string;
}

const defaultConfig: AppConfig = {
  github_token: "",
  gitlab_token: "",
  refresh_interval_minutes: 5,
  merged_only_configured_repos: false,
  pinned_to_desktop: true,
  start_with_windows: false,
  repos: [],
  window_bounds: null,
};

const state: UiState = {
  view: "dashboard",
  pinned: true,
  loading: false,
  saving: false,
  config: { ...defaultConfig },
  draftConfig: { ...defaultConfig },
  snapshot: null,
  ghTestMsg: null,
  glTestMsg: null,
  pickerProvider: "github",
  pickerQuery: "",
  pickerLoading: false,
  pickerError: null,
  pickerResults: [],
  manualProvider: "github",
  manualFullName: "",
  manualLabel: "",
};

const root = document.getElementById("app")!;

// --- Ícones SVG inline (zero dependências externas) ---
const ICONS = {
  refresh: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><polyline points="21 3 21 9 15 9"/></svg>`,
  pinLocked: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>`,
  pinUnlocked: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 9.9-1"/></svg>`,
  settings: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>`,
  github: `<svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor"><path d="M12 .5C5.65.5.5 5.65.5 12c0 5.08 3.29 9.39 7.86 10.91.57.1.78-.25.78-.55v-1.93c-3.2.7-3.87-1.54-3.87-1.54-.52-1.33-1.28-1.69-1.28-1.69-1.05-.71.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.7 1.26 3.36.96.1-.75.4-1.26.73-1.55-2.55-.29-5.23-1.28-5.23-5.69 0-1.26.45-2.29 1.19-3.09-.12-.29-.52-1.47.11-3.06 0 0 .97-.31 3.18 1.18a11.1 11.1 0 0 1 5.79 0c2.21-1.49 3.18-1.18 3.18-1.18.63 1.59.23 2.77.11 3.06.74.8 1.19 1.83 1.19 3.09 0 4.42-2.69 5.39-5.25 5.68.41.36.78 1.06.78 2.13v3.16c0 .31.21.66.79.55A11.51 11.51 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5z"/></svg>`,
  gitlab: `<svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor"><path d="M22.65 14.39L12 22.13 1.35 14.39a.84.84 0 0 1-.3-.94l1.22-3.78 2.44-7.51A.42.42 0 0 1 4.82 2a.43.43 0 0 1 .58 0 .42.42 0 0 1 .11.18l2.44 7.49h8.1l2.44-7.51A.42.42 0 0 1 18.6 2a.43.43 0 0 1 .58 0 .42.42 0 0 1 .11.18l2.44 7.51L23 13.45a.84.84 0 0 1-.35.94z"/></svg>`,
};

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function formatTime(iso?: string | null): string {
  if (!iso) return "--:--";
  const dt = new Date(iso);
  if (Number.isNaN(dt.getTime())) return "--:--";
  return dt.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
}

function cloneConfig(cfg: AppConfig): AppConfig {
  return {
    ...cfg,
    repos: cfg.repos.map((r) => ({ ...r })),
    window_bounds: cfg.window_bounds ? { ...cfg.window_bounds } : null,
  };
}

function renderMyPrItem(pr: MyPullRequest, provider: Provider): string {
  const prefix = provider === "gitlab" ? "!" : "#";
  const statusClass =
    pr.pipeline_status === "failed"
      ? "has-failure"
      : pr.pending_review || pr.changes_requested
        ? "has-pending"
        : "";

  const badges: string[] = [];

  if (pr.pipeline_status === "failed") {
    badges.push(`<span class="badge badge-danger">✕ Pipeline falhou</span>`);
  } else if (pr.pipeline_status === "running") {
    badges.push(`<span class="badge badge-info">◌ Pipeline rodando</span>`);
  } else if (pr.pipeline_status === "success") {
    badges.push(`<span class="badge badge-ok">✓ Pipeline OK</span>`);
  }

  if (pr.changes_requested) {
    badges.push(`<span class="badge badge-orange">✎ Ajustes pedidos</span>`);
  } else if (pr.pending_review) {
    badges.push(`<span class="badge badge-warn">◷ Pendente revisão</span>`);
  } else {
    badges.push(`<span class="badge badge-ok">✓ Aprovado</span>`);
  }

  if (pr.draft) {
    badges.push(`<span class="badge badge-muted">Draft</span>`);
  }

  return `
    <button class="pr-item ${statusClass}" data-open-url="${escapeHtml(pr.url)}" title="${escapeHtml(pr.title)}">
      <div class="pr-title-row">
        <span class="pr-num">${prefix}${pr.number}</span>
        <span class="pr-title">${escapeHtml(pr.title)}</span>
      </div>
      <div class="pr-badges">${badges.join("")}</div>
    </button>
  `;
}

function renderRepoCard(repo: RepoMetrics): string {
  const providerIcon = repo.provider === "github" ? ICONS.github : ICONS.gitlab;
  const mineClass = repo.mine_open > 0 ? "highlight-mine" : "";
  const warnClass = repo.others_without_reviewer > 0 ? "highlight-warn" : "";

  const body = repo.error
    ? `<div class="repo-error">${escapeHtml(repo.error)}</div>`
    : `
      <div class="repo-metrics">
        <div class="metric-box">
          <span class="metric-num">${repo.total_open}</span>
          <span class="metric-lbl">Abertos</span>
        </div>
        <div class="metric-box ${mineClass}">
          <span class="metric-num">${repo.mine_open}</span>
          <span class="metric-lbl">Meus</span>
        </div>
        <div class="metric-box ${warnClass}" title="PRs/MRs de outras pessoas sem revisor atribuído">
          <span class="metric-num">${repo.others_without_reviewer}</span>
          <span class="metric-lbl">Sem revisor</span>
        </div>
      </div>
      ${
        repo.my_prs.length > 0
          ? `
            <div class="my-prs">
              <div class="my-prs-heading">Meus ${repo.provider === "gitlab" ? "MRs" : "PRs"} abertos</div>
              ${repo.my_prs.map((pr) => renderMyPrItem(pr, repo.provider)).join("")}
            </div>
          `
          : ""
      }
    `;

  return `
    <div class="repo-card">
      <div class="repo-top">
        <button class="repo-title-btn" data-open-url="${escapeHtml(repo.repo_url)}" title="${escapeHtml(repo.full_name)}">
          <span class="provider-badge ${repo.provider}">${providerIcon}</span>
          <span class="repo-name">${escapeHtml(repo.display_name)}</span>
        </button>
      </div>
      ${body}
    </div>
  `;
}

function renderDashboard(): string {
  const hasTokens =
    state.config.github_token.trim().length > 0 ||
    state.config.gitlab_token.trim().length > 0;
  const hasRepos = state.config.repos.length > 0;

  if (!hasTokens && !hasRepos) {
    return `
      <div class="empty-state">
        <h3>Bem-vindo ao Git Desk Widget</h3>
        <p>Configure seus tokens do GitHub e/ou GitLab e escolha os repositórios para começar a acompanhar seus PRs e MRs direto na área de trabalho.</p>
        <button class="btn btn-primary" id="btn-empty-setup">Configurar agora</button>
      </div>
    `;
  }

  const snap = state.snapshot;
  const m1h = snap?.merged.last_1h ?? 0;
  const m2h = snap?.merged.last_2h ?? 0;
  const m2d = snap?.merged.last_2d ?? 0;

  const warningsHtml =
    snap && snap.warnings.length > 0
      ? `<div class="warnings">${snap.warnings
          .map((w) => `<div class="warning-item">${escapeHtml(w)}</div>`)
          .join("")}</div>`
      : "";

  const reposHtml = !hasRepos
    ? `
      <div class="empty-state">
        <h3>Nenhum repositório selecionado</h3>
        <p>Abra as configurações para escolher projetos do GitHub e do GitLab.</p>
        <button class="btn btn-primary" id="btn-empty-setup">Adicionar repositórios</button>
      </div>
    `
    : snap
      ? `<div class="repos-list">${snap.repos.map(renderRepoCard).join("")}</div>`
      : `<div class="empty-state"><p>Carregando repositórios...</p></div>`;

  return `
    <div class="content">
      <div class="merged-card">
        <div class="section-label">
          <span>Meus merges integrados</span>
          <span>${state.config.merged_only_configured_repos ? "Repos listados" : "Todas as contas"}</span>
        </div>
        <div class="merged-grid">
          <div class="merged-pill">
            <div class="merged-value ${m1h === 0 ? "zero" : ""}">${m1h}</div>
            <div class="merged-caption">Última 1h</div>
          </div>
          <div class="merged-pill">
            <div class="merged-value ${m2h === 0 ? "zero" : ""}">${m2h}</div>
            <div class="merged-caption">Últimas 2h</div>
          </div>
          <div class="merged-pill">
            <div class="merged-value ${m2d === 0 ? "zero" : ""}">${m2d}</div>
            <div class="merged-caption">Últimos 2 dias</div>
          </div>
        </div>
      </div>
      ${warningsHtml}
      ${reposHtml}
    </div>
  `;
}

function renderSettings(): string {
  const draft = state.draftConfig;

  const existingSet = new Set(
    draft.repos.map((r) => `${r.provider}:${r.full_name.toLowerCase()}`),
  );

  const configuredReposHtml =
    draft.repos.length === 0
      ? `<div style="font-size:11px;color:var(--text-muted)">Nenhum repositório adicionado ainda.</div>`
      : `<div class="configured-repos">${draft.repos
          .map(
            (r, idx) => `
          <div class="configured-repo-row">
            <div class="configured-repo-info">
              <span class="provider-badge ${r.provider}">${r.provider === "github" ? ICONS.github : ICONS.gitlab}</span>
              <span class="configured-repo-name" title="${escapeHtml(r.full_name)}">${escapeHtml(r.label ? `${r.label} (${r.full_name})` : r.full_name)}</span>
            </div>
            <button class="btn btn-danger-ghost" data-remove-repo="${idx}" title="Remover">✕</button>
          </div>
        `,
          )
          .join("")}</div>`;

  const pickerResultsHtml = state.pickerError
    ? `<div class="test-status err">${escapeHtml(state.pickerError)}</div>`
    : state.pickerResults.length > 0
      ? `<div class="remote-results">${state.pickerResults
          .map((item) => {
            const key = `${item.provider}:${item.full_name.toLowerCase()}`;
            const added = existingSet.has(key);
            return `
              <div class="remote-item">
                <span class="remote-item-name" title="${escapeHtml(item.full_name)}">${escapeHtml(item.full_name)}</span>
                <button class="btn btn-sm ${added ? "" : "btn-primary"}" data-pick-provider="${item.provider}" data-pick-name="${escapeHtml(item.full_name)}" ${added ? "disabled" : ""}>
                  ${added ? "Adicionado" : "+"}
                </button>
              </div>
            `;
          })
          .join("")}</div>`
      : "";

  return `
    <div class="settings-view">
      <div class="settings-section">
        <h4>Tokens de Acesso</h4>

        <div class="field">
          <label for="input-gh-token">GitHub Personal Access Token (escopo: repo)</label>
          <div class="input-row">
            <input id="input-gh-token" type="password" placeholder="ghp_... ou github_pat_..." value="${escapeHtml(draft.github_token)}" />
            <button class="btn btn-sm" id="btn-test-gh">Testar</button>
          </div>
          ${
            state.ghTestMsg
              ? `<div class="test-status ${state.ghTestMsg.ok ? "ok" : "err"}">${escapeHtml(state.ghTestMsg.text)}</div>`
              : ""
          }
        </div>

        <div class="field">
          <label for="input-gl-token">GitLab.com Personal Access Token (escopo: read_api)</label>
          <div class="input-row">
            <input id="input-gl-token" type="password" placeholder="glpat-..." value="${escapeHtml(draft.gitlab_token)}" />
            <button class="btn btn-sm" id="btn-test-gl">Testar</button>
          </div>
          ${
            state.glTestMsg
              ? `<div class="test-status ${state.glTestMsg.ok ? "ok" : "err"}">${escapeHtml(state.glTestMsg.text)}</div>`
              : ""
          }
        </div>
      </div>

      <div class="settings-section">
        <h4>Repositórios Monitorados (${draft.repos.length})</h4>
        ${configuredReposHtml}

        <div class="field" style="margin-top:4px;">
          <label>Adicionar manualmente</label>
          <div class="input-row">
            <select id="select-manual-provider" style="width:95px;flex-shrink:0;">
              <option value="github" ${state.manualProvider === "github" ? "selected" : ""}>GitHub</option>
              <option value="gitlab" ${state.manualProvider === "gitlab" ? "selected" : ""}>GitLab</option>
            </select>
            <input id="input-manual-repo" type="text" placeholder="owner/repo ou grupo/projeto" value="${escapeHtml(state.manualFullName)}" />
          </div>
          <div class="input-row">
            <input id="input-manual-label" type="text" placeholder="Apelido opcional (ex: API Core)" value="${escapeHtml(state.manualLabel)}" />
            <button class="btn btn-sm btn-primary" id="btn-add-manual">+ Adicionar</button>
          </div>
        </div>

        <div class="remote-picker">
          <label style="font-size:11px;color:var(--text-muted)">Ou buscar da sua conta</label>
          <div class="input-row">
            <select id="select-picker-provider" style="width:95px;flex-shrink:0;">
              <option value="github" ${state.pickerProvider === "github" ? "selected" : ""}>GitHub</option>
              <option value="gitlab" ${state.pickerProvider === "gitlab" ? "selected" : ""}>GitLab</option>
            </select>
            <input id="input-picker-query" type="text" placeholder="Filtrar nome..." value="${escapeHtml(state.pickerQuery)}" />
            <button class="btn btn-sm" id="btn-fetch-remote" ${state.pickerLoading ? "disabled" : ""}>
              ${state.pickerLoading ? "..." : "Buscar"}
            </button>
          </div>
          ${pickerResultsHtml}
        </div>
      </div>

      <div class="settings-section">
        <h4>Preferências</h4>
        <div class="field">
          <label for="input-interval">Atualização automática (minutos)</label>
          <input id="input-interval" type="number" min="1" max="120" value="${draft.refresh_interval_minutes}" />
        </div>
        <label class="checkbox-row">
          <input id="check-merged-only" type="checkbox" ${draft.merged_only_configured_repos ? "checked" : ""} />
          <span>Contar merges integrados apenas dos repos listados</span>
        </label>
        <label class="checkbox-row">
          <input id="check-autostart" type="checkbox" ${draft.start_with_windows ? "checked" : ""} />
          <span>Iniciar automaticamente com o Windows</span>
        </label>
      </div>
    </div>

    <div class="settings-footer">
      <button class="btn" id="btn-cancel-settings">Cancelar</button>
      <button class="btn btn-primary" id="btn-save-settings" ${state.saving ? "disabled" : ""}>
        ${state.saving ? "Salvando..." : "Salvar e atualizar"}
      </button>
    </div>
  `;
}

function render() {
  const isSettings = state.view === "settings";
  const canDrag = !state.pinned;

  root.innerHTML = `
    <div class="widget ${state.pinned ? "pinned" : "unlocked"}">
      <div class="header ${canDrag ? "draggable" : ""}" id="drag-header">
        <div class="brand">
          <span class="brand-dot ${state.loading ? "loading" : ""}"></span>
          <span class="brand-title">${isSettings ? "Configurações" : "Git Desk"}</span>
          ${!isSettings ? `<span class="updated-at">${formatTime(state.snapshot?.updated_at)}</span>` : ""}
        </div>
        <div class="header-actions">
          ${
            !isSettings
              ? `<button class="icon-btn ${state.loading ? "spin" : ""}" id="btn-refresh" title="Atualizar agora" ${state.loading ? "disabled" : ""}>${ICONS.refresh}</button>`
              : ""
          }
          <button class="icon-btn ${!state.pinned ? "active" : ""}" id="btn-toggle-pin" title="${state.pinned ? "Destravar para mover/redimensionar" : "Fixar no papel de parede"}">
            ${state.pinned ? ICONS.pinLocked : ICONS.pinUnlocked}
          </button>
          <button class="icon-btn ${isSettings ? "active" : ""}" id="btn-toggle-settings" title="Configurações">
            ${ICONS.settings}
          </button>
        </div>
      </div>

      ${
        !state.pinned && !isSettings
          ? `
            <div class="unlock-banner">
              <span>Arraste o topo para mover</span>
              <button id="btn-banner-pin">Fixar no desktop</button>
            </div>
          `
          : ""
      }

      ${isSettings ? renderSettings() : renderDashboard()}
    </div>
  `;

  bindEvents();
}

function bindEvents() {
  // Arrastar janela quando destravada
  const dragHeader = document.getElementById("drag-header");
  if (dragHeader && !state.pinned) {
    dragHeader.addEventListener("mousedown", (e) => {
      if ((e.target as HTMLElement).closest("button")) return;
      api.startDragging().catch(console.error);
    });
  }

  document.getElementById("btn-refresh")?.addEventListener("click", () => {
    void triggerRefresh();
  });

  document.getElementById("btn-toggle-pin")?.addEventListener("click", () => {
    void togglePinned(!state.pinned);
  });

  document.getElementById("btn-banner-pin")?.addEventListener("click", () => {
    void togglePinned(true);
  });

  document.getElementById("btn-toggle-settings")?.addEventListener("click", () => {
    if (state.view === "settings") {
      state.view = "dashboard";
      render();
    } else {
      void openSettingsView();
    }
  });

  document.getElementById("btn-empty-setup")?.addEventListener("click", () => {
    void openSettingsView();
  });

  // Abrir links externos no navegador padrão
  root.querySelectorAll<HTMLElement>("[data-open-url]").forEach((el) => {
    el.addEventListener("click", () => {
      const url = el.dataset.openUrl;
      if (url) {
        api.openExternalUrl(url).catch(console.error);
      }
    });
  });

  if (state.view === "settings") {
    bindSettingsEvents();
  }
}

function bindSettingsEvents() {
  const ghInput = document.getElementById("input-gh-token") as HTMLInputElement | null;
  const glInput = document.getElementById("input-gl-token") as HTMLInputElement | null;
  const intervalInput = document.getElementById("input-interval") as HTMLInputElement | null;
  const mergedOnlyCheck = document.getElementById("check-merged-only") as HTMLInputElement | null;
  const autostartCheck = document.getElementById("check-autostart") as HTMLInputElement | null;
  const manualProviderSel = document.getElementById("select-manual-provider") as HTMLSelectElement | null;
  const manualRepoInput = document.getElementById("input-manual-repo") as HTMLInputElement | null;
  const manualLabelInput = document.getElementById("input-manual-label") as HTMLInputElement | null;
  const pickerProviderSel = document.getElementById("select-picker-provider") as HTMLSelectElement | null;
  const pickerQueryInput = document.getElementById("input-picker-query") as HTMLInputElement | null;

  ghInput?.addEventListener("input", () => {
    state.draftConfig.github_token = ghInput.value;
    state.ghTestMsg = null;
  });

  glInput?.addEventListener("input", () => {
    state.draftConfig.gitlab_token = glInput.value;
    state.glTestMsg = null;
  });

  intervalInput?.addEventListener("input", () => {
    const val = Number.parseInt(intervalInput.value, 10);
    state.draftConfig.refresh_interval_minutes = Number.isFinite(val) && val >= 1 ? val : 5;
  });

  mergedOnlyCheck?.addEventListener("change", () => {
    state.draftConfig.merged_only_configured_repos = mergedOnlyCheck.checked;
  });

  autostartCheck?.addEventListener("change", () => {
    state.draftConfig.start_with_windows = autostartCheck.checked;
  });

  manualProviderSel?.addEventListener("change", () => {
    state.manualProvider = manualProviderSel.value as Provider;
  });

  manualRepoInput?.addEventListener("input", () => {
    state.manualFullName = manualRepoInput.value;
  });

  manualLabelInput?.addEventListener("input", () => {
    state.manualLabel = manualLabelInput.value;
  });

  pickerProviderSel?.addEventListener("change", () => {
    state.pickerProvider = pickerProviderSel.value as Provider;
    state.pickerResults = [];
    state.pickerError = null;
    render();
  });

  pickerQueryInput?.addEventListener("input", () => {
    state.pickerQuery = pickerQueryInput.value;
  });

  document.getElementById("btn-test-gh")?.addEventListener("click", async () => {
    state.ghTestMsg = { ok: true, text: "Testando..." };
    render();
    const res = await api.testConnection("github", state.draftConfig.github_token);
    state.ghTestMsg = res.ok
      ? { ok: true, text: `Conectado como @${res.username}` }
      : { ok: false, text: res.error || "Falha na autenticação" };
    render();
  });

  document.getElementById("btn-test-gl")?.addEventListener("click", async () => {
    state.glTestMsg = { ok: true, text: "Testando..." };
    render();
    const res = await api.testConnection("gitlab", state.draftConfig.gitlab_token);
    state.glTestMsg = res.ok
      ? { ok: true, text: `Conectado como @${res.username}` }
      : { ok: false, text: res.error || "Falha na autenticação" };
    render();
  });

  document.getElementById("btn-add-manual")?.addEventListener("click", () => {
    const fullName = state.manualFullName.trim().replace(/^\/+|\/+$/g, "");
    if (!fullName || !fullName.includes("/")) {
      return;
    }
    const label = state.manualLabel.trim();
    addDraftRepo({
      provider: state.manualProvider,
      full_name: fullName,
      label: label.length > 0 ? label : null,
    });
    state.manualFullName = "";
    state.manualLabel = "";
    render();
  });

  document.getElementById("btn-fetch-remote")?.addEventListener("click", async () => {
    const token =
      state.pickerProvider === "github"
        ? state.draftConfig.github_token
        : state.draftConfig.gitlab_token;

    state.pickerLoading = true;
    state.pickerError = null;
    render();

    try {
      state.pickerResults = await api.listRemoteRepos(
        state.pickerProvider,
        token,
        state.pickerQuery,
      );
      if (state.pickerResults.length === 0) {
        state.pickerError = "Nenhum repositório encontrado.";
      }
    } catch (err) {
      state.pickerError = String(err);
      state.pickerResults = [];
    } finally {
      state.pickerLoading = false;
      render();
    }
  });

  root.querySelectorAll<HTMLButtonElement>("[data-pick-name]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const provider = btn.dataset.pickProvider as Provider;
      const fullName = btn.dataset.pickName;
      if (!fullName) return;
      addDraftRepo({ provider, full_name: fullName, label: null });
      render();
    });
  });

  root.querySelectorAll<HTMLButtonElement>("[data-remove-repo]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const idx = Number.parseInt(btn.dataset.removeRepo || "-1", 10);
      if (idx >= 0 && idx < state.draftConfig.repos.length) {
        state.draftConfig.repos.splice(idx, 1);
        render();
      }
    });
  });

  document.getElementById("btn-cancel-settings")?.addEventListener("click", () => {
    state.view = "dashboard";
    render();
  });

  document.getElementById("btn-save-settings")?.addEventListener("click", async () => {
    state.saving = true;
    render();
    try {
      const saved = cloneConfig(state.draftConfig);
      const snapshot = await api.saveConfig(saved);
      state.config = saved;
      state.snapshot = snapshot;
      state.view = "dashboard";
    } catch (err) {
      alert(`Erro ao salvar configurações: ${err}`);
    } finally {
      state.saving = false;
      render();
    }
  });
}

function addDraftRepo(repo: RepoConfig) {
  const exists = state.draftConfig.repos.some(
    (r) =>
      r.provider === repo.provider &&
      r.full_name.toLowerCase() === repo.full_name.toLowerCase(),
  );
  if (!exists) {
    state.draftConfig.repos.push(repo);
  }
}

async function openSettingsView() {
  state.draftConfig = cloneConfig(state.config);
  state.ghTestMsg = null;
  state.glTestMsg = null;
  state.pickerResults = [];
  state.pickerError = null;
  state.view = "settings";
  if (state.pinned) {
    await togglePinned(false);
  }
  render();
}

async function togglePinned(nextPinned: boolean) {
  try {
    state.pinned = await api.setPinnedMode(nextPinned);
  } catch (err) {
    console.error("Erro ao alterar fixação:", err);
  }
  render();
}

async function triggerRefresh() {
  if (state.loading) return;
  state.loading = true;
  render();
  try {
    state.snapshot = await api.refreshDashboard();
  } catch (err) {
    console.error("Erro ao atualizar painel:", err);
  } finally {
    state.loading = false;
    render();
  }
}

async function bootstrap() {
  const [cfg, pinned, cached] = await Promise.all([
    api.getConfig(),
    api.getPinnedMode(),
    api.getCachedSnapshot(),
  ]);

  state.config = cfg;
  state.draftConfig = cloneConfig(cfg);
  state.pinned = pinned;
  state.snapshot = cached;

  render();

  await api.onDashboardUpdated((snapshot) => {
    state.snapshot = snapshot;
    state.loading = false;
    render();
  });

  await api.onPinModeChanged((newPinned) => {
    state.pinned = newPinned;
    render();
  });

  await api.onOpenSettings(() => {
    void openSettingsView();
  });

  // Se já tem tokens mas o snapshot ainda não chegou, dispara refresh inicial
  if (
    !state.snapshot &&
    (cfg.github_token.trim().length > 0 || cfg.gitlab_token.trim().length > 0)
  ) {
    void triggerRefresh();
  }
}

void bootstrap();
