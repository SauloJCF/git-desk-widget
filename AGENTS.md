# AGENTS.md — Git Desk Widget

Widget leve para a área de trabalho do Windows (**Tauri v2 / Rust** + **Vite / TypeScript puro**) que monitora PRs/MRs do **GitHub** e **GitLab (`gitlab.com`)** no Modo Fixado.

## Fronteiras da arquitetura

- **Backend Rust (`src-tauri/src/`):** dono das chamadas HTTP/GraphQL (`providers/`), segredos no Windows Credential Manager (`secrets.rs`), persistência (`config.rs`), fixação Win32 (`desktop_pin.rs`), autostart (`autostart.rs`), system tray e polling de 5 minutos (`lib.rs`).
- **Frontend (`src/`):** camada fina de renderização e estado de UI (`main.ts`, `styles.css`), falando com o Rust via comandos Tauri em `src/api.ts` com contratos espelhados em `src/types.ts` ↔ `src-tauri/src/models.rs`.
- **Idioma:** interface, mensagens voltadas ao usuário e documentação em português (`pt-BR`); commits seguem Conventional Commits em inglês.

## Regras invariantes

- **Segredos apenas no Cofre do Windows:** salve e leia tokens exclusivamente via `secrets.rs`. Mantenha `PersistedConfig` em `config.rs` sem serializar tokens em `config.json`.
- **Privacidade em repositório público:** antes de dar push, revise `git diff` garantindo ausência de tokens, nomes de repositórios privados/corporativos, URLs internas ou credenciais em testes, fixtures, `docs/memory/` ou prints.
- **Contratos sincronizados:** ao alterar qualquer struct IPC em `src-tauri/src/models.rs`, atualize a interface correspondente em `src/types.ts` na mesma mudança.
- **Cobertura de regras de negócio:** adicione testes unitários para toda nova regra em `providers/`, `config.rs`, `secrets.rs` ou `autostart.rs`.
- **Zero dependências desnecessárias:** prefira APIs nativas via `windows-sys` e TypeScript/CSS puro no frontend para preservar o executável compacto (~4,7 MB) e baixo consumo de RAM.
- **Layout com scroll:** todo card filho direto de containers flex com `overflow-y: auto` (`.content`, `.settings-view`) precisa de `flex-shrink: 0`.
- **Versão sincronizada em releases (SemVer):** ao preparar uma tag `vX.Y.Z`, atualize `version` nos 3 arquivos juntos — `package.json`, `src-tauri/Cargo.toml` e `src-tauri/tauri.conf.json` (validado automaticamente pelo workflow de release).

## Fluxo de trabalho (Git & PR)

1. Crie sempre um novo ramo a partir de `main` atualizado (`feat/<slug>`, `fix/<slug>`, `chore/<slug>`, `docs/<slug>`).
2. Antes de commitar, confirme que todas as verificações passam sem warnings:
   - `npm run build` (`tsc && vite build`)
   - `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
   - `cargo test --manifest-path src-tauri/Cargo.toml`
   - `npm run tauri build` (quando alterar bundle, ícones, Win32 ou autostart)
3. Se a tarefa revelou um trade-off arquitetural, um novo termo de domínio ou um *gotcha* recorrente, atualize `docs/adr/`, `GLOSSARY.md` ou `docs/memory/` no mesmo ramo.
4. Envie o ramo e abra um **Pull Request** para `main` preenchendo `.github/pull_request_template.md`. Aguarde os checks do CI e a aprovação antes de fazer merge.

## Ponteiros de contexto

Consulte estes arquivos sob demanda conforme a tarefa:

- **`GLOSSARY.md`** — leia ao nomear conceitos na UI, em código novo ou em PRs para manter o vocabulário canônico do domínio.
- **`docs/adr/`** — leia antes de alterar stack, fixação Win32 (`Progman`/`HWND_BOTTOM`), armazenamento de credenciais/autostart ou escolha GraphQL vs REST. Crie um novo ADR (`NNNN-slug.md`) seguindo `docs/adr/README.md` apenas quando a decisão for difícil de reverter, surpreendente sem contexto e fruto de trade-off real.
- **`docs/memory/MEMORY.md`** — leia ao investigar bugs de API GitHub/GitLab, permissões de token, build MSVC no Windows, UI ou itens adiados do roadmap. Atualize ou pode entradas sempre que aprender ou resolver algo durável.
