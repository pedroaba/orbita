# Porte do Órbita para Linux

O objetivo do lançamento é a paridade funcional com a versão macOS em Ubuntu, com GNOME e KDE Plasma em X11 e Wayland. A distribuição será feita por pacote DEB.

## Matriz de referência

A primeira base proposta é Ubuntu 24.04 LTS (GNOME) e Kubuntu 24.04 LTS (KDE Plasma). As quatro combinações devem ser validadas numa sessão gráfica real, incluindo o suporte da versão instalada aos portais. A compilação automatizada usa Ubuntu 24.04 x86-64. A disponibilidade das sessões e as versões mínimas finais devem ser verificadas durante a validação.

| Sessão | Interface e editor | DriX | ClipX | Spix | Integrações |
| --- | --- | --- | --- | --- | --- |
| GNOME / X11 | Pendente | Pendente | Pendente | Pendente | Pendente |
| GNOME / Wayland | Pendente | Pendente | Pendente | Pendente | Pendente |
| KDE / X11 | Pendente | Pendente | Pendente | Pendente | Pendente |
| KDE / Wayland | Pendente | Pendente | Pendente | Pendente | Pendente |

Registre a versão do Ubuntu, o ambiente, `XDG_SESSION_TYPE`, a versão do portal e o resultado de cada caso. A aprovação depende dos testes de integração, além da compilação.

## Preparar o ambiente

Em Ubuntu, com Rust instalado via rustup:

```sh
sudo apt-get update
sudo apt-get install build-essential pkg-config clang libdbus-1-dev \
  libfontconfig1-dev libfreetype-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libwayland-dev libxcb1-dev libx11-dev libvulkan-dev
rustup show
cargo check --locked --all-targets
cargo test --locked --bin orbita
cargo run --locked
cargo run --locked -- --rsx-demo
```

A sessão deve estar conectada a um servidor gráfico, ter um serviço de credenciais Secret Service e a configuração de GPU necessária para GPUI. Verifique o tipo de sessão com `echo "$XDG_SESSION_TYPE"`.

## Validação de paridade

- Interface: abrir a janela principal e configurações, alternar temas, redimensionar, testar escalas e reabrir a janela.
- DriX: conectar uma conta pessoal, cancelar login, listar e paginar pastas, abrir arquivos, visualizar miniaturas, restaurar sessão após reiniciar, desconectar e tratar cofre bloqueado ou ausente.
- ClipX: monitorar texto de outros aplicativos em segundo plano, pesquisar, fixar e recuperar histórico após reinício, ignorar formatos sensíveis e recapturas do próprio aplicativo, restaurar foco e colar automaticamente no aplicativo anterior.
- Integrações: abrir ClipX e Spix por atalhos configuráveis, detectar conflitos, manter o aplicativo disponível pela bandeja após fechar a janela, iniciar no login quando habilitado e encerrar corretamente.
- Spix: capturar tela principal, região e janela, cancelar seleção, tratar autorização e múltiplos monitores, anotar, usar o conta-gotas e copiar ou salvar PNG na resolução original.
- Pacote: instalar, atualizar preservando dados, desinstalar e reinstalar o DEB em ambiente limpo.

## Investigações técnicas prioritárias

O GPUI Kit 0.12 expõe uma feature X11 (já habilitada no projeto) e ativa Wayland em sua dependência `gpui-pre-platform` 0.3.15. A árvore de features confirmou que ambos os backends estão disponíveis na compilação Linux. O backend Wayland usa o protocolo de seleção vinculado ao foco e o backend X11 do GPUI publica texto na área de transferência. Consequentemente, é necessário validar uma integração nativa adicional para monitoramento global e publicação de PNG.

No Wayland, validar primeiro os mecanismos autorizados de monitoramento de seleção em segundo plano, colagem em outros aplicativos, ativação de janela e atalhos globais. Avaliar separadamente GNOME e KDE, incluindo se uma extensão ou componente nativo de desktop é necessário. Para captura, verificar se os portais e APIs de cada ambiente entregam os três modos, cancelamento e resolução original. Registrar os resultados reais antes de prometer a paridade de lançamento.

O DriX compartilha OAuth, Graph e metadados entre sistemas. O armazenamento seguro no Linux usa o backend Secret Service do keyring, sujeito à disponibilidade do cofre da sessão.
