# 17 · EPUB

A exibição de livros EPUB no palco da view de documento (`05-document-view.md`): o leitor reflowable, o fixed-layout, o sumário e as opções de leitura. O comportamento está em `specs/14-epub.md`. A técnica (shadow root, colunas CSS, escala do fixed-layout) depende do spike S11 dessa spec; o que ele mudar volta para cá.

## Palco

O capítulo é montado numa **shadow root** dentro do palco, com o CSS do livro (`specs/14-epub.md`, "Capítulos"), para que o CSS do livro não mude a interface e a interface não mude o livro. O contêiner corta o que passa dele, inclusive `position: fixed` do livro, com `position: relative; overflow: hidden; contain: layout paint` (o spike S11 mediu que só `overflow: hidden`, com ou sem `position: relative`, não prende o `fixed`; é o `contain: layout paint` que prende). Um capítulo por vez fica no DOM. O host da shadow root, dentro do contêiner, tem `all: initial; display: block; font-family: serif; direction: ltr; unicode-bidi: normal`: o `all: initial` do WebKit não zera `font-family` nem `direction`. Um só `<style>` dentro da shadow root leva o CSS do livro e, depois dele, a folha do Folio (nada de `adoptedStyleSheets`, onde o `@font-face` não vale, nem `<style>` no `index.html`, que faria o Tauri usar `nonce` e bloquear o `<style>` da shadow root).

### Reflowable

- **Página:** a moldura da página do Folio (5.5): largura 97%, altura 97%, raio 7, sombra `--shadow-1`, borda 1px `--paper-edge`. Fundo e texto: ver "Cores". No fullscreen (`14-fullscreen.md`), a página ocupa o palco inteiro, sem moldura.
- **Coluna de texto:** centralizada na página, com a largura máxima da preferência "Largura do texto" (estreita 30em, média 38em, larga 48em) e um respiro de 6% da largura da página de cada lado, no mínimo 16px. A largura vale nos dois estilos; com "Usar estilo do livro", é a média, e as margens do próprio livro ficam dentro dela.
- **Paginação** (padrão): o capítulo é dividido em páginas da altura da página por colunas CSS (uma coluna da largura da coluna de texto). Uma página por vez, sem páginas duplas. Imagens ficam com `max-width: 100%` e `max-height` da altura da página **em px** (por variável: em `%` a imagem é partida entre as colunas), e nunca são partidas (`break-inside: avoid`). Virar a página não anima no desktop; no Android, a página acompanha o dedo e completa a virada em 200ms ease-out. Uma tabela larga vira `display: block; max-width: 100%; overflow-x: auto; break-inside: avoid`: rola na horizontal dentro da coluna em vez de ser partida. A virada é `transform: translateX(-n·(L+E))` no capítulo, com coluna de largura L, espaço E entre colunas e `column-fill: auto`; as páginas são `(scrollWidth + E) / (L + E)`.
- **Rolagem:** o capítulo rola na vertical dentro da página, com a scrollbar do app (`01-tokens.md`). No fim do capítulo, um botão secundário (`06-components.md`) "Próximo capítulo", com o rótulo dele embaixo em 12px `--tx-8`; no início, a partir do segundo capítulo, "Capítulo anterior". Não há rolagem contínua entre capítulos.
- **Virada entre capítulos:** passar da última página de um capítulo abre a primeira do seguinte; voltar da primeira abre a última do anterior.

### Fixed-layout

- **Uma página por vez**, também quando o livro pede páginas duplas. A página é montada no tamanho que o livro declara (o viewport) e reduzida ou ampliada por `transform: scale` para caber inteira no palco, na largura e na altura, centralizada, sem moldura, sobre o fundo `--surf-1`, como uma imagem (`16-imagem.md`). O encaixe é recalculado quando o palco muda de tamanho. No fullscreen, ocupa a tela. Com o zoom acima de 100%, a página ampliada passa do palco e rola dentro dele.
- **Zoom e arrastar:** como na imagem (`16-imagem.md`): zoom a partir do encaixe, `Ctrl` + roda e pinça, arrastar quando passa do palco, duplo clique alterna entre o encaixe e 200%.
- **O livro manda em tudo:** fonte, layout e cores são os do livro, nos dois temas; as opções de leitura não se aplicam (decisão 7).
- **Livro misto:** cada capítulo usa o seu layout; o palco troca de modo ao passar de um para outro.

## Cores

O estilo do livro manda na fonte e no layout; o tema do Folio manda nas cores (decisão 7.4). Só no reflowable:

- **Tema claro:** fundo `--paper`; as cores do livro valem (um título colorido, uma caixa de destaque), e o texto sem cor própria é `--paper-tx`.
- **Tema escuro:** as cores do livro são sobrescritas, inclusive com "Usar estilo do livro": fundo `--surf-2`, todo texto `--tx-2`, links `--accent`, bordas `--line-6`, e os fundos dos elementos do livro ficam transparentes. É uma folha injetada depois da do livro, com `!important`. Imagens e SVGs não mudam.

