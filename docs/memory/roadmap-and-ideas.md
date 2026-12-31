# Escopo Adiado e Ideias Futuras

Funcionalidades já discutidas com o usuário, deixadas fora da `v0.1.0` de propósito para manter o MVP enxuto:

- **Alertas do Dependabot e similares:**
  - GitHub: API `/repos/{owner}/{repo}/dependabot/alerts?state=open` (exige permissão de leitura de alertas de segurança no token) + detecção de PRs de bots (`dependabot[bot]`, `renovate[bot]`).
  - GitLab: MRs abertos por bots de dependência (`renovate`, `dependabot-gitlab`) ou labels (`dependencies`, `security`), e opcionalmente *Vulnerability Findings* caso o projeto use GitLab Ultimate.
  - Configurável por repositório.
- **Interação em "Sem revisor":** permitir clicar no contador `Sem revisor` de um card para expandir/abrir diretamente os PRs/MRs de colegas aguardando revisor.
- **Customização visual:** controle de opacidade/transparência e opção de colapsar/expandir cards por repositório.
- **CI/CD no GitHub Actions:** workflow para rodar `npm run build` + `cargo test` em PRs e publicar releases automaticamente ao criar tags `v*`.
