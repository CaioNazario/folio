# 01 · Design tokens

Os valores são os da referência v9 (`Design/v9/specs/02-cores.md`), que manda em caso de diferença; o extrator avisa quando algum não bate. ODS e JPEG não aparecem nela: seguem a mesma regra, a cor do escuro com 42% de preto no claro.

Todos os tokens são CSS custom properties aplicadas no elemento raiz via `data-theme="dark" | "light"`. Dark é o padrão.

**Tema claro:** inspirado na paleta Catppuccin Latte (MIT): fundo cinza-lavanda (`#eff1f5`), sidebar um tom abaixo (`#e6e9ef`), cards brancos, texto grafite azulado (`#4c4f69`). O acento (links, foco, item selecionado, pasta aberta, pin) é neutro: branco no escuro e a cor do texto no claro. As únicas cores de destaque da interface são as dos formatos e as das anotações. Só as cores vêm de lá; o nome e a marca não.

## Cores

### Superfícies e linhas
| Token | Dark | Light | Uso |
|---|---|---|---|
| --bg | #000000 | #eff1f5 | Fundo do app e da área principal |
| --surf-1 | #0d0d0e | #f7f8fa | Cards e listas |
| --bg-rail | #070707 | #e6e9ef | Fundo da sidebar e da gaveta |
| --surf-2 | #151517 | #ffffff | Barra de pesquisa e campos, hover das linhas da sidebar, botões do rodapé, menus, janela, cartão de anotação |
| --surf-3 | #1f1f22 | #dfe3ea | Botões, linha selecionada, campo de página |
| --surf-4 | #2b2b2f | #ccd0da | Hover de botão, trilho do progresso, segmento ativo |
| --pop | #151517 | #ffffff | Menus, botões flutuantes |
| --hover-2 | #151517 | #ffffff | Hover das linhas de lista |
| --hover-3 | #1f1f22 | #dfe3ea | Hover de itens de menu |
| --line-3 | #212124 | #d9dde5 | Guia da árvore, borda da sidebar, do rodapé dela e da busca, borda do cabeçalho do doc, divisores da lista, hover de botões |
| --line-8 | #333338 | #bcc0cc | Bordas fortes que ainda restam (campos, divisores marcados). Cards e listas usam `--card-line` |
| --card-line | #212124 | #d9dde5 | Borda fina (1px) de cards e listas (Home, Entrada, Lixeira, escolha do workspace) |
| --fmt-pdf | #ee5a50 | #8a342e | Formato: PDF |
| --fmt-docx | #4a9fee | #2b5c8a | Formato: DOCX |
| --fmt-rtf | #7f9bd0 | #4a5a79 | Formato: RTF |
| --fmt-odt | #cdb03a | #776622 | Formato: ODT |
| --fmt-xlsx | #3fb673 | #256a43 | Formato: XLSX |
| --fmt-ods | #9ad35a | #597a34 | Formato: ODS |
| --fmt-csv | #33b3a5 | #1e6860 | Formato: CSV e TSV |
| --fmt-epub | #e8963a | #875722 | Formato: EPUB |
| --fmt-md | #957bf5 | #56478e | Formato: MD |
| --fmt-txt | #98a0aa | #585d63 | Formato: TXT |
| --fmt-jpeg | #ff7ab8 | #94476b | Formato: JPEG |
| --fmt-png | #c97be0 | #754782 | Formato: PNG |
| --line-6 | #333338 | #bcc0cc | Borda de botões, do grupo de tema e do botão fullscreen |
| --line-9 | #3a3a3a | #acb0be | Borda em hover (botões e cards) |
| --bar | #333338 | #bcc0cc | Borda de dropdowns e toast, divisor interno de dropdown, thumb da scrollbar |
| --bar-hover | #454545 | #9ca0b0 | Hover do thumb da scrollbar |

### Texto
| Token | Dark | Light | Uso |
|---|---|---|---|
| --tx-1 | #ffffff | #3c3f58 | Texto primário (nomes, títulos) |
| --tx-2 | #e6e8ea | #4c4f69 | Cor base do app, texto do botão "Converter" |
| --tx-3 | #b9bfc6 | #5c5f77 | Ícones de botões (⋮, fullscreen) |
| --tx-4 | #b9bfc6 | #5c5f77 | Texto secundário |
| --tx-5 | #b9bfc6 | #5c5f77 | Ícones secundários: menu de contexto, rótulo do arraste, limpar busca, barras do documento, da planilha e do EPUB, seletor de pastas |
| --tx-6 | #b9bfc6 | #5c5f77 | Texto discreto |
| --tx-7 | #8f979f | #666980 | Subtítulo da home, chevron do "Converter" |
| --tx-8 | #8f979f | #666980 | Descrições, metadados, "Converter para", pin inativo, contagens, datas e rótulos de seção da sidebar |
| --tx-9 | #8f979f | #666980 | Rótulos de seção da home, nota de rodapé do dropdown |
| --tx-10 | #8f979f | #666980 | Texto vazio da sidebar, contagens mono da home, segmento inativo das opções do EPUB |

