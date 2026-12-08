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

O módulo em `src/captures/` mantém o documento e a geometria separados da captura do macOS, da exportação PNG e da interface. Os controles usam GPUI Kit com os tokens claro e escuro do Órbita. `cargo run -- --rsx-demo` abre uma imagem sintética para experimentar o editor sem capturar a tela. A área de transferência e os drives seguem como futuras integrações.

Use **Permissão de captura…** para consultar o estado, solicitar acesso ou abrir Ajustes. Em **Aparência…**, selecione Claro, Escuro ou Sistema; a mudança é salva imediatamente. **Ver logs do Órbita…**, no menu Órbita, e **Ver logs…**, na bandeja do RSX, abrem a mesma janela de registros locais, com filtros, busca e detalhes. Os novos arquivos ficam em `~/Library/Logs/Orbita/Telemetry`; a janela também lê os registros antigos em `~/Library/Logs/Orbita/RSX`. A telemetria inclui operações do RSX e da persistência do ClipX, além de falhas de fila, atalho e janela. Os registros do ClipX usam nomes de operação e códigos fixos, sem incluir o conteúdo copiado ou mensagens de erro do banco.

O binário do pacote também oferece os diagnósticos `--rsx-diagnostics PASTA` (PNG sintético 4K e clipboard privado) e `--rsx-capture-access-diagnostics ARQUIVO.json` (consulta a permissão e, se já autorizada, testa duas capturas da tela principal sem guardar imagens). Para conferir a autorização sem capturar, use `--rsx-permission-status`. Ao validar a autorização do pacote, lance-o com `open -n -W /Applications/Orbita.app --args ...`, substituindo `...` pelo diagnóstico e seus argumentos.

### Configurações

As configurações estão organizadas em **Geral**, **Spix**, **Atualizações** e **ClipX**. A seção **ClipX** reúne **Lista e prévia**, **Janela**, **Atalhos** e **Dados**, com tudo o que é exclusivo do histórico da área de transferência. Tema, inicialização e diagnóstico compartilhado ficam em Geral; os atalhos de captura ficam identificados na seção Spix e as atualizações permanecem nas seções do Órbita. As alterações de tema, lista, prévia e comportamento da pesquisa são salvas e aplicadas imediatamente. **Restaurar seção** também entra em vigor na hora, somente na seção atual. Em caso de falha ao salvar, o controle mantém o valor anterior e mostra o erro; não há rascunho, botão Aplicar ou confirmação ao sair das configurações.

O código das telas fica em `src/screens/settings/`: `general.rs`, `spix.rs` e `updates.rs` cuidam das seções do Órbita; `clipx/` contém um arquivo para cada subseção do ClipX. `components.rs` reúne os controles reutilizáveis, `view.rs` monta a tela e o rodapé, `navigation.rs` define as seções, `actions.rs` define os eventos e `state.rs` mantém as preferências atuais, a persistência imediata e os efeitos das ações. A lista da tela Apps fica em `apps.rs`.

As preferências de apresentação são salvas atomicamente em `Orbita/preferences.json`, no diretório de dados do usuário. O ClipX acompanha alterações de densidade, número de linhas, metadados, painel de prévia, fonte, sintaxe, ocultação ao perder foco e manutenção da busca. A seção Spix abre o gravador de atalhos de captura. Em ClipX › Atalhos, clique na combinação para gravar: Esc cancela, Backspace remove e o ícone de restaurar repõe o padrão individual. O atalho global e as ações da pesquisa são editáveis e salvos imediatamente em `Orbita/clipx-shortcuts.json`. Conflitos entre ações, atalhos do Spix e combinações globais do macOS são rejeitados sem substituir a configuração anterior. As abas do ClipX permanecem acima do conteúdo rolável; Lista e prévia agrupa resultados e painel de leitura, e Atalhos separa ações globais das ações da pesquisa. Atualizações abre as versões publicadas, ClipX › Dados mostra a contagem do histórico e acesso à pasta do ClipX, e Geral oferece a pasta de dados do Órbita e os logs. Escala, material, movimento, restauração de posição/tamanho, atualização automática e limpeza de dados ainda não estão implementados.

## Licença

O Órbita usa a [licença MIT](LICENSE). Cada projeto de origem publica sua licença no próprio repositório.
