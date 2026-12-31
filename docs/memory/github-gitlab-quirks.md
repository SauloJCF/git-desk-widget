# Peculiaridades de GitHub e GitLab

## GitHub

- **Fine-grained PAT vs conta pessoal colaboradora:** tokens *Fine-grained* (`github_pat_...`) só enxergam repositórios da conta do próprio usuário ou de **Organizations**. Quando um repositório privado pertence a **outra conta pessoal** onde o usuário é apenas *Collaborator*, o GitHub não lista essa conta em *Resource owner* e a API GraphQL retorna `Could not resolve to a Repository with the name '...'`.
  - **Solução confirmada:** usar **Personal Access Token (classic)** (`ghp_...`) com escopo `repo`.
- **Reviews do próprio autor:** no GraphQL do GitHub, `pullRequest.reviews` inclui comentários de revisão feitos pelo próprio autor do PR. Sempre filtre removendo `review.author.login == pr.author.login` antes de contar revisores ou considerar o PR revisado.
- **Branch protection opcional:** quando um repo não tem *branch protection* exigindo aprovação, `reviewDecision` pode vir `null` mesmo após um `APPROVED`. Por isso checamos tanto `reviewDecision == "APPROVED"` quanto `reviews` de terceiros com estado `APPROVED`.
- **Drafts em "Sem revisor":** PRs marcados como `isDraft` entram em `total_open` e `mine_open`, mas são ignorados na contagem de `others_without_reviewer`.

## GitLab (`gitlab.com`)

- **Escopo do token:** `read_api` é suficiente para autenticar (`/api/v4/user`), buscar projetos, consultar MRs via GraphQL e listar merges integrados.
- **Endpoint de merges integrados:** `/api/v4/merge_requests?state=merged&scope=created_by_me&updated_after=...` pode trazer MRs cujo `updated_at` é recente mas `merged_at` é anterior às últimas 48h — o código em `gitlab.rs` valida explicitamente `merged_at >= since`.
- **Caminho do projeto no filtro opcional de merges:** extraído prioritariamente de `references.full` (formato `group/subgroup/project!123`) com fallback para `web_url`.
