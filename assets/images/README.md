# Imagens da interface

As três ilustrações de tema são cópias dos PNGs fornecidos, preservando a resolução e a transparência originais. Estão embutidas no aplicativo e disponíveis pelo `AppAssets` em desenvolvimento e no pacote compilado.

| Imagem | Constante em `crate::assets` |
| --- | --- |
| `theme-light.png` | `THEME_LIGHT` |
| `theme-dark.png` | `THEME_DARK` |
| `theme-system.png` | `THEME_SYSTEM` |

Uso em uma view GPUI:

```rust
use gpui_kit::{img, prelude::*, px};
use crate::assets;

img(assets::THEME_LIGHT).w(px(220.))
```

Troque a constante por `THEME_DARK` ou `THEME_SYSTEM` para usar as outras imagens. Os caminhos `images/theme-light.png`, `images/theme-dark.png` e `images/theme-system.png` também podem ser passados diretamente para `img`.
