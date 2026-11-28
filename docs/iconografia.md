# Iconografia do Órbita

**O Órbita usa exclusivamente os ícones importados do Onix Desktop em `assets/onix/`.** Essa regra vale para navegação, ações, controles, estados, tipos de arquivo, marcas de provedores e ícones do aplicativo. Ao montar a interface em GPUI, substitua os ícones padrão que vierem com componentes pelos equivalentes da coleção local.

## Onde encontrar os ícones

| Uso | Caminho a partir da raiz do Órbita |
| --- | --- |
| Navegação, ações e estados | `assets/onix/icons/fluent/<tamanho>/<variante>/<nome>.svg` |
| Tipos de arquivo | [`assets/onix/icons/fluent/files/`](../assets/onix/icons/fluent/files/), por tamanho, variante `color` e densidade quando houver |
| Produtos Microsoft | [`assets/onix/icons/fluent/launch/`](../assets/onix/icons/fluent/launch/), por tamanho, variante `color` e densidade quando houver |
| Marca OneDrive | [`assets/onix/icons/brands/onedrive.svg`](../assets/onix/icons/brands/onedrive.svg) |
| PNGs gerados no Onix | [`assets/onix/generated-png/`](../assets/onix/generated-png/), organizados em `files/` e `products/` |
| Identidade do aplicativo de origem | [`assets/onix/onix-icon.svg`](../assets/onix/onix-icon.svg) e [`assets/onix/app-icons/`](../assets/onix/app-icons/) para PNG, ICO e ICNS de distribuição |

As imagens `concept_light.png` e `concept_dark.png` em `assets/onix/` são referências de composição para os dois temas.

## Como escolher e aplicar

- Procure pelo significado da ação. Para controles comuns, use a variante `regular` de **16 px** como padrão, seguindo o Onix. Use **24 px** quando o ícone fizer parte de um elemento de destaque, como o cabeçalho do inspetor. A coleção de sistema inclui tamanhos de 10, 12, 16, 20, 24, 28, 32 e 48 px, com disponibilidade por ícone e variante.
- Prefira SVG para ícones de interface. Use PNG quando o recurso correspondente estiver disponível nesse formato e o uso pedir raster, escolhendo a densidade disponível mais adequada. Preserve o nome e a variante do arquivo de origem.
- Aplique as cores semânticas do [design system do Onix](design-system-onix.md) aos ícones monocromáticos na renderização. Use a cor do texto para ações comuns, a cor secundária para ações discretas e o destaque do Onix quando a interface pedir ênfase. Mantenha as cores originais de marcas, produtos e ícones coloridos de arquivos. Preserve os arquivos importados.
- Quando faltar um ícone específico, procure uma representação equivalente no acervo. Use [`document.svg`](../assets/onix/icons/fluent/16/regular/document.svg) para um tipo de arquivo sem ícone específico. Se uma ação puder ser expressa com texto, use um rótulo claro. Botões somente com ícone também precisam de um nome acessível que descreva a ação.

## Exemplos

| Ação ou item | Arquivo importado |
| --- | --- |
| Buscar | [`search.svg`](../assets/onix/icons/fluent/16/regular/search.svg) |
| Pasta | [`folder.svg`](../assets/onix/icons/fluent/16/regular/folder.svg) |
| Filtrar | [`filter.svg`](../assets/onix/icons/fluent/16/regular/filter.svg) |
| Fechar | [`dismiss.svg`](../assets/onix/icons/fluent/16/regular/dismiss.svg) |
| Documento do Word (`.docx`) | [`docx.svg`](../assets/onix/icons/fluent/files/48/color/docx.svg) |

Os registros da importação descrevem separadamente as origens e os termos dos ícones de sistema, dos recursos de marca e das imagens de conceito. Consulte o [inventário Fluent](../assets/onix/icons/fluent/SOURCE.md) e os [avisos de terceiros](../assets/onix/THIRD_PARTY_NOTICES.md).
