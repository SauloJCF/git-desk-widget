# Architecture Decision Records (ADRs)

Decisões arquiteturais importantes do **Git Desk Widget**, numeradas sequencialmente (`NNNN-slug.md`).

## Índice

- [0001 — Tauri v2 + Rust + TypeScript puro para o widget](0001-tauri-v2-vanilla-ts-desktop-widget.md)
- [0002 — Fixação no papel de parede via `Progman` owner + `HWND_BOTTOM`](0002-win32-progman-owner-and-hwnd-bottom-pinning.md)
- [0003 — APIs Win32 nativas (`windows-sys`) para segredos e autostart](0003-native-windows-apis-for-secrets-and-autostart.md)
- [0004 — GraphQL para PRs/MRs abertos e contagem híbrida de merges integrados](0004-graphql-for-open-prs-and-hybrid-merged-counts.md)

## Quando registrar um novo ADR

Crie um ADR somente quando **todos** os três critérios forem verdadeiros:

1. **Difícil de reverter:** mudar depois tem custo alto.
2. **Surpreendente sem contexto:** um leitor futuro se perguntaria "por que fizeram assim?".
3. **Resultado de trade-off real:** havia alternativas viáveis e escolhemos uma por motivos concretos.

## Formato

Mantenha o ADR curto (1 parágrafo costuma bastar). Só adicione `Status`, `Considered Options` ou `Consequences` quando realmente trouxer valor:

```md
---
status: accepted
---

# Título curto da decisão

1–3 frases explicando o contexto, o que decidimos e por quê.
```
