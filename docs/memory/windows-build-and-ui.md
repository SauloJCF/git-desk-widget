# Build Windows, Toolchain e UI

## Toolchain MSVC (Visual Studio 2022)

- O Visual Studio 2022 Community instalado apenas com workloads `.NET` pode conter `link.exe` e apenas bibliotecas `lib\onecore`, sem `lib\x64\msvcrt.lib`, falhando com `LNK1104: cannot open file 'msvcrt.lib'`.
- **Componente mínimo necessário:** `Microsoft.VisualStudio.Component.VC.Tools.x86.x64` (além do Windows 10/11 SDK).
- **TLS sem OpenSSL:** `reqwest` usa `rustls-tls` (`default-features = false`) para compilar no Windows sem depender de OpenSSL/Perl.
- **Bundle release:** `tauri.conf.json` está configurado com `"targets": ["nsis"]` para gerar apenas o instalador NSIS (`~1,81 MB`) + executável standalone (`~4,69 MB`), evitando o download extra do WiX Toolset.

## Armadilhas de UI / CSS

- Containers flex verticais com scroll (`.content`, `.settings-view`) achatam cards filhos quando o conteúdo ultrapassa a altura da janela se os cards não tiverem `flex-shrink: 0`. Mantenha `flex-shrink: 0` em `.merged-card`, `.warnings`, `.repos-list`, `.repo-card` e `.settings-section`.
- O arraste da janela (`startDragging()`) só é habilitado no cabeçalho quando `!state.pinned`, evitando movimentação acidental enquanto o widget está colado no papel de parede.
