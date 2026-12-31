---
status: accepted
---

# Fixação no papel de parede via `Progman` owner + `HWND_BOTTOM`

Para manter o widget colado no papel de parede, fora do `Alt+Tab`/barra de tarefas, visível no `Win+D` e ainda totalmente clicável, configuramos `WS_EX_TOOLWINDOW`, associamos `Progman` como *owner* via `GWLP_HWNDPARENT` e fazemos subclassing de `WM_WINDOWPOSCHANGING` forçando `HWND_BOTTOM` (em `src-tauri/src/desktop_pin.rs`).

## Considered Options

- **`SetParent` na janela `WorkerW` (técnica clássica de wallpaper):** descartada porque no Windows 11 24H2+ a hierarquia do `Progman`/`WorkerW` mudou e colocar um WebView2 atrás da `SHELLDLL_DefView` intercepta cliques do mouse pelos ícones do desktop, quebrando botões e links.

## Consequences

- O widget recebe cliques normalmente em Windows 10 e Windows 11 (incluindo 24H2+) sem saltar para cima de janelas abertas.
- Para mover, redimensionar ou abrir Configurações acima de outras janelas, o app desativa temporariamente o `IS_PINNED` e remove o `GWLP_HWNDPARENT`.
