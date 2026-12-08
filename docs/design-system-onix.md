# Design system do Onix Desktop

Referência visual do Onix para o Órbita, extraída do código-fonte local. O Onix tem uma identidade própria inspirada na Linear, com superfícies neutras, bordas discretas, índigo para ações e controles compactos de desktop. A implementação usa Tailwind CSS 4, primitivos shadcn/ui no estilo `new-york` e componentes Radix. A configuração do shadcn declara `zinc` como base, e `globals.css` fornece a paleta efetiva do Onix.

**Fonte consultada em 28/11/2026** · `onedrive-desktop/onedrive_desktop/`, revisão base `7dd38015` com as alterações locais presentes na data da leitura. As medidas abaixo vêm do código-fonte.

## Cores e aliases do Tailwind

`src/app/globals.css` define o tema claro em `:root` e substitui as cores em `:root[data-theme='dark']`. O bloco `@theme inline` liga as variáveis do Onix aos tokens que geram classes como `bg-background`, `text-muted-foreground` e `border-border`.

| Token do Onix | Claro | Escuro | Papel e aliases |
| --- | --- | --- | --- |
| `--text` | `#202128` | `#f7f8f8` | Texto principal. `--color-foreground`, `--color-card-foreground`, `--color-popover-foreground`, `--color-secondary-foreground`, `--color-accent-foreground` |
| `--muted` | `#5f6572` | `#8a8f98` | Texto secundário, metadados e placeholders. `--color-muted-foreground` |
| `--surface` | `#ffffff` | `#141516` | Fundo principal. `--color-background` |
| `--sidebar` | `#f3f4f6` | `#0f1011` | Fundo de navegação, inspetor e cabeçalho da tabela. `--color-sidebar`, `--color-secondary` |
| `--raised` | `#f7f8fa` | `#191a1b` | Cartões, popovers e fundo do modal do Onix. `--color-card`, `--color-popover` |
| `--preview` | `#eceef3` | `#111214` | Fundo de prévia e do skeleton base. `--color-muted` |
| `--border` | `#e4e6eb` | `#25262a` | Divisórias e bordas. `--color-border` |
| `--input-border` | `#d5d8e0` | `#34343a` | Borda de campos e controles. `--color-input` |
| `--hover` | `#e6e8ef` | `#202126` | Fundo de hover e do item atual no menu. `--color-accent` |
| `--selection` | `#ebedff` | `#222437` | Fundo da linha selecionada. `--color-selection` |
| `--primary` | `#515bc0` | `#5e6ad2` | Ação principal e preenchimento do checkbox marcado. `--color-primary` |
| `--primary-hover` | `#4852b2` | `#5762c3` | Hover do `ActionButton` primário. `--color-primary-hover` |
| `--primary-pressed` | `#40499f` | `#4e58b5` | Pressionamento do `ActionButton` primário. `--color-primary-pressed` |
| `--focus` | `#545ec5` | `#828fff` | Foco visível e borda de cartão selecionado. `--color-ring` |
| `--accent` | `#515bc0` | `#a8aef6` | Destaque de texto e ícones do Onix. `--color-onix-accent` |
| `--brand` | `#e7e9fc` | `#24263a` | Fundo da marca na sidebar. `--color-brand` |
| `--onedrive` | `#535ec5` | `#98a4ef` | Texto do provedor OneDrive nos cartões. `--color-provider-onedrive` |
| `--google` | `#55703f` | `#b4bca2` | Texto do provedor Google Drive nos cartões. `--color-provider-google` |
| `--dropbox` | `#496581` | `#a3b5cc` | Texto do provedor Dropbox nos cartões. `--color-provider-dropbox` |
| `--error` | `#a3262e` | `#ffa1a8` | Mensagens de erro, validação e ações destrutivas. `--color-destructive` |
| `--overlay` | `rgb(26 28 37 / 25%)` | `rgb(0 0 0 / 52%)` | Fundo sobreposto atrás de diálogos. `--color-overlay` |
| `--color-primary-foreground` | `white` (`#ffffff`) | `white` (`#ffffff`) | Texto e ícone das ações primárias. Definido diretamente em `@theme inline`. |

