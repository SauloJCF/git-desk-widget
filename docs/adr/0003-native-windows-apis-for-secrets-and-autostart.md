---
status: accepted
---

# APIs Win32 nativas (`windows-sys`) para segredos e autostart

Tokens de acesso do GitHub/GitLab nunca devem ficar em texto puro em `config.json`. Implementamos tanto o armazenamento de tokens no **Gerenciador de Credenciais do Windows** (`src-tauri/src/secrets.rs` via `CredWriteW`/`CredReadW`/`CredDeleteW`) quanto o autostart (`src-tauri/src/autostart.rs` via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`) diretamente sobre `windows-sys`, que já era dependência do projeto.

## Considered Options

- **Crates de terceiros (`keyring`, `tauri-plugin-autostart`):** descartadas para evitar dependências transitivas extras, manter builds offline triviais e controlar exatamente a migração de tokens legados e os nomes das entradas no Windows.
- **DPAPI criptografado dentro do `config.json`:** funcional, mas o Gerenciador de Credenciais mantém segredos completamente fora do arquivo de configuração e inspecionáveis pelo usuário no próprio Windows.

## Consequences

- `PersistedConfig` em `src-tauri/src/config.rs` marca `github_token`/`gitlab_token` com `skip_serializing`, garantindo que segredos nunca sejam gravados no JSON e migrando automaticamente configs legadas.
- Os módulos mantêm fallbacks *no-op* com `#[cfg(not(windows))]` para não quebrar compilação em outros sistemas.
