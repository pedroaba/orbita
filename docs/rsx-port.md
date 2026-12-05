# Porte do RSX no Órbita

A referência local é o commit `27393c4195247f8c215b590eeaba09b2732ae3f8` de `../rxs`. O Órbita fornece a janela principal e o tema. O RSX usa a mesma instância do aplicativo e continua disponível na barra de menus quando todas as janelas fecham.

| Origem no RSX | Implementação no Órbita |
| --- | --- |
| `src/macos/mod.rs` e `src/macos/permission.rs` | `src/captures/tray.rs`, `menus.rs`, `workflow.rs`, `termination.rs`, `permission.rs` e `permission_policy.rs`. Ícone na barra de menus, menus de app, consulta ao Core Graphics, pedido inicial e recuperação explícita, cancelamento, área de transferência, restauração do editor e proteção de anotações ao sair. |
| `src/capture.rs` e `src/macos/capture.rs` | `src/captures/capture.rs`. Seletores do macOS, pasta temporária privada, exclusão mútua, limpeza e distinção entre captura concluída, cancelamento e erro. |
| `src/document.rs`, `src/macos/editor.rs` e `src/macos/render.rs` | `src/captures/document.rs`, `geometry.rs`, `editor/`, `png.rs` e `clipboard.rs`. Histórico, descarte, desenho com cancelamento por Esc, zoom e PNG em pixels da captura. |
| `src/color.rs` e `src/macos/color_picker.rs` | `src/captures/color_math.rs`, `palette.rs` e `editor/color/`. Prévia, HEX, HSB/RGB, opacidade, conta-gotas e coleção com rolagem. |
| `src/macos/shortcuts.rs` e `src/macos/preferences.rs` | `src/captures/shortcuts/`. Gravação pela tecla física do macOS, pausa enquanto digita, tratamento de conflitos e persistência ao aplicar. |
| `src/macos/ui.rs` | `src/state/theme_state.rs`, `src/kit_theme.rs` e `src/captures/appearance.rs`. Claro, Escuro e Sistema com prévia, cancelamento e persistência. |
| `src/logs.rs`, `src/telemetry.rs` e `src/macos/logs_viewer.rs` | `src/telemetry/` (`mod.rs`, `exporter.rs`, `logs.rs` e `window.rs`). Infraestrutura compartilhada do Órbita: logs locais, rotação e retenção, lista, busca, filtros e detalhes, com leitura dos registros legados do RSX. |
| `packaging/Info.plist` e `scripts/` | `packaging/Info.plist`, `scripts/bundle-macos.sh` e `scripts/install-macos.py`. Pacote com identidade própria e atualização que conserva o requisito de assinatura. |
| `src/macos/diagnostics.rs` | `src/captures/diagnostics.rs` e testes dos módulos. Exportação sintética 4K, clipboard privado e diagnóstico separado de acesso à tela. |

## Verificação no macOS

- O teste de interface usa os menus nativos do aplicativo e o ícone na barra de menus com entradas sintéticas. Ele verifica permissão negada, fechamento e reabertura do painel, cancelamento sem editor, captura em segundo plano e abertura do editor após sucesso.
- O PNG 4K sintético verifica posição das anotações, alfa, resolução original, histórico e round-trip em um clipboard privado. O conteúdo da tela e o clipboard do usuário ficam fora desse teste.
- O teste do instalador usa uma pasta temporária para instalar, atualizar com a mesma assinatura e rejeitar um pacote ad-hoc. A instalação real usa `/Applications/Orbita.app` e o identificador `com.pedroaba.orbita`.
- O pacote instalado registrou capturas de região e de janela concluídas após a autorização. O teste de janela selecionou o próprio Órbita e confirmou a abertura do editor do RSX. O diagnóstico também produziu dois PNGs válidos da tela principal em 3420 × 2224 e descartou os arquivos temporários.
- O teste de encerramento chama o mesmo método do AppKit usado pelo Dock. Durante uma captura, o aplicativo permanece aberto. Com uma anotação pendente, **Cancelar** preserva o editor e **Descartar** encerra o aplicativo.
- Na versão instalada, o painel de atalhos registrou uma combinação com Shift e o número 7 e permitiu cancelar a edição. O teste de unidade cobre as teclas físicas usadas em **⌘⇧3**, **⌘⇧4** e a reserva de **⌘⇧5**.
- Em uma cópia de teste com imagem sintética, o diálogo nativo voltou ao editor ao cancelar, acrescentou a extensão `.png` e pediu confirmação antes de substituir o arquivo existente. O arquivo final foi identificado pelo macOS como PNG de 960 × 540.
- Uma rodada isolada executou 50 ciclos de abrir, anotar, exportar PNG 4K e fechar o editor. Em cada ciclo, conferiu equivalência entre o arquivo e o clipboard privado e confirmou a liberação do editor e da prévia após o fechamento.

A validação física usa o pacote instalado e a permissão concedida pelo macOS. Exercite tela principal, região, janela, Escape, colagem em outro app, salvar e cancelar. O diagnóstico de acesso do [README](../README.md) registra somente as dimensões e o resultado das capturas da tela principal. Em uma máquina com múltiplos monitores, confira também seleção fora do principal e exportação em Retina.