O layout ativa `next-themes` com `attribute="data-theme"`, `defaultTheme="system"` e `enableSystem`. O botão na barra de título alterna entre `light` e `dark`. A variante `dark:` do Tailwind usa o atributo `data-theme`, e `color-scheme` acompanha o tema ativo.

## Tipografia

| Papel | Valores no código |
| --- | --- |
| Família da interface | `Inter`, `Segoe UI`, `Helvetica Neue`, `system-ui`, `sans-serif`, nessa ordem. A declaração em CSS usa as fontes disponíveis no ambiente. |
| Base da página | `13px`, entrelinha `1.4` (18,2 px no tamanho base) |
| Metadados pequenos | `11px` em subtítulo da marca, seções da sidebar, cartões e rodapé |
| Texto secundário | `12px` em cabeçalho da tabela, prévia, filtros e propriedades do inspetor |
| Controles e seções | `13px` em `ActionButton`, cartões e títulos de seções do explorador |
| Marca na sidebar | `14px`, entrelinha `1.1`, peso `600` |
| Títulos locais | `17px`, peso `600`, no inspetor, em avisos e nos estados vazios |
| Primitivos Tailwind | `text-xs` (12/16 px), `text-sm` (14/20 px), `text-base` (16/24 px) e `text-lg` (18/28 px), equivalentes com `1rem = 16px`. O `DialogTitle` troca a entrelinha de `text-lg` por `leading-none`. |
| Título de Provedores | `text-6` com `leading-8` e peso `600` (24/32 px com a escala padrão) |
| Pesos | `font-normal` (400), `font-medium` (500) e `font-semibold` (600). `strong` e `b` usam `600` no CSS global. |

## Dimensões e raios compartilhados

| Token | Valor | Uso |
| --- | --- | --- |
| `--sidebar-width` | `212px` | Coluna da navegação. |
| `--inspector-width` | `308px` | Teto da largura do inspetor, limitado também a `36%` da área do explorador. |
| `--bar-height` | `48px` | Barra de título, barra de ferramentas e cabeçalho do inspetor. |
| `--control-height` | `30px` | Altura dos botões de ação e altura mínima do título no cartão. |
| `--row-height` | `39px` | Linhas da tabela e skeleton em lista. A tabela virtual também estima `39px` por linha. |
| `--preview-height` | `145px` | Prévia do cartão e seu skeleton. |
| `--radius` | `6px` | Alias `--radius-md` para controles, campos, popovers padrão e prévias. |
| `--card-radius` | `8px` | Alias `--radius-lg` para cartões de arquivo, diálogo e popover de filtros. |

O checkbox fixa raio de `4px`. O `Card` genérico usado na área de provedores usa `rounded-xl` (12 px na escala padrão). Itens de select usam `rounded-sm` (4 px), o botão de fechar do diálogo usa `rounded-xs` (2 px) e o indicador de atualização usa `rounded-full`.

## Espaçamentos e medidas locais

O Onix usa utilitários da escala padrão do Tailwind e valores declarados diretamente nos componentes. Com a escala de `0.25rem` por unidade e `1rem = 16px`, os multiplicadores de espaçamento usados são `0`, `0.5`, `1`, `1.5`, `2`, `2.5`, `3`, `4`, `6` e `8`, equivalentes a `0`, `2`, `4`, `6`, `8`, `10`, `12`, `16`, `24` e `32px`. Os espaçamentos explícitos em `gap`, `padding` e `margin` incluem `2`, `4`, `6`, `8`, `9`, `10`, `12`, `14`, `16`, `20`, `22` e `44px`.

