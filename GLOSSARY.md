# Git Desk Widget

Vocabulário canônico do domínio do widget de acompanhamento de revisões e entregas em GitHub e GitLab.

## Linguagem

**Provedor**:
A plataforma de hospedagem Git integrada ao widget: GitHub ou GitLab (`gitlab.com`).
_Avoid_: Serviço, origem, plataforma externa

**Repositório Monitorado**:
Um repositório específico escolhido pelo usuário em um Provedor para aparecer como card no painel.
_Avoid_: Projeto ativo, repo seguido, workspace

**Solicitação de Merge (PR/MR)**:
Um Pull Request (GitHub) ou Merge Request (GitLab) aberto em um Repositório Monitorado.
_Avoid_: Ticket, branch aberta, task

**Sem Revisor**:
Uma Solicitação de Merge aberta por outra pessoa, não marcada como rascunho (*draft*), que não possui nenhum revisor atribuído nem revisão submetida por terceiros.
_Avoid_: Sem dono, órfã, sem aprovação

**Pendente de Revisão**:
Uma Solicitação de Merge do próprio usuário que ainda não recebeu aprovação suficiente para integração.
_Avoid_: Esperando merge, sem revisor

**Pipeline com Erro**:
Uma Solicitação de Merge do próprio usuário cujo último status de integração contínua terminou em falha ou erro.
_Avoid_: Build vermelho, CI quebrado, check falho

**Merge Integrado**:
Uma Solicitação de Merge de autoria do usuário já fundida na branch destino, contabilizada nas janelas móveis de última 1 hora, últimas 2 horas e últimos 2 dias.
_Avoid_: Deploy, commit integrado, PR fechado

**Modo Fixado**:
Estado em que o widget permanece colado atrás das janelas normais no papel de parede, fora da barra de tarefas e visível ao mostrar a área de trabalho.
_Avoid_: Travado, sempre no fundo, modo papel de parede

**Modo Destravado**:
Estado temporário em que o widget fica acima das janelas para ser movido, redimensionado ou configurado.
_Avoid_: Flutuante, modo edição, solto
