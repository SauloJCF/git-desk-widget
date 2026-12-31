---
status: accepted
---

# Tauri v2 + Rust + TypeScript puro para o widget

Precisávamos de um widget sempre ativo na área de trabalho do Windows com consumo mínimo de RAM e disco, além de acesso direto às APIs Win32. Escolhemos **Tauri v2 (Rust)** no backend aproveitando o WebView2 já nativo do Windows e **Vite + TypeScript/CSS puro** no frontend (sem React/Vue), resultando em um bundle web de ~13 kB gzipped e um instalador NSIS de 1,81 MB.

## Considered Options

- **Electron:** descartado pelo alto consumo de memória e binário >100 MB para um widget permanente.
- **C# / WPF (.NET):** ótima integração nativa, mas preterido porque o autor quis explorar Rust e manter a UI flexível com HTML/CSS.