| Área | Medidas no componente |
| --- | --- |
| Janela Tauri | `1280 × 760` inicial, `900 × 600` mínima. No macOS, barra nativa sobreposta com título nativo oculto. |
| Sidebar | Padding superior `16px` (`44px` no macOS), direito `12px`, inferior `14px`, esquerdo `10px`. Região de arraste do macOS de `42px`. Fundo do ícone da marca de `26 × 26px`. Distância entre grupos `16px`; entre itens do grupo inferior, `2px`. |
| Barras | Gap `8px`, padding esquerdo `16px` e direito `12px`. Grupos de ação com gap de `8px`; texto de busca e labels secundários da toolbar se recolhem em consultas de contêiner `@max-[420px]` e `@max-[510px]`, conforme o elemento. |
| Tabela | Cabeçalho fixo de `33px`, células com `16px` à esquerda e `12px` à direita, ícone e nome separados por `6px`. Colunas secundárias limitadas por `min(22%,179px)`, `min(17%,129px)` e `min(30%,150px)`. |
| Grade de arquivos | Duas colunas abaixo de `610px`, três a partir de `610px` e quatro a partir de `880px`, pela largura do viewport dos arquivos. Recuos laterais `24px`, gap `12px`, início e sobra final de `16px`. Estimativas do virtualizador de `32px` para título de grupo, `88px` para fileira de pastas e `240px` para fileira de arquivos. |
| Cartão de arquivo | Padding `9px`, gap `6px`, recuo horizontal `4px` no título. Arquivos recebem prévia e pastas usam um cartão sem prévia. |
| Inspetor e rodapé | Inspetor com padding `16px` e `20px` no topo, propriedades separadas por `10px`. Rodapé de `36px` com padding horizontal `16px`. |
| Diálogos e filtros | Modal do Onix com largura `min(400px,90vw)`, máximo de `90vh` de altura e padding `16px`. Busca com `min(500px,90vw)`, área de resultados de pelo menos `228px` e ações de pelo menos `36px`. Filtros com popover de `238px`, selects de `118px` e padding de `12px`. |
| Controles de base | `Button` tem alturas `24`, `32`, `36` e `40px` nas variantes `xs`, `sm`, `default` e `lg`. As versões de ícone usam lados de `24`, `32`, `36` e `40px`. `Input` mede `36px`, `Select` tem versões de `32` e `36px` e o checkbox mede `16px`. O `ActionButton` aplica a altura compacta de `30px`. |

## Componentes, estados e feedback

| Componente | Comportamento visual |
| --- | --- |
| Navegação lateral | Superfície `sidebar`, divisória à direita e texto `muted` nas ações de navegação. A seção atual recebe fundo `hover`, texto principal e peso `600`. |
| Botão de ação | `quiet` usa `ghost`, `outline` usa superfície `raised` e borda `input-border`, `primary` usa a sequência `primary` → `primary-hover` → `primary-pressed`. Um controle alternável com `aria-pressed` recebe fundo `hover` e texto `accent`. |
| Linha de arquivo | Hover usa `hover`. Linha selecionada usa `selection` inclusive sob o ponteiro. O botão do nome tem o contorno de foco deslocado `−3px` para dentro da linha. |
| Cartão de arquivo | Mantém a superfície `raised` no hover. A borda muda de `border` para `input-border`, e o cartão selecionado usa borda `focus`. A cor do provedor aparece no texto de metadados. |
| Inspetor | Aparece à direita ao selecionar um resultado, com fundo `sidebar`, divisória à esquerda, ícone de arquivo em `accent` e propriedades em duas colunas. |
| Campos e checkbox | Borda `input-border`, placeholder em `muted` e controle desabilitado com `50%` de opacidade nos primitivos. Checkbox marcado usa `primary` na borda e no fundo e branco no indicador. Validação usa `error`, com anel de `20%` no claro e `40%` no escuro nos primitivos. A seleção de texto nos campos usa `primary` e `primary-foreground`. |
| Foco | `button`, `input` e `select` recebem contorno global de `2px` com deslocamento de `1px`. Primitivos aplicam também anel `focus` de `3px` a `50%` em suas variantes de foco. |
| Elevação | Primitivos usam `shadow-xs` em campos e botões contornados, `shadow-sm` no Card base, `shadow-md` em popovers e selects, e `shadow-lg` em diálogos. `ActionButton` e cartões de provedores removem a sombra com `shadow-none`. |
| Movimento | Diálogo usa fade, zoom `95%` ↔ `100%` e `duration-200` (200 ms). Popover e select usam fade e zoom com deslocamento conforme o lado de abertura. Skeleton e ponto de atualização pulsam e usam `motion-reduce:animate-none`. |
| Estados do explorador | Skeleton acompanha o modo tabela ou cartões durante o carregamento. Há mensagens para lista vazia, busca sem resultados e falhas. O rodapé mostra contagem, informação de cache ou atualização, somente leitura e progresso de atualização quando aplicáveis. |

