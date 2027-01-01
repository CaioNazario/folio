# 14 · EPUB

Livros digitais **EPUB 2 e EPUB 3**, nos dois tipos de layout: **reflowable** (o texto se ajusta à tela) e **fixed-layout** (cada página tem um tamanho fixo, como num livro ilustrado ou num quadrinho). Esta spec cobre o reconhecimento, o DRM, as fontes ofuscadas, a leitura do pacote, a sanitização dos capítulos, o sumário, a posição, as preferências de leitura, os metadados, os limites e os commands. A aparência está em `Design/specs/17-epub.md`.

A conversão a partir de EPUB fica para depois: o menu Converter não aparece para este formato. Como destino, o EPUB sai de um PDF (spec 08, "PDF → EPUB").

## Spikes

### S11 · EPUB no WebKitGTK

**Bloqueia:** a exibição de EPUB (`Design/specs/17-epub.md`). O core (leitura do pacote, sanitização, sumário, metadados) não depende dele.

**Pergunta:** o capítulo sanitizado, renderizado numa shadow root do palco com o CSS do livro, funciona no WebKitGTK e no WebView do Android com a CSP atual (spec 07, "Segurança do webview")? Em especial:

1. O CSS do livro fica contido na shadow root (não muda a interface) e a interface não muda o livro.
2. As fontes do livro (`@font-face` com `data:`) valem dentro da shadow root. Se não valerem, o plano B é registrá-las pelo `FontFace` do documento, com o nome da família prefixado pelo core (`folio-book-N-…`) para não substituir as fontes do app.
3. A paginação por colunas CSS (uma coluna da largura da página, deslocada a cada virada) conta as páginas certo, inclusive com imagens e tabelas maiores que a página, e vira a página em menos de 50 ms num capítulo de 1 MB.
4. Uma página fixed-layout renderizada no tamanho do viewport e reduzida por `transform: scale` fica nítida e acompanha o redimensionamento do palco.
5. Nenhum CSS do livro desenha fora do palco: `position: fixed`, `z-index` alto e elementos gigantes ficam presos no contêiner do capítulo.

**Como testar:** um corpus de ~10 EPUBs reais de domínio público ou gerados: um do Standard Ebooks (EPUB 3, CSS rico, fontes embutidas), um EPUB 2 do Project Gutenberg, um com fontes ofuscadas pelo algoritmo do IDPF, um com capa em SVG embutido, um livro infantil fixed-layout, um quadrinho fixed-layout com uma imagem por página, um misto (capítulos reflowable e páginas fixed-layout no spine), um exportado pelo Google Docs, um convertido pelo Calibre, e um capítulo de 1 MB. Medir tempo de abertura, virada de página e memória.

**Resultado:** concluído no WebKitGTK 2.54 (`webkit2gtk-4.1`), numa shadow root com a CSP de produção do `tauri.conf.json` aplicada por `<meta>`. Android: pendente (teste manual).