### Accent e semânticas
| Token | Dark | Light | Uso |
|---|---|---|---|
| --accent | #ffffff | #3c3f58 | Links, hover do pin |
| --accent-tx | #000000 | #ffffff | Texto e ícone sobre `--accent` |
| --accent-2 | #e6e6e6 | #3c3f58 | Hover de links |
| --nav-accent | #ffffff | #3c3f58 | Pasta aberta, pin ativo, ícone atual na grade de ícones de pasta, filtro de formato ligado na busca, aba da planilha aberta, marca da linha de cabeçalho da planilha, capítulo atual no sumário e opção escolhida nas opções de leitura do EPUB |
| --icon | #787f88 | #7c7f93 | Ícones dos cards, da grade de ícones de pasta, do seletor de pastas e das pastas na Lixeira |
| --success | #6fbf86 | #40a02b | Ponto do toast de sucesso. |
| --danger | #c98b7f | #d20f39 | Botão Perigo, erro de campo, ponto do toast de erro |

### Página (papel)
| Token | Dark | Light | Uso |
|---|---|---|---|
| --paper | #efece5 | #ffffff | Fundo da página |
| --paper-alt | #e5e1d8 | #f3f1ec | Fundo de código e cabeçalho de tabela na página |
| --paper-tx | #22242a | #22242a | Texto da página |
| --paper-mut | #6c6960 | #6c6960 | Kicker (instituição) |
| --paper-mut2 | #6c6960 | #6c6960 | Linha de autoria |
| --paper-rule | #d8d3c8 | #d8d3c8 | Régua sob o cabeçalho |
| --paper-edge | transparent | #dce0e8 | Borda da página (só no light) |

A página do livro EPUB tem três cores (`17-epub.md`, "Cores"). Papel usa `--paper` e `--paper-tx`; Branca e Escura têm tokens próprios, iguais nos dois temas:

| Token | Valor | Uso |
|---|---|---|
| --page-white | #ffffff | Fundo da página Branca |
| --page-white-tx | #1c1c1e | Texto da página Branca |
| --page-dark | #1d1d1f | Fundo da página Escura |
| --page-dark-tx | #e4e2dd | Texto da página Escura |

### Reservados (definidos, não usados)

`--line-7`, `--tx-0`, `--tx-11`, `--ring`, `--icon-2`, `--teal-line`, `--acc-line`, `--add-bg/--add-tx`, `--del-bg/--del-tx`, `--mod-bg/--mod-tx`: para versões e diff, que estão fora do escopo.

### Fora dos tokens (hardcoded)
- Html/body no light: `#ffffff`
- Hover do thumb da scrollbar virou o token `--bar-hover`, com valor no light (`10-known-issues.md`, item 3)

## Sombras e profundidade

Os cards não têm sombra: separam-se do fundo pela cor (`--surf-1`) e pela borda. Sombra é só do que flutua ou é papel. No tema claro, ela é tingida com o tom do texto, não preta.

| Token | Dark | Light | Uso |
|---|---|---|---|
| --shadow-1 | 0 2px 10px rgba(0,0,0,.5) | 0 2px 10px rgba(76,79,105,.14) | Prévias e botões flutuantes |
| --shadow-2 | 0 14px 40px rgba(0,0,0,.6) | 0 14px 34px rgba(76,79,105,.2) | Menus, janelas, aviso, sidebar por cima do conteúdo |

## Tipografia
- **Cantarell** 400 e 700 (`--font-sans`): a interface. Empacotada pelo Fontsource (OFL), igual em todas as plataformas. Os pesos 450 e 500 usam o 400, e o 600 usa o 700. Fallback: `system-ui, sans-serif`
- **Literata** variável, normal e itálica (`--font-serif`): a leitura, nas páginas de MD, TXT e RTF e no EPUB com a fonte "Leitura". Empacotada pelo Fontsource (OFL). Fallback: Georgia, serif
- **IBM Plex Mono** 400/500 (`--font-mono`): só código dentro dos documentos. Contagens e datas usam Cantarell com algarismos tabulares (`tabular-nums`)
- **Wordmark "Folio":** SVG (`09-assets.md`)
- Base: 15px / 400, linha 1,4, `-webkit-font-smoothing: antialiased`. Só existem os pesos 400 e 700

### Escala

Todo tamanho de texto da interface vem desta escala, exposta ao Tailwind como `text-micro` … `text-display`; os tamanhos padrão do Tailwind estão desligados (`--text-*: initial`), e valor arbitrário (`text-[13px]`) não é usado. Nenhum texto da interface fica abaixo de 11px: numa tela comum (1080p, escala 1), letra menor que isso parece borrada, não pequena. O conteúdo dos documentos (página, tabela, livro) tem tamanhos próprios, fora desta escala.

