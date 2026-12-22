# App Center – Órbita

**Clipboard, Capturas e Drives**

O Órbita é um projeto de aplicativo que reúne em um só lugar o histórico da área de transferência, a captura de tela e o gerenciamento de arquivos na nuvem.

## Projetos de origem

### ClipX

Gerenciador da área de transferência para Linux e macOS. Mantém um histórico local de textos, links, trechos de código e imagens em SQLite. A interface em Python e PyQt6 permite pesquisar, filtrar, visualizar e fixar itens para reutilizá-los mais tarde. [Repositório do ClipX](https://github.com/pedroaba/clipx)

### RSX

Ferramenta nativa para macOS, feita em Rust com AppKit e Core Graphics. Captura a tela, uma região ou uma janela e permite destacar partes da imagem com setas, retângulos e desenho livre. O resultado pode ser salvo ou copiado como PNG na resolução original. [Repositório do RSX](https://github.com/pedroaba/rxs)

### Onix Desktop

Explorador de arquivos em desenvolvimento com Rust, Tauri, Next.js e TypeScript. A interface oferece busca, filtros, favoritos e modos de lista e cartões. O projeto já permite autenticar uma conta Microsoft pessoal. O catálogo de OneDrive, Google Drive e Dropbox usa dados demonstrativos, e a listagem de arquivos reais pela Microsoft Graph ainda está planejada. [Repositório do Onix Desktop](https://github.com/pedroaba/onix-desktop)

## Status

### Executar em desenvolvimento no macOS

`cargo run` usa `scripts/run-macos.py` para assinar o executável com uma identidade estável antes de iniciá-lo. Configure uma vez, usando o nome exato ou fingerprint de um certificado de assinatura já disponível no Chaves:

```sh
security find-identity -v -p codesigning
mkdir -p .cargo
printf '%s\n' 'Nome do certificado no Chaves' > .cargo/macos-signing-identity
python3 scripts/run-macos.py --check
cargo run
```

O arquivo `.cargo/macos-signing-identity` é local e ignorado pelo Git. `ORBITA_CODESIGN_IDENTITY` tem precedência sobre ele. O runner preserva os argumentos do aplicativo e assina novamente apenas após uma recompilação. Sem certificado configurado, a execução continua com um aviso e a assinatura ad hoc do compilador.

Ao acessar a sessão OneDrive pela primeira vez com essa identidade, o macOS pode pedir a senha do chaveiro **login**. Depois de verificar o aviso, use **Permitir Sempre** para autorizar esse aplicativo. Essa autorização é feita por você na janela do sistema. Com a mesma identidade de assinatura, as próximas compilações mantêm o requisito de identidade; trocar ou renovar o certificado pode exigir nova autorização. O runner não altera as permissões do Keychain nem o armazenamento dos tokens. Um Keychain bloqueado ainda pode exigir desbloqueio.

Para conferir a assinatura sem abrir o aplicativo: `python3 scripts/run-macos.py --sign-only target/debug/orbita`. Nos demais sistemas, o runner não é aplicado.

### Desenvolvimento no Linux

O porte está em andamento para Ubuntu, GNOME e KDE Plasma em X11 e Wayland. Consulte o [procedimento de compilação e matriz de validação](docs/linux-port.md).

### Capturas no Órbita

Para compilar, use Rust 1.100 ou mais recente. Para que o macOS atribua a autorização ao Órbita, abra o pacote pelo LaunchServices:

```sh
ORBITA_CODESIGN_IDENTITY="Nome do certificado no Chaves" bash scripts/bundle-macos.sh
python3 scripts/install-macos.py
open /Applications/Orbita.app
```

Para compilações de uso diário, defina `ORBITA_CODESIGN_IDENTITY` com a mesma identidade de assinatura a cada compilação. Para um pacote de diagnóstico, use `ORBITA_ALLOW_ADHOC=1 bash scripts/bundle-macos.sh`. O macOS pode exigir nova autorização depois de recompilar uma versão ad-hoc. Em atualizações, encerre o Órbita e execute os mesmos comandos com a identidade usada na instalação. Conceda **Gravação de Tela** ao pacote instalado, em **Ajustes do Sistema → Privacidade e Segurança**.

No macOS, use o ícone do **RSX** na barra de menus e escolha **Capturar tela principal**, **Capturar região…** ou **Capturar janela…**. Essas ações também estão no menu **Captura** quando o Órbita está ativo. O RSX continua disponível em segundo plano quando você fecha a janela do Órbita. O editor abre após uma captura bem-sucedida e **Mostrar editor** traz a captura atual de volta. O macOS pode pedir permissão de gravação de tela no primeiro uso. A captura é copiada automaticamente como PNG e fica disponível para anotar.

O editor oferece seta, retângulo e desenho livre, seletor flutuante com HEX, HSB/RGB, opacidade, conta-gotas e coleção persistente, espessura do traço, zoom e histórico de 100 operações. Use **⌘Z** e **⌘⇧Z** para desfazer e refazer, **⌘C** para copiar e **⌘S** para salvar. A exportação usa os pixels da imagem original. Em **Atalhos…**, selecione **Tela principal** ou **Selecionar região ou janela**, pressione a combinação e clique em **Aplicar**. Esc cancela a gravação e Tab passa ao próximo controle. A opção **Capturas** em Configurações fica salva e controla o ícone na barra de menus, novas capturas e o registro desses atalhos.

O módulo em `src/captures/` mantém o documento e a geometria separados da captura do macOS, da exportação PNG e da interface. Os controles usam GPUI Kit com os tokens claro e escuro do Órbita. `cargo run -- --rsx-demo` abre uma imagem sintética para experimentar o editor sem capturar a tela. O DriX oferece a interface de arquivos descrita abaixo.

Use **Permissão de captura…** para consultar o estado, solicitar acesso ou abrir Ajustes. Em **Aparência…**, selecione Claro, Escuro ou Sistema; a mudança é salva imediatamente. **Ver logs do Órbita…**, no menu Órbita, e **Ver logs…**, na bandeja do RSX, abrem a mesma janela de registros locais, com filtros, busca e detalhes. Os novos arquivos ficam em `~/Library/Logs/Orbita/Telemetry`; a janela também lê os registros antigos em `~/Library/Logs/Orbita/RSX`. A telemetria inclui operações do RSX e da persistência do ClipX, além de falhas de fila, atalho e janela. Os registros do ClipX usam nomes de operação e códigos fixos, sem incluir o conteúdo copiado ou mensagens de erro do banco.

O binário do pacote também oferece os diagnósticos `--rsx-diagnostics PASTA` (PNG sintético 4K e clipboard privado) e `--rsx-capture-access-diagnostics ARQUIVO.json` (consulta a permissão e, se já autorizada, testa duas capturas da tela principal sem guardar imagens). Para conferir a autorização sem capturar, use `--rsx-permission-status`. Ao validar a autorização do pacote, lance-o com `open -n -W /Applications/Orbita.app --args ...`, substituindo `...` pelo diagnóstico e seus argumentos.

### DriX — explorador de arquivos

Abra **DriX** pelo cartão na tela Início ou por **Abrir DriX** no menu Órbita. O explorador usa uma janela própria e reutiliza a janela aberta. Desativar **Drives** na tela Apps fecha o explorador e impede novas aberturas até a reativação.

A interface inclui Todos os arquivos, Recentes, Favoritos, OneDrive, Lixeira e Provedores, com lista e cartões virtualizados, navegação por pastas e caminho, detalhes, busca e filtros. Use **⌘/Ctrl+F** ou **⌘/Ctrl+K** para pesquisar. Na área de resultados, use as setas para selecionar e Enter para abrir uma pasta; Escape fecha os detalhes ou o diálogo atual. O tema acompanha o Órbita.

O catálogo começa vazio até você conectar sua conta pessoal do OneDrive. **Explorar demonstração** carrega arquivos fictícios em memória: você pode navegar, buscar, filtrar, favoritar e criar pastas. **Cenários** permite conferir carregamento, erro recuperável e lista vazia. Sair da demonstração ou fechar a janela descarta o catálogo, incluindo pastas criadas e alterações em favoritos. A demonstração permanece separada dos arquivos reais.

No macOS, use **Conectar OneDrive** e autorize o acesso de leitura no navegador. A conexão aceita uma conta Microsoft pessoal por vez. O refresh token fica no Keychain, em uma entrada própria do Órbita; a sessão é restaurada ao reabrir o DriX. **Provedores › Desconectar** remove a credencial local e os metadados da sessão, sem encerrar a sessão Microsoft do navegador.

As pastas são carregadas sob demanda, em páginas de até 200 itens. Use **Carregar mais** para continuar e **Atualizar** para recarregar a pasta atual. Busca, filtros e Recentes usam os itens já carregados nesta sessão; não representam uma pesquisa completa na nuvem. Dê duplo clique ou pressione Enter para abrir uma pasta ou abrir um arquivo no navegador. Metadados ficam apenas em memória. Imagens e vídeos carregam miniaturas do OneDrive nos cards visíveis e no painel de detalhes. A listagem de pastas usa uma sobreposição central com nuvem, anel roxo e fundo atenuado; a navegação continua disponível. O desenho e os placeholders são gerados pelo GPUI, sem GIF. As funções reutilizáveis `loading_overlay`, `loading_indicator` e `loading_placeholder` ficam em `src/components/loading.rs`. Durante a busca de miniaturas, a prévia mostra um anel roxo animado; ao concluir, a imagem aparece suavemente. A animação respeita a redução de movimento. São feitas até quatro buscas simultâneas, com até 48 prévias em memória, descartadas ao desconectar ou fechar a janela. Quando uma prévia falha ou não está disponível, o ícone permanece e o painel permite tentar novamente. Favoritos e Lixeira reais, transferências e indexação completa ainda não estão disponíveis. Google Drive e Dropbox aparecem como **Em breve**.

Para configurar outro checkout, copie `.env.example` para `.env` e preencha `ONEDRIVE_CLIENT_ID` com o identificador público do aplicativo Microsoft. O cadastro deve aceitar contas pessoais e ter `http://localhost` como redirecionamento de aplicativo desktop. Não é usado client secret. O build incorpora apenas o client ID, permitindo executar o pacote fora do terminal; uma variável de ambiente `ONEDRIVE_CLIENT_ID` pode substituí-lo em execução. O `.env` não deve ser versionado. No Linux, o DriX usa o Secret Service do ambiente gráfico para guardar a credencial; a validação em Ubuntu está em andamento. Em outros sistemas, o DriX mantém a demonstração.

O código está em `src/drives/`, com autenticação, Keychain e Microsoft Graph em `onedrive/`, separados da interface GPUI.

### Configurações

As configurações estão organizadas em **Geral**, **Spix**, **Atualizações** e **ClipX**. A seção **ClipX** reúne **Lista e prévia**, **Janela**, **Atalhos** e **Dados**, com tudo o que é exclusivo do histórico da área de transferência. Tema, inicialização e diagnóstico compartilhado ficam em Geral; os atalhos de captura ficam identificados na seção Spix e as atualizações permanecem nas seções do Órbita. As alterações de tema, lista, prévia e comportamento da pesquisa são salvas e aplicadas imediatamente. **Restaurar seção** também entra em vigor na hora, somente na seção atual. Em caso de falha ao salvar, o controle mantém o valor anterior e mostra o erro; não há rascunho, botão Aplicar ou confirmação ao sair das configurações.

O código das telas fica em `src/screens/settings/`: `general.rs`, `spix.rs` e `updates.rs` cuidam das seções do Órbita; `clipx/` contém um arquivo para cada subseção do ClipX. `components.rs` reúne os controles reutilizáveis, `view.rs` monta a tela e o rodapé, `navigation.rs` define as seções, `actions.rs` define os eventos e `state.rs` mantém as preferências atuais, a persistência imediata e os efeitos das ações. A lista da tela Apps fica em `apps.rs`.

As preferências de apresentação são salvas atomicamente em `Orbita/preferences.json`, no diretório de dados do usuário. O ClipX acompanha alterações de densidade, número de linhas, metadados, painel de prévia, fonte, sintaxe, ocultação ao perder foco e manutenção da busca. A seção Spix abre o gravador de atalhos de captura. Em ClipX › Atalhos, clique na combinação para gravar: Esc cancela, Backspace remove e o ícone de restaurar repõe o padrão individual. O atalho global e as ações da pesquisa são editáveis e salvos imediatamente em `Orbita/clipx-shortcuts.json`. Conflitos entre ações, atalhos do Spix e combinações globais do macOS são rejeitados sem substituir a configuração anterior. As abas do ClipX permanecem acima do conteúdo rolável; Lista e prévia agrupa resultados e painel de leitura, e Atalhos separa ações globais das ações da pesquisa. Atualizações abre as versões publicadas, ClipX › Dados mostra a contagem do histórico e acesso à pasta do ClipX, e Geral oferece a pasta de dados do Órbita e os logs. Escala, material, movimento, restauração de posição/tamanho, atualização automática e limpeza de dados ainda não estão implementados.

## Licença

O Órbita usa a [licença MIT](LICENSE). Cada projeto de origem publica sua licença no próprio repositório.