1. **Contenção: vale.** O CSS do livro na shadow root (`p`, `html`, `body`, `#id`, `*`, `:host`) não mudou nenhum elemento fora dela (`display`, fundo e margem do `body`/`html` e da interface ficaram intactos), e as regras da página (`p{...!important}`, `div`, `span`) não mudaram o livro. **Vaza só a herança**: `color`, `font-*`, `line-height`, `text-align`, `letter-spacing`, `direction`, `text-transform`, `white-space`, `cursor`, `list-style`, `visibility` passam do ancestral para dentro da shadow root. O `all: initial` na regra do host **não zera `font-family` nem `direction`** no WebKit (medido: continuam os do ancestral): o host do livro leva, numa regra do CSS do app (não em `:host` dentro da shadow root, que perde para o CSS externo), `all: initial; display: block; font-family: serif; direction: ltr; unicode-bidi: normal`; medido, o livro volta a `serif` 16px preto `ltr`. O CSS do livro **alcança o próprio host por `:host`** (um `:host{position:fixed!important}` do livro valeu): quem segura isso é o contêiner (item 5).
2. **Fontes: `@font-face` com `data:` dentro da shadow root funciona** (largura do texto 434px com a fonte contra 375,6px sem ela, a 24px). Mas a família fica **registrada no documento inteiro** (`document.fonts` a lista, e um elemento fora da shadow root a usou): sem prefixo, uma fonte do livro substitui uma do app. Por isso o core prefixa (`folio-book-N-…`) e o `@font-face` segue dentro do CSS do livro. O plano B (`FontFace` no `document`, `document.fonts.add`, família prefixada) também funciona (434px) e é a reserva. `@font-face` em `adoptedStyleSheets` **não aplicou** a fonte (300px, igual ao fallback): não use para fontes.
3. **Paginação por colunas: vale.** Contêiner `#pg{width:W;height:H;column-width:W;column-gap:G;column-fill:auto}` e virada por `transform: translateX(-n·(W+G))` (W=600, H=700, G=40). Capítulo de 1 MB (1.000.506 caracteres, 40 imagens SVG de 1200x1600, tabelas de 12 colunas): **monta em 130 a 270 ms** (`innerHTML` na shadow root até o `scrollWidth`), conta **428 páginas** (`(scrollWidth+G)/(W+G)`), **virada em 0,4 ms de JS e 8 a 16 ms até o próximo quadro** em 20 viradas (máximo 11 ms com a tabela contida; um pico de 135 ms numa virada isolada no teste sem a regra de tabela). Refazer a paginação ao mudar o tamanho da fonte custa 160 a 210 ms. Duas regras de CSS são necessárias: a imagem precisa de `max-height` em **pixels** (a altura da página, via variável) e `max-width: 100%`; com `max-height: 100%` a imagem ficou partida entre duas colunas (a altura do pai não é definida), com pixels ficou inteira (525x700 de 1200x1600). A tabela mais larga que a página precisa de `table{display:block;max-width:100%;overflow-x:auto;break-inside:avoid}`: sem isso ela se parte entre páginas e é cortada na borda da coluna; com a regra fica inteira, com rolagem horizontal própria.
4. **Fixed-layout: vale.** A página montada em 600x800 e `transform: translate(ox,oy) scale(s)` com `transform-origin: 0 0` e `s = min(Lpalco/600, Apalco/800)` ficou nítida em 400x500 (s=0,625), 900x1050 (s=1,3125) e 300x700 (s=0,5): texto de 11px legível e curvas do SVG sem serrilhado; só raster é ampliado. O `ResizeObserver` no palco recalculou o `s` a cada mudança de tamanho.
5. **CSS hostil: preso por `contain: layout paint`.** Com `position: fixed` a 100vw x 100vh e `z-index: 2147483647`, um elemento de 100000px, `:host{position:fixed!important}`, `html,body{...!important}`, `float` de 99999px e `transform`, **só `overflow: hidden`, ou `overflow: hidden` com `position: relative`, NÃO prende** (o `fixed` cobriu a janela e tomou os cliques do botão da interface). Prendem: `contain: layout paint` sozinho, `contain: strict`, e `overflow: hidden` + `position: relative` + `transform` (ou `translateZ(0)`). Combinação adotada no contêiner do palco: `position: relative; overflow: hidden; contain: layout paint`, com o host da shadow root dentro dele. Conferido por `elementFromPoint` (o botão e o texto da interface seguem recebendo o clique) e por snapshot.
6. **CSP: nada bloqueia o necessário.** Com `style-src 'self' 'unsafe-inline'`, `<style>` dentro da shadow root, atributos `style`, `CSSStyleSheet` + `replaceSync` em `adoptedStyleSheets`, fontes `data:` e imagens `data:` (inclusive SVG) funcionam; um `<script>` inline e uma imagem `http:` foram bloqueados (`script-src-elem`, `img-src`). Se o `index.html` ganhar um `<style>`, o Tauri injeta um nonce no `style-src` e o `'unsafe-inline'` deixa de valer (medido: `<style>` da shadow root e atributos `style` bloqueados; só `adoptedStyleSheets` passou). O `index.html` atual não tem `<style>`.

