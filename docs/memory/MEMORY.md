# Memória do Projeto (`docs/memory/`)

Conhecimento operacional, *gotchas* confirmados, restrições externas e ideias adiadas que ajudam agentes e humanos a não repetir investigações ou erros.

## Índice

- [github-gitlab-quirks.md](github-gitlab-quirks.md) — Peculiaridades de tokens, permissões e respostas GraphQL/REST do GitHub e GitLab.
- [windows-build-and-ui.md](windows-build-and-ui.md) — Requisitos de compilação MSVC/Tauri no Windows e cuidados de layout/UX do widget.
- [roadmap-and-ideas.md](roadmap-and-ideas.md) — Funcionalidades discutidas e intencionalmente adiadas após a `v0.1.0`.

## Regras de manutenção

- **Registre aqui:** bugs externos de API, armadilhas de ambiente/build, decisões táticas e contexto que não aparece óbvio no código.
- **Não salve aqui:** tokens, segredos, logs temporários ou explicações que já existem no código/ADRs.
- **Pode e atualize:** quando uma restrição mudar ou uma funcionalidade adiada for implementada, atualize ou remova a entrada correspondente na mesma tarefa para evitar acúmulo de informação obsoleta.
