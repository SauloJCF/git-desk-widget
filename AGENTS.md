# AGENTS.md — Git Desk Widget

Widget leve para a área de trabalho do Windows (**Tauri v2 / Rust** + **Vite / TypeScript puro**) que monitora PRs/MRs do **GitHub** e **GitLab (`gitlab.com`)** colado no papel de parede.

## Fronteiras da arquitetura

- **Backend Rust (`src-tauri/src/`):** dono de todas as chamadas HTTP/GraphQL (`providers/`), segredos no Windows Credential Manager (`secrets.rs`), persistência (`config.rs`), fixação Win32 (`desktop_pin.rs`), autostart (`autostart.rs`), system tray e polling de 5 minutos (`lib.rs`).
- **Frontend (`src/`):** camada fina de renderização e estado de UI (`main.ts`, `styles.css`), falando com o Rust exclusivamente via comandos Tauri em `src/api.ts` e contratos espelhados em `src/types.ts` ↔ `src-tauri/src/models.rs`.
- **Idioma:** interface, mensagens de erro voltadas ao usuário e documentação ficam em português (`pt-BR`); commits seguem Conventional Commits em inglês.

## Regras invariantes

- **Segredos apenas no Cofre do Windows:** salve e leia tokens exclusivamente via `secrets.rs` (Windows Credential Manager). Mantenha `PersistedConfig` em `config.rs` sem serializar tokens em `config.json`.
- **Contratos sincronizados:** ao alterar qualquer struct IPC em `src-tauri/src/models.rs`, atualize a interface correspondente em `src/types.ts` na mesma mudança.
- **Zero dependências desnecessárias:** prefira APIs nativas via `windows-sys` (já presente) e TypeScript/CSS puro no frontend para preservar o executável compacto (~4,7 MB) e baixo consumo de RAM.
- **Layout com scroll:** todo card filho direto de containers flex com `overflow-y: auto` (`.content`, `.settings-view`) precisa de `flex-shrink: 0` para evitar achatamento vertical.

## Verificação antes de commitar

1. Frontend: `npm run build` (roda `tsc && vite build` — deve finalizar sem erros).
2. Backend: `cargo test --manifest-path src-tauri/Cargo.toml` (todos os testes passando, incluindo round-trips Win32 de credenciais e registro).
3. Release Windows (quando alterar bundle, ícones, Win32 ou autostart): `npm run tauri build`.

## Ponteiros de contexto

Consulte estes diretórios sob demanda conforme a tarefa:

- **`docs/adr/`** — leia antes de alterar stack, estratégia de fixação Win32 (`Progman`/`HWND_BOTTOM`), armazenamento de credenciais/autostart ou escolha GraphQL vs REST. Registre um novo ADR sequencial (`NNNN-slug.md`) seguindo `docs/adr/README.md` apenas quando a decisão for difícil de reverter, surpreendente sem contexto e fruto de trade-off real.
- **`docs/memory/MEMORY.md`** — leia ao investigar bugs de API GitHub/GitLab, permissões de token, build MSVC no Windows ou peculiaridades de UI. Atualize `docs/memory/` ao descobrir novos *gotchas* recorrentes, restrições externas ou fatos duráveis do projeto (e remova entradas obsoletas).