**Técnica adotada:** shadow root aberta num host dentro do contêiner de contenção (item 5), host com o reset do item 1, CSS do livro e `@font-face` prefixado num `<style>` dentro da shadow root, paginação por colunas e `transform` (item 3), fixed-layout por `scale` (item 4). Corpus e harness: scratchpad do spike (fora do repositório).

## Formato

| Formato | Extensão (sem diferenciar maiúsculas) | Assinatura exigida |
|---|---|---|
| EPUB | `.epub` | ZIP (`PK\x03\x04`) com uma entrada `mimetype` cujo conteúdo, sem espaços nas pontas, é `application/epub+zip` |

No índice, o formato `epub`; MIME `application/epub+zip`. A assinatura não abre o OPF: um EPUB com `mimetype` certo e o pacote quebrado (sem `container.xml`, OPF ilegível) é válido no índice e falha ao abrir (`ReadFailed`, estado Falha ao exibir).

## DRM e fontes ofuscadas

Um livro com DRM tem o conteúdo cifrado e não pode ser lido sem a chave da loja. O `META-INF/encryption.xml` também aparece em livros **sem** DRM, só para listar fontes ofuscadas; os dois casos são separados assim, no escaneamento (junto com a assinatura) e ao abrir:

| Situação | Resultado |
|---|---|
| Existe `META-INF/rights.xml` (Adobe ADEPT) ou `META-INF/license.lcpl` (Readium LCP) | **DRM** |
| O `encryption.xml` lista algum `EncryptedData` cujo `EncryptionMethod/@Algorithm` não é um dos dois algoritmos de ofuscação de fonte abaixo (Apple FairPlay, Adobe ADEPT e outros cifram assim) | **DRM** |
| O `encryption.xml` passa de 1 MiB, ou não é um XML legível | **DRM** (na dúvida, o livro não abre como se estivesse inteiro) |
| O `encryption.xml` lista só fontes ofuscadas | **Sem DRM:** abre normalmente, e o core desofusca as fontes |
| Sem `encryption.xml` | Sem DRM |

**Livro com DRM:**

- É **válido** no índice e fica marcado como protegido (`protected`, spec 04): no EPUB, `protected` quer dizer DRM, porque o EPUB não tem senha de abertura. Aparece na árvore, nos Favoritos, nos Recentes e na busca pelo nome.
- Não abre: `DrmProtected`, e o palco mostra o estado DRM, "Este livro está protegido por DRM e não pode ser aberto pelo Folio", com "Mostrar na pasta" (`Design/specs/17-epub.md`). Não é o estado Inválido: o arquivo está certo, só não é legível sem a loja.
- Como todo documento protegido, não tem metadados extraídos (spec 04).

**Desofuscação de fontes** (só a fonte listada no `encryption.xml` pelo `CipherReference/@URI`; a ofuscação foi aplicada antes da compressão, então a entrada é descompactada primeiro e desofuscada depois):

| Algoritmo (`@Algorithm`) | Chave | Bytes desofuscados |
|---|---|---|
| IDPF, `http://www.idpf.org/2008/embedding` (EPUB 3.3, seção 4.4) | SHA-1 dos bytes UTF-8 do identificador único do pacote (o `dc:identifier` apontado por `package/@unique-identifier`), sem os caracteres U+0020, U+0009, U+000D e U+000A: 20 bytes | Os primeiros 1040 bytes, em XOR com a chave repetida em ciclo |
| Adobe, `http://ns.adobe.com/pdf/enc#RC` | Os 16 bytes do UUID do `dc:identifier` que começa com `urn:uuid:` (ou tem `opf:scheme="UUID"`), lidos dos 32 algarismos hexadecimais sem os hífens | Os primeiros 1024 bytes, em XOR com a chave repetida em ciclo |

