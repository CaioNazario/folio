# 01 · Design tokens

Todos os tokens são CSS custom properties aplicadas no elemento raiz via `data-theme="dark" | "light"`. Dark é o padrão.

**Tema claro:** inspirado na paleta Catppuccin Latte (MIT): fundo cinza-lavanda (`#eff1f5`), sidebar um tom abaixo (`#e6e9ef`), cards brancos, texto grafite azulado (`#4c4f69`). O acento (links, foco, item selecionado, pasta aberta, pin) é neutro: branco no escuro e a cor do texto no claro. A única cor de destaque da interface é o roxo do Obsidian no badge da Entrada (`--inbox-badge`), além das cores dos chips de formato. Só as cores vêm de lá; o nome e a marca não.

## Cores

### Superfícies e linhas
| Token | Dark | Light | Uso |
|---|---|---|---|
| --bg | #000000 | #eff1f5 | Fundo do app, sidebar e área principal |
| --surf-1 | #0a0a0a | #e6e9ef | Campo de busca, fundo do palco do leitor |
| --surf-2 | #111113 | #ffffff | Botões, cards, linhas da lista da home, toolbar do palco, grupo do tema |
| --surf-4 | #1a1a1a | #dce0e8 | Borda direita da sidebar, borda da busca, fundo do arquivo selecionado, badge de versão, chip de formato, segmento de tema ativo |
| --pop | #141414 | #ffffff | Dropdowns, toast, botão de fullscreen |
| --hover | #101010 | #dce0e8 | Hover das linhas da sidebar |
| --hover-2 | #18181b | #f2f3f7 | Hover das linhas da lista da home |
| --hover-3 | #1e1e1e | #e6e9ef | Hover de itens de menu e do botão de fullscreen |
| --line-1 | #121212 | #dce0e8 | Borda inferior do header da sidebar, borda superior do rodapé |
| --line-2 | #161616 | #dce0e8 | Divisor entre Favoritos e Projetos |
| --line-3 | #1c1c1c | #e3e6ec | Guia da árvore, bordas do cabeçalho do doc e da toolbar, divisores da lista, hover de botões |
| --line-4 | #212121 | #ccd0da | Borda do palco |
| --line-8 | #303030 | #ccd0da | Bordas fortes que ainda restam (campos, divisores marcados). Cards e listas usam `--card-line` |
| --card-line | rgba(255,255,255,.07) | rgba(76,79,105,.08) | Borda fina (1px) de cards e listas (Home, Entrada, Lixeira, escolha do workspace) |
| --inbox-badge | #8a6cef | #7b5cf0 | Badge da contagem da Entrada, em tint: número nesta cor sobre ela a 15% |
| --fmt-pdf | #ff6b61 | #e0261b | Chip de formato: PDF |
| --fmt-docx | #5aaeff | #1e88e5 | Chip de formato: DOCX |
| --fmt-rtf | #8fa9d8 | #4a6fa5 | Chip de formato: RTF |
| --fmt-odt | #e6c84a | #a68a00 | Chip de formato: ODT |
| --fmt-xlsx | #4cc77f | #1f9d55 | Chip de formato: XLSX |
| --fmt-ods | #9ad35a | #5c9e1f | Chip de formato: ODS |
| --fmt-csv | #3cc7b8 | #0f9488 | Chip de formato: CSV e TSV |
| --fmt-epub | #ffad4a | #e07b00 | Chip de formato: EPUB |
| --fmt-md | #a48bff | #6c4ce6 | Chip de formato: MD |
| --fmt-txt | #a7adb5 | #6b7280 | Chip de formato: TXT |
| --fmt-jpeg | #ff7ab8 | #d6338a | Chip de formato: JPEG |
| --fmt-png | #d98af0 | #b03fcf | Chip de formato: PNG |
| --line-5 | #242424 | #ccd0da | Fundo do avatar |
| --line-6 | #282828 | #c5c9d4 | Borda de botões, do grupo de tema e do botão fullscreen |
| --line-9 | #3a3a3a | #acb0be | Borda em hover (botões e cards) |
| --bar | #2e2e2e | #bcc0cc | Borda de dropdowns e toast, divisor interno de dropdown, thumb da scrollbar |
| --bar-hover | #454545 | #9ca0b0 | Hover do thumb da scrollbar |
| --avatar-tx | #a9b0b8 | #5c5f77 | Letra do avatar |