## Iconografia e composição

O Órbita usa os ícones importados do Onix como fonte exclusiva de iconografia. Consulte o [guia de iconografia do Órbita](iconografia.md), os [recursos visuais importados](../assets/onix/THIRD_PARTY_NOTICES.md) e as referências de composição [clara](../assets/onix/concept_light.png) e [escura](../assets/onix/concept_dark.png).

- **Fluent 2** fornece os ícones de sistema usados pelo `Icon`, com variante `regular` e tamanho padrão `16px`. O inspetor pede `24px`. O catálogo local inclui também ícones coloridos de arquivos e produtos. `components.json` declara Lucide para o gerador do shadcn. Os primitivos atuais `Select`, `Checkbox` e `Dialog` importam chevrons, marca de seleção e ícone de fechar da coleção local.
- A barra lateral combina fundo `brand` e ícone `onix-accent` na assinatura do Onix. O ícone do aplicativo em `assets/onix-icon.svg` usa fundo `#515bc0`, glifo branco e tela de `512 × 512` com retângulo de raio `108` em unidades do SVG.
- A janela combina navegação fixa à esquerda, barra de título com caminho e seletor de tema, toolbar do explorador, resultados em tabela ou grade, rodapé de status e inspetor contextual à direita. A busca abre em diálogo pela sidebar e pelos atalhos com `Ctrl` ou `⌘` e `F` ou `K`, conforme a plataforma e o atalho.

## Onde conferir no Onix

Caminhos relativos à raiz da cópia fornecida do Onix. A referência central é `src/app/globals.css`.

| Assunto | Arquivos |
| --- | --- |
| Identidade, tema e configuração | `AGENTS.md`, `components.json`, `src/app/globals.css`, `src/app/layout.tsx`, `src/components/theme-toggle.tsx` |
| Estrutura e janela | `src-tauri/tauri.conf.json`, `src-tauri/tauri.macos.conf.json`, `src/app/(workspace)/_components/workspace.tsx`, `src/app/(workspace)/_components/explorer-panel.tsx`, `src/components/layout/` |
| Explorador e estados | `src/components/file-browser/`, `src/hooks/use-virtual-file-rows.ts`, `src/app/(workspace)/_components/provider-feedback.tsx` |
| Controles e iconografia | `src/components/ui/`, `src/components/action-button.tsx`, `src/components/modal.tsx`, `src/components/provider-card.tsx`, `src/components/icon.tsx`, `src/components/icons/`, `assets/icons/fluent/SOURCE.md`, `assets/onix-icon.svg` |

## Botões no Órbita

Os componentes compartilhados do Órbita adotam as proporções do Button do shadcn: tamanho padrão de 36 px, compacto de 32 px, ícones em botão quadrado de 36 px, texto de 14 px e peso 500. O espaçamento horizontal é de 16 px no padrão e 12 px no compacto, com raio de 6 px. A variante default das ações comuns é preenchida com a cor primária do Órbita; no gpui-kit, essa apresentação corresponde a `ButtonVariant::Primary`. Botões que exibem somente ícones usam `Ghost`: fundo transparente em repouso e ícone na cor de texto do tema, com realce discreto no hover e no foco. Navegação e controles de seleção mantêm variantes apropriadas ao estado, enquanto exclusão usa a variante de perigo.