| Token | Tamanho | Uso |
|---|---|---|
| `--text-micro` | 12px | Marca do formato, abas do livro |
| `--text-caption` | 13px | Autor, contagens, datas, rótulo de seção da sidebar e dos menus, ajuda |
| `--text-meta` | 14px | Etiquetas, trecho e nota das anotações |
| `--text-ui` | 15px | Linhas, menus, botões, campos, título do documento, aviso |
| `--text-subheading` | 16px | Barra de pesquisa da Home, título do card "Continuar lendo" |
| `--text-heading` | 17px | Título de seção, título de diálogo |
| `--text-title` | 25px | Título na janela Informações (o subtítulo tem 18px) |
| `--text-display` | 28px | Título da view ("Documentos", "Entrada", "Lixeira") |

Cada estilo completo, com linha, peso e cor, está em `Design/v9/specs/01-tipografia.md`.

## Espaçamento

Sem escala formal: cada peça usa os valores da tela dela em `Design/v9/specs/telas/`.

## Motion
| Duração | Easing | Onde |
|---|---|---|
| 120ms | ease | Fundo e cor de botões e linhas, opacidade do pin |
| 160ms | ease | Prévia da grade subindo 4px, crossfade dos ícones de tela cheia |
| 200ms | ease | Opacidade dos ícones de pasta |
| 260ms | cubic-bezier(.32,.72,.34,1) | Escala dos ícones de pasta (0.9 ↔ 1) |
| 320ms | cubic-bezier(.32,.72,.34,1) | Altura e opacidade do conteúdo da pasta ao abrir e fechar (`03-sidebar.md`); largura da coluna da sidebar ao recolher e mostrar (`02-layout.md`) |
| 2600ms | — | Auto-dismiss do toast |

## Scrollbar
11px, thumb `--bar` com raio 14 e borda transparente de 3px (`background-clip: content-box`), hover do thumb `--bar-hover`, track transparente. Firefox: `scrollbar-width: thin; scrollbar-color: var(--bar) transparent`.

## Links
`a { color: var(--accent); text-decoration: none }` · `a:hover { color: var(--accent-2) }`

## Raios

| Onde | Raio |
|---|---|
| Miniatura da sidebar, a imagem | 3 |
| Miniatura da sidebar, a caixa | 4 |
| Capa | 7 |
| Capa pequena, na linha da lista | 5 |
| Linha da sidebar, item de menu, segmento, etiqueta | 8 |
| Botão de ícone, filtro, aba | 9 |
| Botão, página de MD, TXT e RTF | 10 |
| Página do livro, botão flutuante | 12 |
| Barra de pesquisa da Home, barras de ferramentas | 13 |
| Busca da sidebar e campos | 12 |
| Aviso | 12 |
| Card, menu, popover | 14 |
| Diálogo e janela | 17 |

Redondos de verdade só as bolinhas de cor, o avatar e as barras de progresso.

## Fontes escolhidas pelo usuário

O usuário troca a fonte da **interface** e a de **leitura** no seletor da sidebar (`03-sidebar.md`, 3.4). Cantarell e Literata são o padrão.

- A escolha entra na frente da pilha: `--font-sans` e `--font-serif` começam por `var(--font-interface, …)` e `var(--font-reading, …)`, definidas no elemento raiz. A shadow root do EPUB herda as duas.
- É aplicada antes da primeira pintura, junto com o tema, para a tela não piscar.
- Uma fonte que saiu do sistema cai no padrão, sem erro, e a preferência continua guardada.
- PDF, DOCX e ODT não mudam: usam as fontes do documento. A fonte do código também não.

## Cores das anotações

Iguais nos dois temas (`18-anotacoes.md`). Aparecem só nas marcas, nos cartões e nas bolinhas de cor.

| Token | Valor |
|---|---|
| --ann-red | #e5484d |
| --ann-yellow | #f2b81f |
| --ann-green | #46b46a |
| --ann-blue | #3b82f6 |
| --ann-purple | #a15bd6 |

## Cores dos modelos de capa

Iguais nos dois temas: são o desenho da prévia de um documento (`04-home.md`, "Capa"; `Design/v9/specs/04-previas.md`).

| Token | Valor | Uso |
|---|---|---|
| --cover-paper | #f5f2eb | Papel |
| --cover-ink | #22242a | Título e primeira linha da planilha |
| --cover-line | #c9c5bb | Linhas de texto |
| --cover-section | #6c6960 | Barra de seção do DOCX |
| --cover-bullet | #957bf5 | Marcadores do MD |
| --cover-odt | #33415c | Faixa do ODT |
| --cover-odt-title | #ffffff | Título sobre a faixa do ODT |
| --cover-xlsx | #2c8f57 | Faixa do XLSX |
| --cover-csv | #33b3a5 | Faixa do CSV e TSV |
| --cover-ods | #6fa83a | Faixa do ODS |
| --cover-grid | #d3cfc4 | Linhas da grade da planilha |
| --cover-cell | #b4b0a6 | Barras das células da planilha |