### Texto
| Token | Dark | Light | Uso |
|---|---|---|---|
| --tx-1 | #ffffff | #4c4f69 | Texto primário (nomes, títulos, contagens) |
| --tx-2 | #e6e8ea | #4c4f69 | Cor base do app, texto do botão "Converter" |
| --tx-3 | #c3c8ce | #5c5f77 | Ícones de botões (⋮, fullscreen) |
| --tx-4 | #b9bfc6 | #5c5f77 | Item atual do breadcrumb |
| --tx-5 | #afafaf | #6c6f85 | Rótulos de seção da sidebar, ícones de favoritos, texto da toolbar do palco |
| --tx-6 | #9aa1a9 | #6c6f85 | Breadcrumb |
| --tx-7 | #8b9299 | #6c6f85 | Subtítulo da home, chevron do "Converter" |
| --tx-8 | #7d848c | #6c6f85 | Descrições, metadados, "Converter para", pin inativo |
| --tx-9 | #6b727b | #6c6f85 | Rótulos de seção da home, nota de rodapé do dropdown |
| --tx-10 | #5f666f | #7c7f93 | Texto vazio de favoritos, contagens mono da home, segmento de tema inativo |

### Accent e semânticas
| Token | Dark | Light | Uso |
|---|---|---|---|
| --accent | #ffffff | #4c4f69 | Links, hover do pin |
| --accent-2 | #e6e6e6 | #3c3f58 | Hover de links |
| --nav-accent | #ffffff | #4c4f69 | Barra do arquivo selecionado, pasta aberta, pin ativo, ícone do tema ativo |
| --plus | #ffffff | #4c4f69 | Ícone "+" do botão Importar |
| --icon | #787f88 | #7c7f93 | Ícones de cards, pasta fechada |
| --success | #6fbf86 | #40a02b | Ponto do toast de sucesso. O protótipo usa `--teal` (#6fb3a8 / #2c7a6e); o verde deixa o sucesso mais claro |
| --danger | #c98b7f | #d20f39 | "Mover para lixeira", ponto do toast de erro |

### Página (papel)
| Token | Dark | Light | Uso |
|---|---|---|---|
| --paper | #efece5 | #ffffff | Fundo da página |
| --paper-tx | #22242a | #22242a | Texto da página |
| --paper-mut | #8a857a | #8a857a | Kicker (instituição) |
| --paper-mut2 | #6c6960 | #6c6960 | Linha de autoria |
| --paper-rule | #d8d3c8 | #d8d3c8 | Régua sob o cabeçalho |
| --paper-edge | transparent | #dce0e8 | Borda da página (só no light) |

### Reservados (definidos, não usados na v5)
`--bg-rail`, `--surf-3`, `--line-7`, `--sel`, `--tx-0`, `--tx-11`, `--ring`, `--icon-2`, `--teal-line`, `--acc-line`, `--add-bg/--add-tx`, `--del-bg/--del-tx`, `--mod-bg/--mod-tx`. Foram feitos para timeline de versões e diff. Os valores estão no bloco `<style>` do protótipo.

### Fora dos tokens (hardcoded)
- Html/body no light: `#ffffff`
- Hover do thumb da scrollbar e letra do avatar viraram os tokens `--bar-hover` e `--avatar-tx`, com valor no light (`10-known-issues.md`, item 3)

## Sombras e profundidade

A profundidade vem de três camadas, da mais baixa para a mais alta: o fundo da página (`--bg`), os cards e listas (`--surf-2`, um tom acima, com a borda fina `--card-line` e `--shadow-card`) e o que flutua (dropdown, toast, diálogo, com `--shadow-2`). Sombra é sempre suave e difusa: duas camadas, uma curta e nítida colada no elemento e uma longa e fraca embaixo. No tema claro, a sombra é tingida com o tom do texto (`rgb(76,79,105)`), não preta, para não sujar o fundo.

| Token | Dark | Light |
|---|---|---|
| --shadow-card (cards e listas) | 0 1px 2px rgba(0,0,0,.6), 0 8px 24px rgba(0,0,0,.35) | 0 1px 2px rgba(76,79,105,.06), 0 8px 24px rgba(76,79,105,.08) |
| --shadow-card-hover (card de ação em hover; Tailwind `shadow-lift`) | 0 2px 4px rgba(0,0,0,.6), 0 12px 32px rgba(0,0,0,.45) | 0 2px 4px rgba(76,79,105,.08), 0 12px 32px rgba(76,79,105,.14) |
| --shadow-1 (página) | 0 10px 30px rgba(0,0,0,.45) | 0 6px 20px rgba(76,79,105,.10) |
| --shadow-2 (dropdown, toast) | 0 14px 34px rgba(0,0,0,.5) | 0 14px 34px rgba(76,79,105,.16) |