A Adobe não publicou a especificação do algoritmo dela: a regra acima é a do calibre (`epub_input.py`), conferida com fontes reais no S11. Uma fonte cuja chave não se consegue derivar (sem identificador, UUID ilegível) é descartada, e o texto cai na fonte seguinte da pilha do CSS. O SHA-1 vem do crate `sha1`, que já está na árvore de dependências (pelo `office-crypto`).

## Pacote

O EPUB é lido com `zip` e `quick-xml`, como o DOCX; nenhum crate de EPUB entra (`epub` e `rbook` não tratam o `encryption.xml` e não acrescentam nada que o core já não faça).

1. **Container:** `META-INF/container.xml`; o primeiro `rootfile` com `media-type="application/oebps-package+xml"` dá o caminho do OPF. Sem ele, `ReadFailed`.
2. **OPF:** o `manifest` (id, `href`, `media-type`, `properties`), o `spine` (os `itemref`, com `linear` e `properties`) e os `metadata`.
3. **Caminhos:** cada `href` é relativo ao arquivo que o cita, com os escapes `%` decodificados, e precisa continuar dentro do ZIP; um caminho que sobe acima da raiz (`../../x`), absoluto ou com esquema (`http:`) não é recurso do livro. Recurso ausente não é erro: vira o espaço reservado (imagem) ou é ignorado (CSS, fonte).
4. **Capítulos:** os itens do spine, na ordem, incluindo os `linear="no"` (notas, gabaritos), que ficam na sequência como os outros. Um item cujo `media-type` não é XHTML (`application/xhtml+xml`) nem SVG (`image/svg+xml`) segue a cadeia `fallback` do manifest até um que seja; sem nenhum, é pulado. Um spine sem nenhum capítulo é `ReadFailed`.

### Tipo de layout

Detectado pelo OPF, por capítulo:

- O padrão do livro é a propriedade `rendition:layout` dos `metadata` do OPF (`<meta property="rendition:layout">pre-paginated</meta>`): `pre-paginated` é **fixed-layout**; `reflowable` ou ausente, **reflowable**.
- Um `itemref` com `properties` `rendition:layout-pre-paginated` ou `rendition:layout-reflowable` troca o layout só daquele capítulo. Um livro pode misturar os dois.
- EPUB 2 não tem a propriedade: é reflowable. O arquivo da Apple `com.apple.ibooks.display-options.xml` não é lido.
- **Tamanho da página fixed-layout:** o `<meta name="viewport" content="width=…, height=…">` do XHTML; num capítulo SVG, o `viewBox` (ou `width` e `height`) do `<svg>` raiz. Um capítulo fixed-layout sem tamanho legível é exibido como reflowable.
- `rendition:spread` e páginas duplas são ignorados: o Folio mostra **uma página por vez**, também no fixed-layout.

### Sumário

- **EPUB 3:** o documento de navegação (item do manifest com `properties="nav"`), no `<nav epub:type="toc">`: cada `li` com um `a` vira uma entrada; os `ol` dentro dele, as entradas filhas.
- **EPUB 2 (ou EPUB 3 sem nav):** o NCX (o `toc` do spine, ou o item do manifest com `media-type="application/x-dtbncx+xml"`): cada `navPoint`, com o `navLabel` como rótulo e o `content/@src` como destino; os `navPoint` dentro dele, as filhas.
- **Sem sumário:** o sumário lista os capítulos na ordem, com o `<title>` de cada XHTML como rótulo; sem título, o frontend mostra "Capítulo N". É o único caso em que a abertura lê todos os capítulos (só o `<title>` de cada um); com nav ou NCX, nenhum capítulo reflowable é lido ao abrir. Os capítulos fixed-layout são lidos ao abrir para o tamanho da página.
- Cada entrada tem o rótulo (texto, sem marcação, espaços juntados), o capítulo de destino e, se houver, a âncora (o fragmento depois de `#`). Uma entrada cujo destino não é um capítulo do spine perde o destino, mas fica no sumário se tiver filhas; sem filhas, sai.

## Capítulos: do XHTML ao palco

O core entrega cada capítulo pronto para o palco: um HTML sanitizado e o CSS do livro já resolvido. O frontend nunca lê o ZIP.