## Opções de leitura

Botão "Opções de leitura" na toolbar (estilo do botão de fullscreen, ícone Lucide `type` 13px), que abre um dropdown (`06-components.md`, folha inferior no Android, `12-android.md`) de 280px com as preferências globais (`specs/14-epub.md`, "Preferências de leitura"). Cada mudança vale na hora, em todos os livros, e o livro fica na mesma posição (capítulo e fração).

1. **Modo:** grupo segmentado no estilo do grupo de tema (`03-sidebar.md`): "Paginação" (Lucide `book-open`) e "Rolagem" (Lucide `scroll-text`).
2. **Estilo:** dois itens de rádio, "Usar estilo do livro" e "Personalizar leitura".
3. Só com "Personalizar leitura" (com "Usar estilo do livro", ficam escondidas):
   - **Tamanho:** "Menos" e "Mais" (Lucide `minus` e `plus`) em volta do valor em Mono 11px ("100%"), de 80% a 200%, passos de 10%.
   - **Fonte:** grupo segmentado "Do livro", "Serifada" (`--font-serif`) e "Sem serifa" (`--font-sans`), cada rótulo escrito na própria fonte.
   - **Espaçamento:** grupo segmentado "Compacto", "Normal" e "Amplo" (altura de linha 1,35, 1,6 e 1,9).
   - **Largura do texto:** grupo segmentado "Estreita", "Média" e "Larga".
4. Com o capítulo atual em fixed-layout, o dropdown mostra só "Esta página tem layout fixo: as opções de leitura não se aplicam", 12px `--tx-8`.

**Como "Personalizar leitura" se aplica:** uma folha injetada depois da do livro, com `!important`, põe a família e a altura de linha escolhidas em todo o texto do capítulo, e o tamanho escolhido como tamanho base (16px × o tamanho) na raiz do capítulo. Os títulos e os tamanhos do livro em `em` e `rem` acompanham a proporção; um livro que fixa tamanhos em `px` não muda de tamanho. As margens e o espaçamento entre parágrafos do livro são trocados pelos do Folio: parágrafos sem recuo extra, 0,8em entre eles, sem as margens laterais do livro. O código (`pre`, `code`, `kbd` e `samp`) fica de fora da troca de família, da justificação e da hifenização: sai sempre em `--font-mono`, com os espaços e as quebras do livro, e um bloco (`pre`) sem borda própria ganha uma de 1px na cor do texto a 20%, para aparecer também na página Escura.

## Toolbar

A toolbar do palco (5.4), da esquerda para a direita:

- **Texto** em Mono 10px `--tx-5`:
  - Reflowable em paginação: "Capítulo N de T · página P de Q · 100%". As páginas são as do capítulo, no tamanho atual do palco.
  - Reflowable em rolagem: "Capítulo N de T · 100%".
  - Livro inteiro em fixed-layout: "página N de T · 100%", onde as páginas são os capítulos do spine. Num livro misto, "Capítulo N de T" também nas páginas fixas.
- **Sumário:** botão no estilo do de fullscreen, ícone Lucide `list` 13px, title "Sumário".
- **Opções de leitura** (acima).
- **Zoom:** os mesmos botões e limites (50% a 300%), iguais para todos os documentos durante a sessão (`specs/07-reader.md`). No reflowable, o zoom multiplica o tamanho do texto, por cima do tamanho escolhido nas opções (e a paginação é refeita); no fixed-layout, amplia a página a partir do encaixe.
- **Fullscreen**, como nos outros formatos.

## Sumário

O botão Sumário abre um dropdown (`06-components.md`; folha inferior no Android) de 320px de largura e até 60% da altura da janela, com rolagem:

- Cada entrada é uma linha de menu: rótulo em 13px `--tx-2`, uma linha só com ellipsis (o rótulo inteiro no `title`), recuo de 14px por nível. Sem rótulo, "Capítulo N".
- A entrada do capítulo atual (a última entrada cujo capítulo é o atual ou anterior a ele) tem a barra de 2px `--nav-accent` à esquerda, como o arquivo selecionado na sidebar, e o dropdown abre rolado até ela.
- Clicar numa entrada vai ao capítulo e à âncora (na paginação, à página que contém a âncora) e fecha o dropdown. Uma entrada sem destino (só agrupa as filhas) é texto `--tx-8`, sem hover.
- Teclado: setas ↑ ↓ movem o foco, `Enter` abre, `Esc` fecha.

## Links

- **Entre capítulos** (`folio-epub:`) e `#âncora`: vão ao capítulo e ao ponto, sem passar pelo core.
- **Externos:** o diálogo "Abrir link externo?" (`specs/07-reader.md`, "Links").
- Nenhum link navega o webview; o resto não faz nada.

