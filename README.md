# Git Desk Widget

Widget leve para a área de trabalho do Windows construído com **Tauri v2 (Rust)** + **TypeScript**, feito para acompanhar projetos do **GitHub** e **GitLab (`gitlab.com`)** em um só lugar.

## Funcionalidades

- **Fixado na área de trabalho:** fica colado ao papel de parede (atrás das janelas abertas, fora do Alt+Tab e da barra de tarefas, visível no `Win+D`), com modo de destravar para mover/redimensionar e controles pela bandeja do sistema (*system tray*).
- **Inicialização automática com o Windows:** opção nas configurações para iniciar o widget automaticamente ao ligar o PC (`HKCU\...\Run`).
- **Atualização automática a cada 5 minutos** + botão manual de atualizar.
- **Resumo dos seus merges integrados:** última **1 hora**, últimas **2 horas** e últimos **2 dias**.
- **Visão por repositório (GitHub e GitLab):**
  - Total de PRs/MRs abertos
  - Quantidade de PRs/MRs seus
  - Quantidade de PRs/MRs de outras pessoas sem revisor (pendentes de revisão)
- **Destaque para os seus PRs/MRs:** mostra claramente quais têm **pipeline com erro** e quais estão **pendentes de revisão**, abrindo direto no navegador ao clicar.

## Pré-requisitos (Windows)

1. [Node.js](https://nodejs.org/) (v18+)
2. [Rust (`rustup`)](https://rustup.rs/)
3. [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (workload *Desenvolvimento para desktop com C++*)

## Como rodar em desenvolvimento

```powershell
npm install
npm run tauri dev
```

## Como gerar o executável (`.exe`)

```powershell
npm run tauri build
```

## Permissões e Segurança dos Tokens

Os tokens são salvos de forma criptografada no **Gerenciador de Credenciais do Windows** (*Credenciais Genéricas*: `git-desk-widget:github_token` e `git-desk-widget:gitlab_token`) e **nunca** são gravados no `config.json`.

- **GitHub (Personal Access Token):**
  - *Classic token:* escopo `repo` (ou `public_repo` apenas para repositórios públicos).
  - *Fine-grained token:* leitura em **Pull requests**, **Commit statuses / Actions** e **Metadata**.
- **GitLab (`gitlab.com` Personal Access Token):**
  - Escopo `read_api`.