1. **XHTML como XML:** o capítulo é lido com o `quick-xml`, com o limite de 256 níveis de aninhamento do DOCX (spec 07), e reescrito como HTML (os elementos vazios `<a/>`, `<div/>` viram `<a></a>`, `<div></div>`). O `ammonia` usa um parser de HTML: sem essa passagem, um `<div/>` do XHTML engoliria o resto do capítulo. Um capítulo que não é XML bem formado, ou que passa do limite de aninhamento, falha sozinho (ver "Falhas"). As entidades nomeadas do XHTML 1.x (`&nbsp;`, `&mdash;`, `&eacute;`...), que os EPUB 2 usam sem a DTD que as declara, são resolvidas; uma entidade desconhecida fica como texto literal, sem derrubar o capítulo. O DOCX continua estrito.
2. **Do `<head>`** saem só o CSS (os `<link rel="stylesheet">` e os `<style>`, na ordem) e, no fixed-layout, o viewport. O resto do `<head>` (título, `<script>`, `<meta>`, `<base>`) é descartado.
3. **Sanitização do `<body>`** pelo `ammonia`, com a mesma régua do MD e do DOCX (spec 07): sem `<script>`, sem atributos `on*`, sem `iframe`, `object`, `embed`, `form`, `input`, `button`, `audio`, `video`, `base`, `meta` e `link`. Passam os elementos de texto e estrutura do HTML (inclusive `section`, `aside`, `figure`, `figcaption`, `ruby`), tabelas, listas e `img`, e os atributos `id`, `class`, `style`, `lang`, `dir`, `title`, `alt`, `colspan` e `rowspan`. A imagem embutida leva os seis primeiros da tag dela; `width`, `height` e `align` não passam, porque com a largura limitada pela tela deformariam a imagem. Um `<svg>` que sobrar no corpo é tratado pela regra de imagens antes do `ammonia`. MathML fica de fora: sobra o texto. **O JavaScript do livro nunca é executado**: nem o `<script>`, nem os capítulos `scripted` do EPUB 3, que aparecem sem os scripts; a CSP (`script-src 'self'`) é a segunda barreira.
4. **Imagens:** como no MD (spec 07, "Imagens no Markdown"), embutidas como `data:` depois do `ammonia`, pelo mesmo mecanismo de marcador. Vale para `img/@src` e para o `href` (ou `xlink:href`) do `<image>` do SVG. PNG, JPEG, GIF, WebP e SVG, confirmados por assinatura; limite de 10 MB por imagem e 50 MB por capítulo; o que passar ou faltar vira o espaço reservado (`missing`, `too-large`, `unsupported`), com o texto alternativo. **SVG embutido no XHTML** (a capa em `<svg><image …/></svg>`, comum) vira uma imagem: o `<svg>` é serializado como documento SVG, com as imagens de dentro dele já embutidas como `data:`, e entra como `<img src="data:image/svg+xml…">`, onde SVG não executa script nem carrega nada de fora.
5. **Links:**
   - Para um capítulo do livro (`../Text/cap2.xhtml#sec3`): reescrito como `folio-epub:<capítulo>#<âncora>`, um esquema que só o `ammonia` do EPUB aceita. O frontend intercepta o clique e vai ao capítulo e à âncora.
   - `#âncora` no mesmo capítulo: fica como está.
   - `http:`, `https:`, `mailto:`: o fluxo de link externo da spec 07 (sempre pergunta, pelo `open_external_link`).
   - Qualquer outro (recurso que não é capítulo, esquema desconhecido): o `href` sai e o texto fica.