## Tipografia
- **Fonte do sistema** (`system-ui, sans-serif`): UI. O Folio não empacota fonte de interface: usa a que o sistema escolhe, como os apps nativos. No Android é a fonte do aparelho (Roboto, ou a do fabricante, como a MiSans da Xiaomi); no Linux, a fonte padrão sem serifa do fontconfig. O tamanho óptico ajusta o desenho da letra ao tamanho: mais aberta e legível nos textos pequenos
- **IBM Plex Mono** 400/500: contagens, datas, breadcrumb, badges, toolbar
- **Georgia**, 'Times New Roman', serif: corpo da página do documento
- **Source Serif 4** 600: só o wordmark "Folio" (não carregado no protótipo, cai para Georgia; carregar ou converter o logo em path)
- Base: `--text-body` (15px), peso 450 (o texto comum; numa fonte do sistema sem esse peso, o motor usa o 400), `-webkit-font-smoothing: antialiased`

### Escala

Todo tamanho de texto da interface vem desta escala, exposta ao Tailwind como `text-micro` … `text-display`; os tamanhos padrão do Tailwind estão desligados (`--text-*: initial`), e valor arbitrário (`text-[13px]`) não é usado. Nenhum texto da interface fica abaixo de 11px: numa tela comum (1080p, escala 1), letra menor que isso parece borrada, não pequena. O conteúdo dos documentos (página, tabela, livro) tem tamanhos próprios, fora desta escala.

| Token | Tamanho | Uso |
|---|---|---|
| `--text-micro` | 11px | Contagens, datas e badge da sidebar, breadcrumb, chip de formato |
| `--text-caption` | 12px | Rótulo de seção, contagem e data da home |
| `--text-meta` | 13px | Descrições, meta, caminho do rodapé, botão Converter, toast |
| `--text-ui` | 14px | Linhas de nav, menus, títulos de card |
| `--text-body` | 15px | Corpo, subtítulo, base da página |
| `--text-heading` | 16px | Título do documento |
| `--text-display` | 28px | Título da home |

As specs de tela (02 em diante) ainda citam o tamanho de texto em px do protótipo. Cada um vale pelo token correspondente: 9, 10 e 10.5 → `micro`; 11 → `caption`; 12 e 12.5 → `meta`; 13 → `ui`; 14 → `body`; 15 → `heading`; 26 → `display`. Isso vale só para tamanho de texto, não para espaçamento, raio ou altura.

| Estilo | Fonte | Tamanho/peso | Extras |
|---|---|---|---|
| Título da home | Sans | display / 600 | letter-spacing -0.01em |
| Título do documento | Sans | heading / 600 | letter-spacing -0.005em |
| Corpo / subtítulo | Sans | body / 450 | |
| Linhas de nav, menus, títulos de card | Sans | ui / 450–500 | |
| Botão Converter, toast | Sans | meta / 450 | |
| Descrições, meta, caminho do rodapé | Sans | meta / 450 | |
| Rótulo de seção | Sans | caption / 600 | uppercase, letter-spacing 0.04em |
| Contagem e data (home) | Mono | caption / 400 | |
| Breadcrumb | Mono | micro / 400 | |
| Contagens, datas e badge (sidebar) | Mono | micro / 400 | |
| Chip de formato | Mono | micro / 500 | |

## Raios
| Valor | Uso |
|---|---|
| 7px | Página, chip de formato |
| 8px | Botão de pin, badge de versão |
| 10px | Avatar, segmento de tema, botão de fullscreen |
| 12px | Linhas da sidebar, botões do cabeçalho, itens de menu |
| 14px | Botão Importar, busca, grupo do tema |
| 16px | Palco do leitor |
| 18px | Cards, lista da home, dropdowns, toast |
| 50% | Ponto do toast |

## Espaçamento
Sem escala formal. Valores recorrentes: 2, 5, 6, 7, 8, 9, 10, 12, 14, 18, 20, 32, 36, 40, 72. Gaps internos de linha: 8–9px. Padding de cards: 14px.

## Motion
| Duração | Easing | Onde |
|---|---|---|
| 150ms | ease | Opacidade/cor do pin, fundo/cor do segmento de tema |
| 160ms | ease | Crossfade dos ícones maximizar/minimizar |
| 180ms | ease | Cor do ícone da pasta |
| 200ms | ease | Opacidade dos ícones de pasta, raio do palco, padding da área de leitura |
| 260ms | cubic-bezier(.32,.72,.34,1) | Escala dos ícones de pasta (0.9 ↔ 1) |
| 320ms | cubic-bezier(.32,.72,.34,1) | Altura e opacidade do conteúdo da pasta ao abrir e fechar (`03-sidebar.md`); largura da coluna da sidebar ao recolher e mostrar (`02-layout.md`) |
| 0ms | — | Rotação do chevron (sem transição) |
| 2600ms | — | Auto-dismiss do toast |

## Scrollbar
11px, thumb `--bar` com raio 14 e borda transparente de 3px (`background-clip: content-box`), hover do thumb `--bar-hover`, track transparente. Firefox: `scrollbar-width: thin; scrollbar-color: var(--bar) transparent`.

## Links
`a { color: var(--accent); text-decoration: none }` · `a:hover { color: var(--accent-2) }`
