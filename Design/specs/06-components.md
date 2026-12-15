# 06 · Componentes compartilhados

## Botão secundário
Borda 1px `--line-6`, fundo `--surf-2`, fonte herdada. Hover: fundo `--line-3` (no botão Importar, também borda `--line-9`).
| Variante | Padding / tamanho | Raio | Texto |
|---|---|---|---|
| Importar (sidebar) | 8px 10px, 100% | 14 | 13/500 `--tx-1` |
| Converter | 6px 12px | 12 | 12.5 `--tx-2` |
| Ícone (Mais) | 30×29 | 12 | ícone 15 `--tx-3` |
| Ícone pequeno (fullscreen) | 26×24, fundo `--pop` | 10 | ícone 13 `--tx-3` |
| Perigo (confirmar lixeira de pasta) | 6px 12px | 12 | 12.5 `--danger` |

## Campo de texto
Mesma família do botão secundário: borda 1px `--line-6`, fundo `--surf-2`, raio 12, `padding: 6px 10px`, 13px `--tx-1`, placeholder `--tx-8`. Foco: borda `--line-9`, sem anel. Com erro: borda `--danger`, e a mensagem abaixo do campo em 12px `--danger`.

## Linha de navegação (sidebar)
Raio 12, gap 8, cursor pointer, hover `--hover`. Padding vertical 5px (arquivos e recentes) ou 6px (pastas), horizontal 8px. Nome 13px com ellipsis.

## Botão de pin
Aparece em favoritos, pastas, arquivos da árvore e recentes.
- Margin-left auto, `padding: 2px`, raio 8, ícone Lucide `pin` 12px
- Cor: fixado `--nav-accent`, não fixado `--tx-8`
- Opacidade: fixado 1; não fixado e linha em hover 0.85; caso contrário 0
- Hover no próprio botão: opacidade 1, cor `--accent`
- Transição: opacidade e cor 150ms ease
- title: "Adicionar aos favoritos" ou "Remover dos favoritos"
- Clique: `stopPropagation` (não abre a linha) e alterna o favorito
- O hover é rastreado **por linha e por contexto**: o mesmo arquivo em Recentes e na árvore são linhas diferentes

## Card
Padding 14, classe `card` (raio 18, borda 1px `--card-line`, fundo `--surf-2`, sombra `--shadow-card`; `01-tokens.md`, "Sombras e profundidade"). Hover: a sombra cresce para `--shadow-card-hover` em 200ms, sem mover o card (deslocar texto com `transform` borra no WebKitGTK).

## Rótulo de seção
11/600, uppercase, letter-spacing 0.04em. Sidebar `--tx-5`, home `--tx-9`.

## Dropdown
Fundo `--pop`, borda 1px `--bar`, raio 18, padding 5, sombra `--shadow-2`, z-index 40. Itens com raio 12, `padding: 7px 9px`, 13px, hover `--hover-3`. Abre 38px abaixo do topo do grupo de botões, sem animação.

## Diálogo
- Painel com a aparência do dropdown e do toast: fundo `--pop`, borda 1px `--bar`, raio 18, sombra `--shadow-2`
- Largura 440 (no máximo a janela menos 32), `padding: 18px`, altura máxima 80% da janela com rolagem interna, centralizado pelo layout (grid no fundo escurecido), nunca por `translate(-50%)`, que borra o texto numa altura ímpar (`hurdle.md`), z-index 50 (acima do dropdown, abaixo do toast)
- Fundo escurecido: `--bg` com 60% de opacidade
- Título no estilo do título do documento (15/600 `--tx-1`); à direita, o botão Fechar no estilo "Ícone pequeno" do botão secundário, com o ícone Lucide `x` e title "Fechar"
- Fecha com `Esc`, clique fora ou o botão Fechar; o foco volta para quem abriu
- Sem animação de entrada ou saída

## Diálogo de link externo
- Não é um componente do app: é o diálogo nativo do sistema, aberto pelo Rust (`specs/07-reader.md`, "Diálogo Abrir link externo?"). Um diálogo no WebView poderia ser respondido por um script. Os textos vêm do i18n (`document.externalLink`); o host e o endereço completo, do Rust

## Diálogo de nome
- Dialog (acima) com um formulário: o campo do nome, com rótulo acessível, foco e texto selecionado ao abrir, e o botão primário à direita, desabilitado com o campo vazio. `Enter` envia.
- Sufixo opcional logo depois do campo, Mono 12px `--tx-8`, que não se edita (a extensão de um documento ao renomear).
- Quem valida o nome é o core: um nome recusado mostra o motivo abaixo do campo, 12px `--danger`, e o diálogo continua aberto. Fechar descarta o que foi digitado.

## Toast
- Absoluto: `bottom: 26px`, centralizado pela margem (`left: 0; right: 0; margin: 0 auto; width: fit-content`), não por `translateX(-50%)`, que borra o texto numa largura ímpar (`hurdle.md`). z-index 60
- Flex, gap 11, `padding: 10px 14px`, raio 18, fundo `--pop`, borda 1px `--bar`, sombra `--shadow-2`
- Ponto 7×7 circular + texto 12.5px. O ponto diz o tom: `--success` no toast de sucesso, `--danger` no de erro (erro do backend, conversão que falhou, link que o Folio não abre, Propriedades que não carregam, importação que deixou arquivo de fora, seletor do sistema que não abriu)
- Some sozinho após 2600ms. Um toast novo substitui o anterior e reinicia o timer
- **Fixo:** um toast fixo não some sozinho; fica até outro toast substituí-lo (a conversão em andamento, `specs/08-conversao.md`)
- **Ação:** um botão de texto opcional no fim ("Cancelar"): 12.5px/500 `--tx-1`, `padding: 2px 6px`, raio 10, hover e foco `--hover-3`
- Sem animação de entrada ou saída no protótipo

## Chip de formato / badge
- Chip: Mono 9/500, `padding: 2px 4px`, raio 7, largura 34px, em **tint**: o texto na cor do formato e o fundo na mesma cor a 15% de opacidade. A cor tem um tom por tema, mais escuro no claro e mais claro no escuro, para o texto manter o contraste. A cor ajuda a achar o tipo de arquivo de relance; o texto continua dizendo o formato, então a cor nunca é a única pista:
  - PDF: vermelho, `--fmt-pdf`
  - DOCX: azul, `--fmt-docx`
  - RTF: azul acinzentado, `--fmt-rtf`
  - ODT: amarelo, `--fmt-odt`
  - XLSX: verde, `--fmt-xlsx`
  - ODS: verde-limão, `--fmt-ods`
  - CSV e TSV: verde-água, `--fmt-csv`
  - EPUB: laranja, `--fmt-epub`
  - MD: roxo, `--fmt-md`
  - TXT: cinza, `--fmt-txt`
  - JPEG: rosa, `--fmt-jpeg`
  - PNG: magenta, `--fmt-png`
- Badge de versão: Mono 10, `padding: 2px 5px`, raio 8, fundo `--surf-4`, `--tx-1`