6. **CSS do livro:** as folhas ligadas ao capítulo e os `<style>` dele, concatenados na ordem, mais os atributos `style` (que ficam no HTML). O core resolve e limpa:
   - `@import` de uma folha do próprio livro é trocado pelo conteúdo dela (até 4 níveis); qualquer outro `@import` sai.
   - `url(…)` de uma imagem do livro vira `data:` (limites de imagem acima, somados aos do capítulo); de uma fonte do livro (TTF, OTF, WOFF ou WOFF2, por assinatura, desofuscada se for o caso, até 10 MB cada), também; qualquer outro `url(…)` vira `none`.
   - **Fontes do livro com prefixo:** no WebKit, um `@font-face` da shadow root registra a família no documento inteiro (S11). Por isso o core renomeia toda família que o livro declara em `@font-face` para `folio-book-<P>-<nome>`, entre aspas, e reescreve a mesma família em todo `font-family` e no atalho `font` das regras do livro, inclusive em listas com fallback (`font-family: Plex, serif`). `<P>` são os 8 últimos hex do id do documento (a parte aleatória do UUID v7), o mesmo em todos os capítulos do livro. Família genérica (`serif`, `sans-serif`, `monospace`, `cursive`, `fantasy`, `system-ui`, `ui-*`, `math`, `emoji`, `fangsong`) e família que o livro não declara ficam como estão. Nomes com aspas, sem aspas e com escapes valem como o mesmo nome (`"Plex Mono"`, `Plex Mono`, `Plex\ Mono`). O que o `style` de um elemento (atributo) diz sobre fontes não é reescrito.
   - **O livro não estiliza o host:** a regra cujo seletor contém `:host` ou `:host-context` é removida inteira (também dentro de `@media`).
   - A reescrita usa um tokenizador de CSS (strings, escapes e comentários respeitados), não busca de texto: um `url(` dentro de uma string ou de um comentário não engana a limpeza.
   - O CSS não é filtrado por propriedade: o estilo do livro manda na fonte e no layout (decisão 7.2). O que o protege fica fora do CSS: a shadow root, o contêiner que corta o que passa do palco (S11) e a CSP sem nenhuma origem de rede.
7. **Cores:** o core não mexe nas cores; quem as sobrescreve, no reflowable, é o frontend (`Design/specs/17-epub.md`, decisão 7.4).

### Falhas

- O pacote não abre (sem `container.xml`, OPF ilegível ou sem capítulos): `ReadFailed`, estado Falha ao exibir.
- Um capítulo não abre (XML quebrado, aninhamento além do limite, entrada ausente no ZIP): `epub_chapter` falha com `ReadFailed` só para ele, e o palco mostra "Não foi possível exibir este capítulo" no lugar dele; os outros capítulos e o sumário continuam navegáveis.

## Limites

Como no DOCX (spec 07, "Arquivos grandes"):

- **Tamanho do arquivo:** até 128 MiB (`MAX_DOCUMENT_BYTES`): acima disso, `TooLarge`, conferido antes de ler.
- **Descompactado (ZIP-bomba):** a soma das entradas do ZIP depois de descompactadas não passa de 128 MiB, conferida ao abrir, antes de ler qualquer capítulo, e também pela capa e pela leitura de metadados em segundo plano. Acima disso, `ReadFailed`.
- **XML:** 256 níveis de aninhamento no `container.xml`, no OPF, no NCX, no documento de navegação e em cada capítulo.
- **Nós do pacote:** `container.xml`, OPF, NCX, documento de navegação e `encryption.xml` têm no máximo 1.000.000 de nós cada um (elementos, atributos e trechos de texto): a memória da árvore cresce com eles, não com o tamanho do XML. Acima disso a parte conta como ilegível: no `container.xml` e no OPF, `ReadFailed`, e a biblioteca mostra o nome do arquivo e nenhuma capa; no NCX e na navegação, o sumário cai para a opção seguinte; no `encryption.xml`, nenhuma fonte é desofuscada. Os capítulos lidos para achar o tamanho da página (fixed-layout) ou o título (sumário sem navegação nem NCX) não são recusados: a leitura para no limite e usa o que já leu, e o que vem depois não conta. Mostrar um capítulo não tem esse limite.
- **Caminhos do spine:** os caminhos dos capítulos, um por `itemref`, somam no máximo 16 MiB; acima disso, `ReadFailed`.
- **Imagens:** 10 MB cada e 50 MB por capítulo (somando as do CSS), como no MD. **Fontes:** 10 MB cada.
- **Sumário:** no máximo 10.000 entradas e 16 níveis; o que passar é descartado.