## Atalhos

Os do Reader (`specs/07-reader.md`, "Atalhos de teclado"), com:

| Tecla | Reflowable em paginação e fixed-layout | Reflowable em rolagem |
|---|---|---|
| `→`, `Page Down`, espaço | Próxima página (passa para o próximo capítulo) | Rola uma tela; no fim do capítulo, abre o próximo |
| `←`, `Page Up`, `Shift` espaço | Página anterior | Rola uma tela para cima; no início, abre o fim do anterior |
| `Home` / `End` | Primeira / última página do capítulo | Início / fim do capítulo |

Um trecho recolhido do livro (`<details>`, como o "Texto da imagem" dos EPUB convertidos de PDF) abre e fecha com um clique no título dele, em qualquer ponto da página, e com espaço ou `Enter` quando o título tem o foco: nada disso vira a página. O total de páginas acompanha, e a leitura continua na mesma página, ou no mesmo ponto da rolagem.

Na paginação, um clique no terço esquerdo ou direito da página vira para trás ou para a frente (sem interferir na seleção de texto: só um clique sem arrasto); no Android, deslizar um dedo para o lado (pelo menos 50px, mais na horizontal que na vertical) vira, e um toque no terço da borda também. No touchpad, deslizar dois dedos para o lado vira a página: para a esquerda avança, para a direita volta. Vira uma página por gesto, quando o movimento passa de 60px e é mais horizontal que vertical; uma pausa de 250ms entre os eventos encerra o gesto. Só na paginação: no livro de layout fixo, a roda e os dois dedos rolam a página ampliada

## Ícone

Nos Favoritos, o ícone do EPUB é Lucide `book-open` em vez de `file` (`03-sidebar.md`). Na árvore, nos Recentes e na busca nada muda.

## Estados

- **Carregando:** o do palco (`specs/07-reader.md`, "Estados do palco") até chegar o primeiro capítulo. Trocar de capítulo não mostra "Abrindo…" nos primeiros 300 ms; depois, mostra no lugar da página.
- **DRM:** o estado do palco de `specs/07-reader.md`: "Este livro está protegido por DRM e não pode ser aberto pelo Folio", com "Mostrar na pasta". A toolbar não mostra capítulo, sumário nem opções.
- **Capítulo que não abre:** "Não foi possível exibir este capítulo" no lugar da página, 13px `--tx-8`, centralizado, com "Tentar de novo"; o sumário e a virada para os outros capítulos continuam.
- **Falha ao exibir, Inválido, Não encontrado, `TooLarge`:** os do palco.
- **Pré-visualização da Entrada:** "O Folio ainda não exibe este formato", com "Mostrar na pasta".

## Textos (i18n)

`epub.chapterOf`, `epub.pageOf`, `epub.toc`, `epub.untitledChapter`, `epub.nextChapter`, `epub.previousChapter`, `epub.chapterFailed`, `epub.drm`, `epub.reading.*` (título do dropdown, modos, estilos, tamanho, fontes, espaçamentos, larguras, aviso do fixed-layout), e os rótulos de Propriedades de `extra` (`publisher` "Editora", `language` "Idioma", `description` "Descrição", `chapters` "Capítulos", `layout` "Layout" e os valores "Reflowable", "Layout fixo", "Misto"). Tudo em pt-BR e en (`11-i18n.md`).

## Critérios de aceite

- [ ] Um EPUB reflowable abre em paginação, com a moldura da página, nos temas escuro e claro; no escuro, as cores do livro são trocadas pelas do tema, também com "Usar estilo do livro".
- [x] Paginação e rolagem trocam pelas opções de leitura, e a escolha vale para todos os livros e persiste entre aberturas, sem perder a posição.
- [x] "Personalizar leitura" muda tamanho, fonte, espaçamento e largura na hora; "Usar estilo do livro" volta às fontes e margens do livro.
- [ ] Um livro fixed-layout mostra uma página por vez, inteira no palco, com as cores do livro, e as opções de leitura avisam que não se aplicam; um livro misto troca de modo entre capítulos.
- [x] O sumário mostra a hierarquia, marca o capítulo atual e leva à âncora.
- [x] As teclas, o clique nas bordas da página e o deslizar no Android viram as páginas e passam de capítulo.
- [x] O CSS do livro não muda nada fora do palco; nenhum script do livro executa.
- [x] Livro com DRM e capítulo quebrado mostram o estado certo.
- [ ] Validado no WebKitGTK (`npm run tauri dev`) com o corpus do S11 e no WebView do Android.
- [ ] Com "Personalizar leitura", o código do livro continua em fonte de largura fixa, com o recuo, sem justificar nem hifenizar, nas três cores de página.
