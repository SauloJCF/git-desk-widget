---
status: accepted
---

# GraphQL para PRs/MRs abertos e contagem híbrida de merges integrados

Usamos **GraphQL** tanto no GitHub (`api.github.com/graphql`) quanto no GitLab (`gitlab.com/api/graphql`) para consultar os PRs/MRs abertos de cada repositório em **1 única requisição por projeto**, já trazendo autor, revisores, aprovações e status da pipeline (`statusCheckRollup` / `headPipeline`). Para os merges integrados do usuário (`1h`, `2h`, `2d`), fazemos apenas 1 busca global das últimas 48h por plataforma (GraphQL `search` no GitHub, REST `/merge_requests?scope=created_by_me` no GitLab) e calculamos as 3 janelas localmente em Rust.

## Considered Options

- **GitLab REST `/projects/:id/merge_requests` para MRs abertos:** descartado porque a listagem REST do GitLab omite `head_pipeline`, o que forçaria N+1 requisições individuais para descobrir pipelines quebradas.
- **Consultas separadas para `1h`, `2h` e `2d`:** descartadas para economizar chamadas de API e evitar *rate limit*.

## Consequences

- Atualizar vários repositórios em paralelo (`futures::future::join_all`) é rápido e usa poucas chamadas por ciclo de 5 minutos.
- O limite inicial por consulta é de 100 PRs/MRs abertos por repositório e 100 merges nas últimas 48h por plataforma.