## Posição

Nova variante de `ReadingPosition` (spec 06, "Continuar de onde parou"): `Chapter { chapter, fraction }`: o capítulo, pela posição no spine a partir de 1, e a fração lida dele, de 0 a 1 (na paginação, a página atual sobre o total de páginas do capítulo; na rolagem, a fração da rolagem; no fixed-layout, sempre 0). A fração não depende do tamanho da tela nem da fonte, então sobrevive a trocar de janela, de modo e de preferências. Ao reabrir, o livro vai para o capítulo e para a página que contém a fração; um capítulo que não existe mais (o livro mudou) cai no último.

## Preferências de leitura

Globais (valem para todos os livros e todos os workspaces), guardadas no banco global, chave `epub.reading` da tabela `preferences` (spec 02), lidas pelo `get_preferences` e gravadas pelo `set_epub_reading`. Valem só para os capítulos reflowable: no fixed-layout, nenhuma se aplica (decisão 7).

| Preferência | Valores | Padrão |
|---|---|---|
| `flow` | `paginated` (uma página por vez, ← →) ou `scrolled` (rolagem vertical) | `paginated` |
| `style` | `book` ("Do livro": fonte, margens e espaçamento do livro) ou `custom` ("Personalizado") | `custom` |
| `font_size` | 80 a 200 (%), em passos de 10 | 100 |
| `font_family` | `book` (a do livro), `serif` ("Leitura": a fonte de leitura, token `--font-serif`) ou `sans` ("Interface": a da interface, token `--font-sans`) | `serif` |
| `line_height` | `compact`, `normal` ou `relaxed` | `normal` |
| `text_width` | `narrow`, `medium` ou `wide` | `medium` |
| `page` | `paper` (Papel), `white` (Branca) ou `dark` (Escura): a cor da página (`Design/specs/17-epub.md`, "Cores") | `paper` |

- `font_size`, `font_family`, `line_height` e `text_width` só valem com `style` = `custom`; com `book`, ficam guardados e voltam quando o usuário volta a personalizar. `page` vale nos dois estilos. A largura do texto vale nos dois estilos: com `book`, é a `medium`.
- A tradução de cada valor para CSS (tamanhos, alturas de linha, larguras) está em `Design/specs/17-epub.md`.
- O padrão mudou de `book` para a fonte de leitura do Folio. Quem já gravou uma preferência mantém a sua.
- Um valor gravado que não dá para ler vale como o padrão, como as outras preferências (spec 02).

## Metadados

Lidos do OPF, sem abrir os capítulos, e guardados em `document_metadata` (spec 04):

| Campo | De onde |
|---|---|
| Título | O primeiro `dc:title` (no EPUB 3, o que tem `title-type` `main`, se houver) |
| Autor | Os `dc:creator`, na ordem, separados por vírgula |
| Assunto | — |
| Palavras-chave | Cada `dc:subject` |
| Criado | `dc:date` (a data de publicação): `AAAA`, `AAAA-MM`, `AAAA-MM-DD` (meia-noite UTC) ou um instante RFC 3339; ilegível, vai para `extra.date` como texto |
| Modificado | `dcterms:modified` (EPUB 3) |
| `pages` | Ausente |
| `extra` | `publisher` (`dc:publisher`), `language` (`dc:language`), `description` (`dc:description`, sem a marcação HTML), `chapters` (o número de capítulos do spine) e `layout` (`reflowable`, `fixed` ou `mixed`) |

Campo vazio é ignorado. Livro com DRM não tem metadados extraídos.

## Busca e Entrada

- A busca do Folio é pelo nome do arquivo (spec 06): o EPUB entra nela como qualquer documento. O conteúdo não é indexado.
- A pré-visualização da Entrada (spec 09) não exibe EPUB: o palco mostra "O Folio ainda não exibe este formato", com "Mostrar na pasta", como nas tabelas. Mover o livro para o workspace o abre normalmente.

## Commands

| Command | Recebe | Devolve |
|---|---|---|
| `open_epub` | `id` | `EpubBook`: o título, os capítulos (cada um com o layout e, no fixed-layout, o tamanho da página), o sumário (entradas com rótulo, capítulo, âncora e filhas) e a posição salva. Guarda o pacote lido na memória do core enquanto o livro está aberto |
| `epub_chapter` | `id`, `chapter` (a partir de 1) | `EpubChapter`: `html` (o corpo sanitizado) e `css` (o CSS do livro, resolvido) |
| `close_epub` | `id` | nada; solta o pacote |
| `set_epub_reading` | `EpubReading` (as preferências acima) | nada |

- Um `epub_chapter` de um livro que não está aberto o abre antes, como o `table_rows`.
- **Livro mudou com o documento aberto:** se o tamanho ou o `modified_at` mudam, o próximo `epub_chapter` devolve `DocumentChanged`, e o palco reabre o livro na posição salva.
- Os tipos derivam `ts_rs::TS`. Os erros são os da spec 04 e 07 (`DocumentNotFound`, `InvalidDocument`, `ReadFailed`, `TooLarge`), mais `DocumentChanged` e `DrmProtected`.

## Critérios de aceite

- [x] `.epub` aparece na árvore, na busca, em Favoritos e em Recentes; um `.epub` com outro `mimetype`, ou que não é ZIP, aparece como inválido.
- [x] Um EPUB com `rights.xml`, `license.lcpl` ou conteúdo cifrado no `encryption.xml` aparece como protegido por DRM, continua na árvore e na busca, e mostra que não abre; um EPUB com só fontes ofuscadas abre, com as fontes desofuscadas (IDPF e Adobe).
- [x] EPUB 2 (NCX) e EPUB 3 (nav) abrem com os capítulos na ordem do spine e o sumário aninhado.
- [x] O layout é detectado pelo OPF, inclusive a troca por capítulo; EPUB 2 é reflowable.
- [x] Um capítulo com `<script>`, `onclick`, `<iframe>`, `<form>` ou `javascript:` não executa nada; `<div/>` do XHTML não engole o resto do capítulo.
- [x] Imagens do livro, inclusive a capa em SVG embutido, aparecem; uma imagem ausente vira o espaço reservado.
- [x] Links entre capítulos levam ao capítulo e à âncora; um link `https:` pergunta antes de abrir.
- [x] As famílias que o livro declara em `@font-face` chegam como `folio-book-<P>-<nome>` (com a mesma referência em `font-family` e `font`), iguais em todos os capítulos; famílias genéricas e não declaradas não mudam; regras com `:host` ou `:host-context` não chegam.
- [x] O CSS do livro chega com as imagens e fontes do livro como `data:`, sem `@import` nem `url()` para fora, e um `url(` dentro de string ou comentário não engana a limpeza.
- [x] Um EPUB que descompacta além de 128 MiB é recusado antes de ler os capítulos; um capítulo com XML quebrado falha sozinho, e os outros abrem.
- [x] A posição (capítulo e fração) é salva e restaurada ao reabrir, também depois de trocar o modo ou a fonte.
- [x] As preferências de leitura são globais, persistem entre aberturas e um valor ilegível vale como o padrão.
- [x] Os metadados do OPF chegam ao cache conforme a tabela acima.
- [x] Os testes do core cobrem assinatura, DRM, desofuscação (IDPF e Adobe), container, OPF, layout, sumário (nav, NCX e sem sumário), sanitização, imagens, links, CSS, limites e metadados, com EPUBs gerados no próprio teste (sem livro versionado).
- [ ] Sem preferência gravada, o livro abre em "Personalizado", com a fonte de leitura do Folio e a página Papel.
- [ ] Uma preferência gravada antes de `page` existir continua com os valores dela, e a página é Papel.
- [ ] `page` é gravada e vale com `style` = `book` e com `custom`.
