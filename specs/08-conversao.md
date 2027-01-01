# 08 · Conversão

A conversão gera um **novo arquivo** (ou uma pasta nova, ver "Saída em pasta") no filesystem e nunca altera o original. Na 0.1.0: PDF, TXT, MD e DOCX, em qualquer direção (12 conversões). Depois, os pares dos formatos novos (ver "Pares dos formatos novos"), sem N:N.

## Princípio: preservar os dados

A conversão preserva tudo o que o formato de destino consegue representar, com o mínimo de alteração e de perda de qualidade. O ideal é zero perda. Há dois tipos de perda:

1. **Do destino:** o formato de destino não tem onde guardar a informação (o CSV não tem fórmula, a imagem não tem texto selecionável). É inevitável quando o usuário escolhe um destino mais pobre; a conversão só a reduz ao mínimo.
2. **Do conversor:** o destino guardaria a informação, mas a conversão a descarta. **Não é aceita** num par novo: um par que só sairia com perda desse tipo não entra até ser feito sem ela.

Cada par lista o que se perde e por quê. As 12 conversões da 0.1.0 são anteriores ao princípio e ficam como estão: as que saem do PDF, por exemplo, só têm a estrutura que o leitor deduz (spec 07).

## Spikes

Resolver antes de implementar a parte que cada spike bloqueia. O resultado vai para a seção da spec que ele decide e para o "Resultado" do spike.

### S3 · Typst embarcado

**Bloqueia:** o escritor de PDF (abaixo).

**Pergunta:** quanto o Typst custa no app, e ele gera um PDF bom a partir do modelo de documento?

**Como testar:** escritor mínimo modelo → Typst → PDF com `typst-as-lib` e `typst-pdf`, com as fontes do `typst-assets`. Medir:

1. Tamanho do binário do app antes e depois
2. Tempo de compilação limpa e incremental do workspace
3. Tempo para converter um MD de ~50 páginas
4. Escape: texto com `#`, `$`, `*`, `_`, `@` e `<` sai literal
5. Compila para Android (`aarch64-linux-android`)

**Resultado (Linux, 2026-11-22):** o Typst fica. Medido com o protótipo do escritor e um MD de 22.465 palavras (45 páginas no PDF):

| Medida | Sem Typst | Com Typst |
|---|---|---|
| Binário de release | 28,1 MB | 90,3 MB |
| Binário de release sem símbolos (`strip`) | 21,2 MB | 69,9 MB |
| Binário compactado com xz (perto do download) | 8,2 MB | 22,8 MB |
| Build limpo do workspace (dev) | 4 min 23 s | 11 min 48 s |
| Build incremental (dev, `-j 2`) | 23,7 s | 46 s |

1. **Tamanho:** +62 MB no binário, aceito. São ~22 MB de código e ~18 MB de dados (9,6 MB de fontes, mais destaque de sintaxe, hifenização e tabelas Unicode). Os crates do Typst não têm features para desligar partes, e LTO não reduz o binário. Decisões: todas as fontes do `typst-assets` ficam (não só as duas usadas), e os perfis de build não mudam (as informações de depuração ficam, no dev e no release).
2. **Compilação:** os binários de teste passam de ~570 MB e cada link usa ~1,7 GB de memória. Builds locais limitam os jobs (`-j 2` ou `-j 3`) para não esgotar a memória.
3. **Tempo:** 0,5 a 0,7 s para as 45 páginas (a leitura do MD leva 3 a 6 ms).
4. **Escape:** `#`, `$`, `*`, `_`, `@`, `<` e `[` saem literais (conferido com `pdftotext`). O texto do documento nunca entra no código Typst: o modelo vai para o template como dados, em `sys.inputs` (ver "Escritores").
5. **Android:** compila para `aarch64-linux-android` (29/11/2026). Num Redmi 12 (Android 15), com o build de debug, um MD curto virou PDF em segundos e o PDF abriu no leitor. Falta medir tempo e memória no build de release, com o corpus do Linux.

### S13 · Renderizador de páginas de PDF

Bloqueia o par 6 (PDF → imagens). Precisa responder:

1. Qual renderizador em Rust puro, de preferência da família `hayro` que o leitor já usa, rasteriza páginas com fidelidade (texto, vetores, imagens, transparência) num corpus de PDFs reais.
2. Tempo e memória por página a 300 dpi, no Linux e no Android.
3. Licença compatível no `cargo deny check`.

**Resultado (Linux, 2026-12-21):** o `hayro` 0.10.0 fica. Ele é Rust puro (`#![forbid(unsafe_code)]`), rasteriza com `vello_cpu` e usa o mesmo `hayro-interpret` 0.10 do leitor, sem duplicá-lo. Medido com um binário de linha de comando fora do repositório (`hayro` 0.10.0, release, fundo branco, 300 dpi, uma página por vez, `RenderCache` compartilhado) numa máquina com Core i3-1215U (8 threads, 16 GB). O corpus foi gerado de novo, porque o do S1 não é versionado: LibreOffice (texto em duas colunas, tabelas, DOCX do Word, slides com degradê e transparência, texto em chinês, japonês, coreano, árabe e grego), PDFs escritos à mão (degradê axial e radial, transparência, modos Multiply e Screen, máscara suave, fonte Type3, Helvetica e Times sem fonte embutida, tracejado), ImageMagick (JPEG, JPEG com CMYK, JPEG2000, digitalizado em JPEG cinza e em CCITT G4 bilevel, 20 páginas de JPEG de 5400x7500 num PDF de 192 MB), `qpdf` (AES-256 e RC4-128 com senha) e o `relatorio.pdf` das fixtures.

| PDF | Páginas | Página (pt) | Mediana | Pior | Pico de memória |
|---|---|---|---|---|---|
| `relatorio.pdf` | 2 | 612x792 | 21 ms | 21 ms | 41 MB |
| texto em duas colunas (LibreOffice) | 3 | A4 | 32 ms | 37 ms | 48 MB |
| tabelas (LibreOffice) | 2 | A4 | 45 ms | 45 ms | 46 MB |
| DOCX do Word (LibreOffice) | 2 | A4 | 34 ms | 34 ms | 47 MB |
| slides com degradê e transparência | 5 | 794x446 | 15 ms | 25 ms | 35 MB |
| CJK, árabe e grego | 1 | A4 | 21 ms | 21 ms | 43 MB |
| transparência, degradês, Type3 (à mão) | 1 | A4 | 84 ms | 84 ms | 52 MB |
| imagem JPEG, 2000x1400 | 1 | 720x504 | 38 ms | 38 ms | 43 MB |
| imagem JPEG CMYK | 1 | 720x504 | 99 ms | 99 ms | 44 MB |
| imagem JPEG2000 | 1 | 720x504 | 400 ms | 400 ms | 74 MB |
| digitalizado, JPEG cinza 2480x3508 | 1 | A4 | 82 ms | 82 ms | 91 MB |
| digitalizado, CCITT G4 | 1 | A4 | 52 ms | 52 ms | 75 MB |
| protegido AES-256 / RC4-128 | 2 / 3 | A4 | 36 ms / 30 ms | 36 ms / 34 ms | 47 MB / 48 MB |
| PDF de 192 MB (JPEG 5400x7500, 40 MP por página) | 20 | 1296x1800 | 369 ms | 460 ms | 512 MB |
| página de 3000x3000 pt (156 MP, pixmap 12500x12500) | 1 | 3000x3000 | 298 ms | 298 ms | 619 MB |

O tempo é só o de `render()`; a codificação em PNG ou JPEG não entra. O pico é o `VmHWM` do processo inteiro (inclui o arquivo lido para a memória).

1. **Renderizador:** `hayro` 0.10.0. Um `RenderCache` por documento, `InterpreterSettings::default()` (as fontes padrão embutidas do `hayro-interpret` bastam) e `PixmapSettings { x_scale, y_scale, bg_color: WHITE }`, que entrega o fundo branco opaco. A página sai em RGBA com alfa 255 em todo pixel, então vira RGB sem desfazer pré-multiplicação.
2. **Fidelidade**, contra o `pdftoppm -r 300` (poppler 26.11), em páginas reduzidas a um quarto (porcentagem de pixels com diferença acima de 32 em 255, e erro absoluto médio de 0 a 255):
   - Sem diferença visível: JPEG e JPEG2000 (0,0%; erro 0,6), digitalizados (0,0%; erro 0,02 a 0,3), CJK, árabe e grego (0,08%), `relatorio.pdf` (0,12%), slides com degradê e transparência (0,10%), transparência, degradês, Multiply, Screen, máscara suave e Type3 do PDF à mão (0,16%; erro 1,1).
   - Páginas de texto denso do LibreOffice (colunas, tabelas, Word): 2,4% a 4,1% dos blocos, erro 2,7 a 4,6. A diferença é proporcional à tinta (0,26 a 0,38 da fração de pixels com tinta, incluindo o `relatorio.pdf`), a tinta total difere menos de 2% (o `hayro` sai um pouco mais pesado) e nenhum glifo sumiu: é posição de subpixel e peso da haste, sem falha de fidelidade.
   - **CMYK:** o JPEG em CMYK sai com cor um pouco diferente do poppler (média RGB 139/17/84 contra 135/19/79, erro 6,3), sem erro de estrutura. Aceitável para a conversão.
   - Fonte padrão sem fonte embutida (Helvetica, Times) usa as fontes embutidas do `hayro-interpret`: o desenho difere do poppler (que usa as do sistema), mas o texto aparece.
3. **Tamanho da imagem:** o `hayro` calcula a largura e a altura com `(largura_pt * escala) as u16`, truncando. A4 a 300 dpi sai com 2480x3507, e o poppler com 2481x3508. Duas consequências para o T9: o tamanho final da imagem é o do `Pixmap`, não o calculado pelo T9; e um lado acima de 65.535 pixels satura em silêncio, então o limite de 100 MP precisa também limitar cada lado a 65.535 (uma página muito estreita e comprida passa nos 100 MP e estoura o `u16`).
4. **Senha:** `Pdf::new_with_password` (o que o `readers/pdf/open.rs` já usa) abre AES-256 e RC4-128. Sem senha ou com a errada devolve `Decryption(PasswordProtected)`; a senha do dono também abre. PDF truncado devolve `Invalid`, sem pânico.
5. **Memória:** o pixmap é RGBA de 4 bytes por pixel (um de 156 MP ocupa 625 MB; o de 100 MP, 400 MB), e o `hayro` não aloca quase nada além dele (pico de 619 MB). O PDF de 192 MB com páginas de 40 MP pede 512 MB: o arquivo inteiro (192 MB, `Pdf::new` pega o `Vec<u8>`; passe o buffer, não uma cópia), o pixmap (162 MB) e a imagem decodificada (121 MB). O pico não cresce ao longo das 20 páginas, então descartar o pixmap a cada página funciona. No limite de 100 MP, o pico esperado é de ~400 MB do pixmap mais o do codificador: o T9 deve codificar por linhas (RGBA para RGB linha a linha), sem copiar a imagem inteira.
6. **Tempo:** de 15 a 100 ms por página de documento a 300 dpi; JPEG2000 400 ms; 370 ms para 40 MP de JPEG. A renderização é de uma thread (`num_threads: 0` no `hayro`). O cancelamento entre páginas vale: uma página leva menos de meio segundo, até a de 156 MP.
7. **Android:** o binário de teste compila para `aarch64-linux-android` (NDK 28.2.13676358, release, 9,1 MB sem `strip`), sem `unsafe` e sem dependência de C. A medida de tempo e memória no aparelho **fica para o mantenedor**, porque não há aparelho conectado aqui. Comando: `adb push target/aarch64-linux-android/release/s13 corpus/big_190mb.pdf /data/local/tmp/ && adb shell /data/local/tmp/s13 /data/local/tmp/big_190mb.pdf - "" 300` (o binário imprime tempo e pico de memória por página; o terceiro argumento é a senha e o quarto, o dpi). Espera-se o mesmo pico do Linux, ~510 MB, o que pede cuidado em aparelhos de 4 GB ou menos: em Android, vale testar o limite de 100 MP (400 MB só de pixmap).
8. **Licença:** `cargo deny check licenses` com o `deny.toml` do repositório passa (`licenses ok`). O `hayro` é `Apache-2.0 OR MIT`. Sobre a árvore de dependências do workspace, entram só `hayro` 0.10.0, `vello_cpu` 0.4.0, `vello_common` 0.4.0 e `ab_glyph_rasterizer` 0.1.10; `hayro-interpret` 0.10, `fearless_simd`, `pic-scale` e `kurbo` já estão. O `hayro` 0.7.1 e o `vello_cpu` antigo, transitivos, ficam como duplicata na árvore (o `multiple-versions` é só aviso).

**Decisão:** `hayro` 0.10.0 (`hayro = "0.10.0"`, features padrão, o `hayro-interpret` do leitor é o mesmo) rasteriza o par 6 com fidelidade e folga de tempo e de memória. Nenhuma alternativa foi necessária.

**O que muda para o T9:**

- Dependência `hayro = "0.10.0"` no `folio-core` (e o `image` com `png` e `jpeg` já existe).
- Escala = dpi / 72 nos dois eixos; o tamanho final vem do `Pixmap` (`width()`, `height()`), truncado. A página que passa de 100 MP, ou de 65.535 pixels em algum lado, usa a escala menor que cabe.
- `Pdf::new_with_password(bytes, senha)` como o leitor; os erros de senha viram o mesmo erro do leitor.
- Um pixmap por vez, descartado após gravar; codificar por linhas. Cancelamento entre páginas.
- Medir no Android com o comando acima antes de fechar o limite de 100 MP naquela plataforma.

## Arquitetura

Toda conversão é um leitor (spec 07) seguido de um escritor, ligados pelo modelo de documento:

```text
origem ─▶ leitor do formato de origem ─▶ modelo de documento ─▶ escritor do formato de destino ─▶ destino
```

O leitor de DOCX recusa como inválido o pacote cujo XML passa de 256 níveis de aninhamento (spec 07, DOCX), também na conversão.

Com 4 leitores e 4 escritores, as 12 conversões da 0.1.0 saem das combinações. Melhorar um leitor melhora todas as conversões que saem daquele formato. É a mesma arquitetura do Pandoc, reproduzida em Rust com bibliotecas embarcáveis.

A conversão reconstrói o documento: preserva texto, ordem e estrutura (títulos, listas, ênfase, tabelas, imagens, conforme o leitor de origem reconhece), mas não a aparência exata da origem: posições, colunas, espaçamento, alinhamento, cor e a fonte de cada trecho se perdem. Do PDF para o DOCX, a tipografia do documento (fonte e tamanho do corpo e de cada nível de título) é preservada.

## Escritores

| Formato | Base | O que é nosso |
|---|---|---|
| TXT | — | Imprimir o texto (regras abaixo) |
| MD | `comrak` (impressão de CommonMark a partir da árvore) + `saphyr` (front matter) | Montar a árvore do comrak a partir do modelo (regras abaixo) |
| DOCX | `zip` + `quick-xml` (os mesmos do leitor de DOCX) | Montar o pacote do Word a partir do modelo (regras abaixo). O `docx-rs` foi descartado: não grava título, assunto, autor nem palavras-chave, e grava autor "unknown" e datas de 1970 quando faltam |
| PDF | `typst` (biblioteca, via `typst-as-lib`) + `typst-pdf` | Um template Typst fixo (página, margens, fontes, tamanhos) e a tradução do modelo em dados para ele: dicionários com o tipo de cada bloco e de cada trecho, passados em `sys.inputs`. O template monta o documento a partir desses dados, então o texto do documento nunca é interpretado como código Typst e não precisa de escape |

**TXT:** texto em UTF-8 sem BOM, linhas terminadas em `\n`. É o único destino sem marcação; o que o texto puro não representa, como ênfase, metadados e páginas, se perde:

- **Blocos:** separados por uma linha em branco. O arquivo termina numa quebra de linha; modelo sem blocos gera arquivo vazio.
- **Título:** só o texto, numa linha.
- **Parágrafo:** o texto dos trechos; a quebra de linha vira `\n`. Ênfase e código inline ficam só com o texto.
- **Link:** o texto seguido do endereço entre parênteses, `Folio (https://example.org)`. Quando o texto já é o endereço, ele aparece uma vez só; link interno (`#...`) fica só com o texto.
- **Lista:** um item por linha, com `- ` ou `1. `, `2. `…, sem linha em branco entre os itens. O resto do item (outra linha, outro bloco, uma sublista) é recuado até o começo do texto do item.
- **Citação:** cada linha começa com `> `.
- **Código:** as linhas como estão, recuadas 4 espaços; a linguagem se perde.
- **Tabela:** uma linha por linha da tabela, com as células separadas por tabulação, para colar numa planilha. Quebra de linha dentro da célula vira espaço.
- **Imagem:** ver "Imagens".
- **Separador:** uma linha `---`.
- **Quebra de página e metadados:** somem.

**MD:** CommonMark com tabelas do GitHub, em UTF-8 sem BOM, linhas terminadas em `\n`. O escritor monta a árvore do comrak a partir do modelo e o comrak a imprime, então o escape do Markdown é o do comrak. O escritor devolve o texto do MD e as imagens a gravar na pasta `.assets`, e recebe o nome final dessa pasta (ver "Imagens"):

- **Metadados:** viram front matter YAML entre linhas `---`, só com os campos que existem: `title`, `author`, `subject`, `tags` (lista, das palavras-chave) e `date` (a data de criação, em RFC 3339 UTC). Sem nenhum desses campos, o arquivo não tem front matter. O `extra` não entra: é próprio do formato de origem.
- **Texto:** os caracteres que o Markdown leria como marcação (`*`, `_`, `#`, `[`, `<`...) saem escapados. Relido pelo leitor de MD, o texto é o mesmo.
- **Título, parágrafo, ênfase, código inline e link:** a marcação do Markdown (`#` a `######`, `**`, `*`, crases, `[texto](endereço)`). A quebra de linha vira quebra forçada.
- **Lista:** `-` ou `1.`, com aninhamento. Sem linha em branco entre os itens, a não ser que algum item tenha mais de um bloco além das sublistas (dois parágrafos, um parágrafo e um código): aí a lista sai espaçada, com linha em branco entre os blocos, senão os parágrafos de um item se juntariam ao reler.
- **Citação:** `>`.
- **Código:** bloco cercado por crases, com a linguagem quando existe.
- **Tabela:** tabela do GitHub; a primeira linha vira o cabeçalho. Linhas com menos células são completadas com células vazias, porque a tabela do GitHub exige o mesmo número de colunas em todas.
- **Imagem:** um parágrafo só com `![texto alternativo](pasta/imagem-N.ext)`, com N contado a partir de 1 na ordem do documento e a extensão do tipo (`png`, `jpg`, `gif`, `webp`, `svg`).
- **Separador:** quebra temática.
- **Quebra de página:** some.

**DOCX:** um pacote do Word montado pelo Folio, só com as partes necessárias: `[Content_Types].xml`, as relações, `word/document.xml`, `word/styles.xml`, `word/numbering.xml` (quando há lista), as imagens em `word/media/` e `docProps/core.xml` (quando há metadados). Relido pelo leitor de DOCX (spec 07), o modelo volta igual, menos o que esse leitor não reconhece: código, separador e código inline, que voltam como texto comum ou somem.

- **Página:** A4, margens de 2,5 cm, como no PDF.
- **Estilos:** os nomes internos do Word, que o Word e o LibreOffice mostram traduzidos: "Normal", "heading 1" a "heading 6", "Quote" e "Hyperlink", mais "Code" para código. Texto na fonte e no tamanho do corpo da tipografia do modelo; sem eles, em Calibri 11 pt (o LibreOffice usa a Carlito, de mesmas medidas). Cada "heading N" usa o tamanho do nível na tipografia (sem ele, 16, 14, 13, 12, 11 e 11 pt), a fonte do nível só quando difere da do corpo, e negrito quando o nível é negrito ou não há tipografia. O tamanho é copiado como está, mesmo de página que não é A4: um título de 40 pt de um PDF de slides continua com 40 pt na página A4. O DOCX só nomeia a fonte, sem embuti-la: quem abre usa a fonte se ela estiver instalada, ou a substituta que o programa escolher. Código em Courier New.
- **Parágrafo e título:** um parágrafo com o estilo; a quebra de linha vira `w:br`. Negrito e itálico viram `w:b` e `w:i`; código inline, um trecho em Courier New.
- **Link:** externo, por uma relação com `TargetMode="External"`; `#âncora`, por `w:anchor`. O texto do link leva o estilo de caractere "Hyperlink" (azul e sublinhado), como o Word faz.
- **Lista:** parágrafos numerados, com o nível (`w:ilvl`) dado pelo aninhamento, com marcador ou número decimal. Cada lista numerada começa do 1. Os blocos de um item depois do primeiro saem recuados até o texto do item, sem número; relidos, ficam fora da lista, porque o leitor só reconhece como item o parágrafo numerado.
- **Citação:** os parágrafos e títulos dela com o estilo "Quote"; os outros blocos dentro dela saem como se estivessem fora.
- **Código:** um parágrafo com o estilo "Code", com as linhas separadas por `w:br` e os espaços preservados.
- **Tabela:** grade com bordas, com a primeira linha como cabeçalho repetido em cada página. Linhas com menos células são completadas com células vazias.
- **Imagem:** embutida no ponto em que aparece, com o texto alternativo em `descr`. O tamanho é o da imagem a 96 dpi, reduzido proporcionalmente para caber na largura do texto; a largura e a altura vêm do cabeçalho do arquivo (PNG, JPEG, GIF, WebP). SVG, que o Word só aceita acompanhado de uma cópia em PNG, e imagem cujo tamanho não se consegue ler viram o texto alternativo entre colchetes, como no TXT; sem texto alternativo, somem.
- **Separador:** um parágrafo vazio com borda inferior.
- **Quebra de página:** `w:br` de página.
- **Metadados:** em `docProps/core.xml`, só os que existem: título, autor (`dc:creator`), assunto, palavras-chave (separadas por `; `), criação e modificação (W3CDTF, UTC). Sem nenhum desses, o pacote não tem `core.xml`.

**PDF:** o modelo vira dados (`sys.inputs`) para um template Typst fixo, e o `typst-pdf` gera o arquivo. O texto do documento nunca é código Typst. Relido pelo leitor de PDF (spec 07), o texto volta na mesma ordem; a estrutura volta até onde esse leitor a deduz (títulos, parágrafos, listas e ênfase).

- **Página e texto:** A4, margens de 2,5 cm; Libertinus Serif 11 pt, justificado e **sem hifenização**: o leitor de PDF mantém o hífen de fim de linha, e um texto hifenizado ganharia hífens no meio das palavras ao ser relido ou convertido de novo. A justificação só estica os espaços, nunca os encolhe: num espaço encolhido, os programas que extraem texto do PDF (`pdftotext`, a busca e a cópia dos leitores de PDF) deixam de ver o espaço e juntam as palavras.
- **Títulos:** em negrito, com um tamanho por nível, todos a partir de 1,16 vez o corpo, para que o leitor de PDF os reconheça como títulos (ele exige 1,15).
- **Ênfase e código inline:** negrito, itálico e DejaVu Sans Mono.
- **Link:** externo, clicável; `#âncora` sai só com o texto, porque o modelo não marca o destino.
- **Lista:** marcadores `•`, `◦` e `▪` por nível (os que o leitor de PDF reconhece) ou números `1.`, com aninhamento recuado.
- **Citação:** bloco recuado.
- **Código:** DejaVu Sans Mono 9 pt, com as quebras de linha do original.
- **Tabela:** grade com bordas, com a primeira linha como cabeçalho repetido em cada página, e o texto das células em 9 pt: sem hifenização, uma palavra longa numa tabela de muitas colunas (`ESPECIFICAÇÃO` numa grade de sete) invadiria a célula vizinha. Uma palavra que nem em 9 pt cabe na coluna ainda invade. Linhas com menos células são completadas com células vazias.
- **Imagem:** no tamanho próprio, reduzida para caber na largura do texto. PNG, JPEG, GIF, WebP e SVG entram; imagem de outro tipo ou cujo tamanho não se consegue ler vira o texto alternativo entre colchetes, como no TXT, e sem texto alternativo some.
- **Separador:** uma linha horizontal da largura do texto.
- **Quebra de página:** começa uma página nova, sem gerar página em branco.
- **Metadados:** título, autor, assunto, palavras-chave e data de criação, só os que existem. Sem data de criação no modelo, o PDF não tem data (o Typst usaria a de hoje).

**Fontes do PDF:** embarcadas no app, nunca as do sistema. Padrão: as fontes livres do `typst-assets` (Libertinus Serif no corpo, DejaVu Sans Mono no código). Georgia, usada na página do protótipo, é licenciada pela Microsoft e não pode ser embarcada.

## As 12 conversões

| Origem ↓ / Destino → | PDF | TXT | MD | DOCX |
|---|---|---|---|---|
| PDF | — | Simples | Difícil | Difícil |
| TXT | Simples | — | Trivial | Simples |
| MD | Média | Simples | — | Média |
| DOCX | Média | Simples | Média | — |

A dificuldade vem quase toda do leitor. Sair de PDF é difícil porque o leitor de PDF deduz a estrutura (spec 07). Gerar PDF deixou de ser o gargalo com o Typst: DOCX → PDF e MD → PDF passam a ser médias.

## Pares dos formatos novos

Os formatos que entraram depois da 0.1.0 (specs 12, 13 e 16) não passam pelo modelo de documento: planilha é célula, imagem é pixel, e o ODT → PDF compõe o layout que o modelo não guarda. O ODT → MD e o ODT → TXT passam pelo modelo, porque esses destinos não guardam layout. Cada par tem o próprio caminho, e só existem os pares desta tabela, sem combinações. Um par só aparece no menu Converter depois de implementado.

| # | Origem → destino | Caminho | Perda (só do destino) |
|---|---|---|---|
| 1 | ODT → PDF | O PDF que o Reader já compõe (spec 16) | A fonte que não está instalada é substituída (spec 16) |
| 2 | ODT → MD, ODT → TXT | `read_odt` (modelo de documento) + escritores de MD e TXT | Layout: fontes, cores, recuos, posição das imagens |
| 3 | JPG → PNG, PNG → JPG | `image` | Ver "Imagem ↔ imagem" |
| 4 | JPG → PDF, PNG → PDF | Typst, uma página com a imagem | EXIF fora do mapeamento de metadados |
| 5 | XLSX → CSV | Leitor de planilhas (spec 12) + escritor de CSV | Fórmulas (fica o valor), estilos, células mescladas; as abas viram arquivos |
| 6 | PDF → JPG, PDF → PNG | Renderizador de páginas (spike S13) | Texto e vetores viram pixels |
| 7 | XLSX → PDF | A detalhar antes de implementar | Fórmulas (fica o valor calculado) |
| 8 | ODS → XLSX | Leitor de ODS completo + escritor de XLSX, a detalhar antes de implementar | Só o que o XLSX não tem equivalente |
| 9 | PDF → EPUB | Leitor de PDF (spec 07) + estrutura de livro + escritor de EPUB | A aparência da página (posição, fontes, cores), ver "PDF → EPUB" |

A ordem de implementação é a da tabela, com o par 9 antes do 7 e do 8. Ficam fora, no `ideias.md`: ODT → DOCX (pelo modelo perderia o layout, que o DOCX guarda) e CSV → XLSX (falta decidir o tipo das células).

### Saída em pasta

Um par que gera vários arquivos (XLSX → CSV, PDF → imagens) gera **sempre** uma pasta, mesmo quando sai um arquivo só (PDF de uma página, planilha de uma aba):

- **Nome:** a pasta tem o nome do original sem a extensão (`Trabalho.pdf` → `Trabalho/`), no diretório do original. Se o nome existir, ganha o sufixo automático (`Trabalho (1)/`, spec 01).
- **Arquivos:** numerados na ordem da origem, com zeros à esquerda pelo total (no mínimo 2 algarismos), para que fiquem em ordem em qualquer gerenciador de arquivos.
- **Publicação:** a pasta nasce inteira num temporário em `.folio/tmp/` e é publicada de uma vez, sem sobrescrita. Uma falha ou um cancelamento no meio não deixa pasta nem arquivo parcial.
- **Índice:** cada arquivo da pasta vira um documento com a relação `converted_to` a partir do original.
- **Falha de índice:** a pasta publicada já está inteira e visível, e nada que a conversão criou é apagado. Um arquivo que não indexa fica para o watcher, e a conversão termina com sucesso. Se o primeiro arquivo não for um documento, o que abre é o primeiro que for.
- **Ao terminar:** abre no Reader o primeiro arquivo da pasta; o toast diz "{nome da pasta} criada · {nome do original} preservado".

### Metadados de imagem

Os pares com imagem (3, 4 e 6) levam os metadados de um formato para o outro sempre que o destino tem onde guardá-los:

| Dado | JPEG | PNG | PDF |
|---|---|---|---|
| Título | EXIF `ImageDescription` | `tEXt`/`iTXt` `Title` | `Title` |
| Autor | EXIF `Artist` | `tEXt`/`iTXt` `Author` | `Author` |
| Data de criação | EXIF `DateTimeOriginal` | `tEXt` `Creation Time` | `CreationDate` |
| EXIF inteiro | Segmento APP1 | Chunk `eXIf` | — (não tem onde guardar) |
| Perfil de cor | Segmento ICC | Chunk `iCCP` | Perfil ICC da imagem |
| XMP | Segmento APP1 (XMP) | `iTXt` `XML:com.adobe.xmp` | — |
| Densidade | JFIF (ou EXIF `XResolution`, `YResolution` e `ResolutionUnit`, quando o JFIF não traz unidade) | `pHYs` (por metro) | Tamanho da página |

O EXIF vai inteiro, inclusive a localização (GPS): o original já a tem, e a conversão não esconde nem acrescenta nada. A spec 13 continua sem ler nem mostrar a localização.

O `Creation Time` do PNG guarda a data em ISO 8601 sem fuso (`2024:05:01 10:20:30` vira `2024-05-01T10:20:30`), porque o EXIF não tem fuso e o RFC 1123 exige um; uma data malformada não grava o chunk. Título e autor vão em `tEXt` quando cabem em Latin-1 e em `iTXt` (UTF-8) caso contrário; vazios ou ausentes, não se gravam.

### 1 · ODT → PDF

Grava os mesmos bytes que o Reader mostra (spec 16): o PDF composto pelo Typst a partir dos dados visuais do ODT. Mesma fila, progresso e cancelamento das outras conversões. O que a spec 16 não resolve (desenhos complexos, objetos incorporados) também fica de fora do PDF. Um ODT sem conteúdo vira um PDF válido de uma página em branco; a conversão nunca grava um PDF vazio (0 bytes).

### 2 · ODT → MD e ODT → TXT

`read_odt` gera o modelo de documento (spec 16) e os escritores de MD e TXT desta spec gravam o destino, com as mesmas regras das 12 conversões. As imagens do ODT vão para a pasta `{nome}.assets/` do MD, como as das outras origens.

### 3 · Imagem ↔ imagem

- **JPG → PNG:** sem perda. Os pixels decodificados do JPEG vão para o PNG sem compressão com perda; os artefatos que o JPEG já tinha continuam. O arquivo fica maior. Um JPEG em CMYK vira RGB, porque o PNG não tem CMYK (perda do destino); o perfil ICC de CMYK fica de fora nesse caso. Também ficam de fora, por perda do destino, o perfil incompleto (os pedaços do ICC no JPEG não cobrem a sequência inteira) e o de espaço de cor que o PNG não aceita naquele tipo (só `RGB ` para RGB e `GRAY` para cinza), e o IPTC, que o PNG não tem onde guardar.
- **PNG → JPG:** o JPEG sempre perde um pouco (perda do destino). Para reduzir ao mínimo: qualidade 100 e sem subamostragem de cor (4:4:4). A transparência é composta sobre **branco**. Um PNG de 16 bits por canal vira 8 bits, o máximo do JPEG. Cinza (com ou sem alfa) vira JPEG cinza; paleta e RGB(A) viram RGB. O perfil ICC vai quando o espaço de cor bate com o do JPEG gerado (`RGB ` para RGB, `GRAY` para cinza). Um PNG com `eXIf` leva o EXIF intacto, byte a byte, e os chunks de texto não são fundidos nele; sem `eXIf`, título, autor e data dos textos geram um EXIF mínimo com esses três campos, e `Creation Time` só vira `DateTimeOriginal` no formato exato `AAAA-MM-DDTHH:MM:SS`. EXIF ou XMP que não cabe num segmento `APP1` (65533 bytes) fica de fora (perda do destino), e o XMP estendido também. O mesmo vale para um perfil ICC maior que o JPEG consegue guardar (255 segmentos `APP2`). Um lado acima de 65535 pixels não cabe num JPEG: `TooLarge`/`ImageTooLarge` (limite do destino), conferido antes de decodificar. A densidade passa nos dois sentidos (`pHYs` por metro ↔ JFIF em DPI, arredondada); uma razão de aspecto sem unidade passa como sem unidade.
- **Orientação:** o EXIF vai inteiro, então a orientação continua nele e os pixels não são girados.
- **Limites:** os da exibição (spec 13): 128 MiB e 100 megapixels, conferidos antes de decodificar; acima, `TooLarge` ou `ImageTooLarge`.

### 4 · Imagem → PDF

Uma página do tamanho da imagem, com a imagem inteira e sem margem:

- **Sem recompressão:** o JPEG entra no PDF como está (`DCTDecode`, os mesmos bytes do arquivo); o PNG entra sem perda, com a profundidade de bits (8 ou 16 por canal) e o perfil de cor que tem. Um JPEG com a varredura corrompida entra como está, sem erro: o PDF guarda os bytes e o leitor decide o que mostrar. No PDF, o JPEG não passa de 16384 px por lado (o limite do decodificador que lê o cabeçalho) e o PNG não pode ter chunk acima de 64 MiB; acima disso a conversão falha com `ImageTooLarge`, mesmo que a imagem caiba nos 100 megapixels. O perfil de cor entra até a versão 4.2 do ICC; um perfil mais novo fica de fora (o PDF sai sem perfil, com os pixels iguais).
- **Tamanho da página:** pela densidade declarada (JFIF ou EXIF no JPEG, `pHYs` no PNG); sem densidade, 1 pixel = 1 ponto (72 dpi). Densidade inválida (zero, infinita ou que não cabe) vale como ausente. Densidade sem unidade (JFIF `units=0`, `pHYs` sem unidade) só dá a proporção do pixel: aplica-se a razão x:y ao 1 pixel = 1 ponto. Um lado acima de 14400 pontos (o limite de página do PDF) reduz a página inteira na mesma proporção; a imagem continua inteira, só a escala muda. Depois desse ajuste, nenhum lado fica abaixo de 3 pontos (o mínimo do PDF): o lado curto sobe a 3 pontos, e uma tira muito fina sai com a proporção levemente alterada. Os pontos saem da densidade declarada, sem arredondá-la (150 dpi em 300 × 150 px dá exatamente 144 × 72 pt).
- **Orientação:** a página tem a largura e a altura da imagem já orientada (as orientações 5 a 8 trocam os lados) e a imagem é desenhada com a transformação de rotação ou espelhamento da orientação EXIF (do JPEG ou do `eXIf` do PNG), por matriz, sem reamostrar os pixels.
- Metadados pelo mapeamento acima; o resto do EXIF se perde (o PDF não tem onde guardá-lo).
- **Erros:** imagem que não decodifica (inclusive PNG truncado) falha com `ReadFailed`; acima dos limites, com `ImageTooLarge`.

### 5 · XLSX → CSV

Saída em pasta, um CSV por aba: `Planilha/01 Vendas.csv`, `Planilha/02 Custos.csv`.

- **Todas as abas com células** entram, inclusive as ocultas, na ordem da pasta de trabalho. Abas de gráfico e de diálogo não têm células e ficam de fora.
- **Nome do arquivo:** o número da aba e o nome dela; os caracteres que não valem em nome de arquivo (`/ \ : * ? " < > |` e de controle) viram `_`.
- **Conteúdo:** o retângulo usado da aba (spec 12), vírgula como separador, aspas pela RFC 4180, linhas terminadas em `\r\n` e UTF-8 com BOM (sem o BOM, o Excel lê os acentos errado).
- **Valores sem perda:** número com todos os algarismos (a menor representação que volta ao mesmo valor), data em ISO 8601 (`2025-04-03`, `2025-04-03T14:30:00`), hora sem data como `14:30:00`, duração em ISO 8601 como o palco a mostra (`PT36H00M00S`), booleano `TRUE`/`FALSE`, erro como o texto dele (`#DIV/0!`), texto inteiro, sem o corte de 32 KiB do palco (spec 12). Fórmula sai como o valor calculado que o arquivo guarda. O texto vai como está, mesmo quando começa com `=`, `+`, `-` ou `@`: o CSV não tem como marcá-lo como texto, e uma planilha pode interpretá-lo como fórmula ao abrir o CSV.
- **Limites:** os da leitura (spec 12), mais dois da escrita. Uma aba acima de 5 milhões de células, ou cujo retângulo usado (linhas × colunas, vazias inclusive: o CSV as escreve) passa de 5 milhões, faz a conversão inteira falhar com `SheetTooLarge`; a spec 12 conta só as células com valor no XLSX, por isso o retângulo é uma regra daqui. O texto das células de toda a conversão tem teto de 512 MiB (`max_csv_bytes`): acima dele, a conversão falha com `TooLarge` (o limite em bytes), porque uma mesma string repetida em milhões de células cabe no arquivo mas explode na saída. Cada aba é lida e escrita em sequência, só uma na memória, dentro da pasta temporária: todas as abas ou nenhuma, sem pasta parcial.

### 6 · PDF → JPG e PDF → PNG

Saída em pasta, uma imagem por página, na ordem: `Trabalho/Trabalho-01.png`, `Trabalho/Trabalho-02.png`.

- **Resolução:** 300 dpi. Uma página que passaria de 100 megapixels nessa resolução (spec 13) é renderizada na maior resolução que cabe no limite.
- **Fundo:** branco, opaco.
- **JPG:** qualidade 100, 4:4:4, como no par 3.
- **Memória:** uma página por vez, renderizada, gravada e descartada antes da próxima. O progresso é a fração de páginas.
- **Metadados:** título, autor e data do PDF vão para cada imagem pelo mapeamento acima. A data grava os números do horário local que o próprio PDF declara (`D:20240501102030-03'00'` vira `2024-05-01T10:20:30`), porque o EXIF e o `Creation Time` não têm fuso. O EXIF que não cabe num segmento APP1 do JPEG (título ou autor enormes) fica de fora, como no par 4. As imagens declaram a densidade usada: 300 dpi, ou a menor, quando a página foi reduzida.
- **Renderizador:** `hayro` 0.10.0, decidido pelo spike S13 (ver o resultado do S13).

### 7 · XLSX → PDF

A detalhar antes de implementar. Pelo princípio, o PDF preserva o que consegue representar: valores formatados, fontes, cores, bordas, células mescladas, larguras de coluna e alturas de linha, abas na ordem, área e configuração de impressão que o arquivo declara.

### 8 · ODS → XLSX

A detalhar antes de implementar. O XLSX guarda quase tudo que o ODS tem: fórmulas, formatação de números e células, células mescladas, larguras, alturas, abas ocultas. O `calamine` só entrega valores e fórmulas; o par exige um leitor de ODS completo e um escritor de XLSX. Só se perde o que o XLSX não tem equivalente, listado na seção quando ela for detalhada.

### 9 · PDF → EPUB

Para ler um livro técnico como livro: o texto se ajusta à tela, o sumário navega e o código mantém o recuo. O destino é um EPUB 3 reflowable, que abre no Folio (spec 14) e em qualquer leitor. O par é para **livros digitais de uma coluna**; um PDF digitalizado é recusado.

**Nada some em silêncio.** Cada coisa que a página do PDF tem vai para um lugar definido do EPUB:

| No PDF | No EPUB |
|---|---|
| Texto, títulos, listas, ênfase, código | XHTML, pela estrutura que o leitor de PDF deduz (spec 07) |
| Sumário (outline) | Sumário navegável e divisão em capítulos |
| Número da página impressa | Lista de páginas e marcas de página |
| Cabeçalho e rodapé repetidos | Saem do meio do texto (ver "Páginas") |
| Hífen de fim de linha | Resolvido pelo vocabulário do livro (ver "Texto corrido") |
| Nota de rodapé | Nota ligada à chamada |
| Link para um site ou para outro ponto do livro | Link para o mesmo endereço, ou para o mesmo ponto do EPUB |
| Tabela desenhada com fios ou fundos | Tabela, com as mesmas linhas e colunas; na dúvida, imagem da região, com o texto dela preservado |
| Fórmula, desenho | Imagem da região, com o texto dela preservado |
| Imagem raster | A mesma imagem |
| Caractere sem leitura confiável | `�`, e o aviso no fim diz quantos são e em que páginas |

**Perda:** a aparência da página (posição, quebras de linha, fontes, cores, entre elas o realce de sintaxe). O EPUB é lido com a fonte e a página que o leitor escolhe.

**Recusa.** Uma página é **digitalizada** quando nenhum texto dela aparece (não tem texto, ou só tem o texto invisível que um OCR deixa) e uma imagem cobre pelo menos metade da área visível. Com mais da metade das páginas assim, a conversão falha com `ScannedPdf` antes de gravar qualquer coisa. Página digitalizada solta num livro digital (a capa, uma foto) entra como imagem.

**Capítulos:**

- **Com outline:** cada entrada do primeiro nível abre um capítulo, um arquivo XHTML. Num livro dividido em partes, abrem também as entradas logo abaixo de uma parte ("Parte I", "Part 2") e, quando há mais de uma, as chamadas "Capítulo N", em qualquer nível: cada capítulo do livro começa num arquivo. O outline manda no nível do título: a linha que tem o texto da entrada, na página que ela aponta, vira título com o nível da entrada, mesmo desenhada no tamanho do corpo; o tamanho da letra (spec 07) só decide os títulos que o outline não cita.
- **Sem outline:** abre um capítulo cada título do maior nível que aparece mais de uma vez. Sem nenhum, o livro é um capítulo só, com o título do livro.
- **Antes do primeiro capítulo** (capa, créditos, sumário impresso) fica um capítulo com o título do livro.
- **Capítulo grande:** um que passa de 500 KB de XHTML é partido nas entradas do nível seguinte e, sem elas, entre dois blocos. Isso só muda os arquivos; o sumário é o mesmo.
- **Sumário:** o outline inteiro, aninhado, cada entrada no seu título. O título é achado pelo texto, sem contar maiúsculas, espaços, ligaduras, a numeração da seção e o "Capítulo N:" da entrada, na página que ela aponta ou nas duas seguintes (alguns programas apontam o índice uma ou duas páginas antes), e pode ocupar até três linhas soltas. Entrada cujo título não se acha aponta para o começo da página.

**Páginas:**

- **Rótulo de cada página:** o `PageLabels` do PDF (`iv`, `12`); sem ele, o número impresso, quando a diferença entre ele e a posição da página é a mesma na maioria das páginas numeradas; sem os dois, a posição no PDF.
- **Marcas:** cada página vira uma marca (`epub:type="pagebreak"`) e uma entrada na lista de páginas (`page-list`). Quando um parágrafo ou um código atravessa a virada, a marca fica antes dele.
- **Cabeçalho e rodapé:** a linha mais alta e a mais baixa de cada página saem do fluxo num destes casos:
  - começa ou termina com o rótulo da própria página, na mesma altura que em pelo menos três páginas;
  - é o título de um capítulo ou seção que já começou, na mesma altura que em pelo menos três páginas; fica na página que o outline aponta para esse título e nas duas seguintes;
  - é igual, sem contar algarismos, em três de cinco páginas seguidas, na mesma altura.

  Repetir-se longe não basta: um "Exercícios" em cada capítulo é título. Linha de código e linha de sumário impresso (com fileira de pontos) nunca saem. O texto que não termina com um título do livro fica uma vez, onde apareceu primeiro, sem o rótulo.
- **Fora da página:** texto fora da área visível (marcas de corte da gráfica) não entra.

**Texto corrido:**

- **Hífen de fim de linha:** decidido pelas palavras do próprio livro, sem contar código. Antes de maiúscula ou algarismo, o hífen fica. Se o livro escreve a palavra com hífen mais vezes que unida, fica; se a escreve unida, une. Se não a escreve de nenhuma das duas formas, o hífen fica quando o livro não hifeniza (há menos palavras cortadas do que compostas nas quebras), quando a palavra já tem outro hífen ou quando as duas partes são palavras do livro; senão, une. Uma palavra composta que o livro escreve uma vez só, no fim da linha, pode sair sem o hífen. Não vale para código.
- **Endereço partido em duas linhas:** une sem espaço, com o hífen que tiver.
- **Hífen condicional** (`U+00AD`) que a página desenha vira hífen: os leitores o escondem.
- **Virada de página:** um parágrafo que não fecha a frase continua na página seguinte, se ela começa com texto do mesmo tamanho e com minúscula, ou se a última linha é cheia (chega a 80% da largura do texto e tem pelo menos 15 corpos). O item de lista também, se o texto seguinte começa alinhado com o dele. Título, linha de sumário impresso e imagem entre as duas partes impedem a junção. Dois blocos de código em páginas seguidas, um no fim e outro no começo, viram um só, com o recuo de cada linha contado da mesma margem, mesmo quando a margem muda entre páginas pares e ímpares.

**Listas:** o número que se lê é o da página. Itens seguidos se partem onde um número vem depois de um marcador, ou o contrário; cada parte é uma lista do seu tipo, e a aninhada fica no item de cima. Uma parte numerada só vira lista ordenada quando conta 1, 2, 3…; senão (começa no 5, pula um número, continua depois de um bloco de código), cada item é um parágrafo com o número como está impresso ("5. Texto", "2) Texto"), seguido do que está aninhado nele.

**Notas de rodapé:** a chamada (algarismo menor e acima da linha) e a nota (parágrafo no pé da mesma página, em corpo menor, que começa com o mesmo número) formam um par. A chamada vira link (`epub:type="noteref"`) e a nota vai para o fim do capítulo (`epub:type="footnote"`), com o link de volta. Sem par, nada muda de lugar: a nota fica como parágrafo onde está, e a chamada, como texto.

**Links:** o texto sob a área de um link do PDF (`/Link`) vira link.

- **Para fora** (`/URI`): o mesmo endereço, só `http`, `https` e `mailto`. Outro esquema fica só o texto.
- **Para dentro** (`/Dest` ou `/GoTo`): o título que está no destino, se houver um até uma linha abaixo dele; senão, a marca da página de destino. Destino que não existe fica só o texto.
- Um link partido em duas linhas é um link só. A chamada de uma nota que formou par usa o link da nota.

**Tabelas.** Três ou mais fios ou bordas de caixa na horizontal, com as mesmas duas pontas, e colunas de texto entre eles: divisas desenhadas de cima a baixo, ou faixas verticais que nenhuma letra toca. Dois fios bastam quando há divisa desenhada e uma legenda "Tabela N" ao lado.

- **Linhas:** uma por faixa entre dois fios. Quando só o cabeçalho é separado por fio, cada linha de texto com a primeira célula preenchida abre uma linha da tabela, e as outras continuam a de cima.
- **Células:** o texto de cada uma é lido como um parágrafo, com a ênfase, o código e as palavras partidas resolvidas. Linha de código e item com marcador começam em linha nova dentro da célula.
- **Vira imagem, com o texto junto,** a tabela que o leitor não monta com segurança: célula mesclada, letra em cima de uma divisa, linhas que não dá para separar, código com recuo ou figura dentro de uma célula, letra que o PDF não diz qual é (como os símbolos do Wingdings). A imagem leva também o cabeçalho e as linhas mescladas de cima e de baixo.
- **Não é tabela:** quadro de uma coluna só, listagem de código com fundo ou moldura, sumário e índice, também em caixas, e texto em caixas sobre uma foto. Continuam como texto.
- **Tabela que passa de uma página para outra** fica como duas, uma em cada página.

**Regiões como imagem.** O que o leitor não reconstrói com segurança entra como imagem do trecho da página, a 200 dpi, com o texto junto:

- **Desenho vetorial** de figura (diagrama, gráfico), com os rótulos que estão dentro dele. Moldura, fundo e fio de código, nota ou tabela não são desenho.
  - **Com legenda** ("Figure 1.2", "Fig. 3", "Figura 4", também em maiúsculas; não é legenda uma frase como "Figure 1.2 shows", nem a linha que continua o parágrafo de cima): a figura é o que está desenhado entre a legenda e o parágrafo de cima, ou o de baixo quando não há nada acima, com os rótulos encostados.
  - **Sem legenda:** o que está desenhado junto (até 0,9 corpo) com traços inclinados ou curvos, ou com três caixas ou mais, e os rótulos encostados. Fica na altura em que a página o desenha. Uma seta sobre uma listagem leva a listagem inteira.
  - **Continua como texto** o que a região cortaria no meio de um parágrafo, a listagem de código com moldura, e o texto que só tem fios em volta ou sublinhado. Sem legenda, também: o título de capítulo ou seção (letra maior que a do corpo e no sumário do PDF; sem sumário, basta a letra), a linha de prosa com algo desenhado no meio, a grade e o cabeçalho de tabela.
  - **Enfeite não entra:** faixas sem texto e o desenho pequeno (até 5 corpos), sem legenda, do mesmo tamanho em três páginas ou mais.
  - **Uma imagem raster sozinha** fica com os bytes dela, sem redesenhar.
  - **Lugar:** junto da legenda, do lado em que a página a desenha. Figuras que se encostam, como as de legendas lado a lado, viram uma imagem só.
- **Tabela** que não dá para montar com segurança (ver "Tabelas").
- **Fórmula** em linha própria, com um sinal matemático e algo empilhado (sobrescrito, fração, somatório, matriz). As linhas de uma fórmula alinhada formam uma imagem só, com o número dela ("(2.45)") dentro.
  - Aparece no tamanho do texto em volta, e não no da página. O texto dela fica só no texto alternativo, numa linha.
  - **Continua como texto** a fórmula no meio da frase, a que não tem nada empilhado, o código com operadores, o item de lista e o fim de parágrafo que tem um expoente.
- **O texto da região** fica no texto alternativo da imagem e, quando tem mais de uma linha, também num trecho recolhido abaixo dela (`<details>`), onde dá para ler, copiar e buscar. O trecho fica fora da figura, para abrir sem mudar a imagem de página, e se chama "Texto da imagem" no idioma do livro (português, inglês, espanhol, francês, alemão ou italiano; nos outros, em inglês).
- **Legenda** ("Figure 5.1", "Tabela 2") em linha própria junto da região ou da imagem vira a legenda dela (`<figcaption>`), acima ou abaixo como na página. Cada imagem tem no máximo uma, e a escolha é de cima para baixo. Com um começo de página ou um destino do sumário entre as duas, a legenda fica como parágrafo.

**Caractere sem leitura confiável:** glifo sem Unicode, com o U+FFFD, um caractere de controle ou um da área de uso privado. Vira `�` no texto. Marcador de lista e enfeite sem Unicode, sozinho no começo da linha, não conta: é só um marcador. O fim da conversão traz a contagem e as páginas, pelo rótulo, e a interface avisa.

**Pacote:**

- **Arquivos:** `mimetype` (primeiro e sem compressão), `META-INF/container.xml`, `EPUB/package.opf`, `EPUB/nav.xhtml` (sumário e lista de páginas), `EPUB/style.css`, `EPUB/chapter-001.xhtml`… e `EPUB/images/`. EPUB 3, sem NCX.
- **Metadados:** título (sem ele, o nome do arquivo), autor, palavras-chave (`dc:subject`), assunto (`dc:description`), data de criação (`dc:date`) e `dcterms:modified` com a hora da conversão. O identificador sai do conteúdo do PDF (`urn:uuid:`, do SHA-1 dele): o mesmo PDF gera sempre o mesmo.
- **Idioma:** o `/Lang` do PDF; sem ele, o idioma, entre português, inglês, espanhol, francês, alemão e italiano, cujas palavras mais comuns predominam no texto e são pelo menos 7% dele (nesses idiomas são de 9% a 26%; em outros, até 5%); na dúvida, `und`.
- **Capa:** a primeira página, em JPEG, com 1600 px de altura (`cover-image`), sem página própria: a primeira página continua também no texto. Se não der para desenhá-la, o livro sai sem capa.
- **Folha de estilo:** só estrutura, sem fonte nem cor de texto: código em `monospace`, com os espaços e as quebras preservados, sem justificar nem hifenizar, e com a linha longa quebrada em vez de cortada; borda fina no bloco de código, para ele aparecer em qualquer cor de página.
- **Imagens:** o JPEG entra como está e as outras em PNG (spec 07). Uma imagem com mais de 10 MB, que o Folio não mostraria (spec 14), é gravada em JPEG de qualidade 90, reduzida se preciso até caber.

**Limites e memória:**

- O EPUB descompactado não passa de 128 MiB, o limite que o Folio abre. Quando a próxima imagem não caberia, ela e as seguintes são reduzidas para 1600 px no lado maior, em JPEG; se nem assim couber, a conversão falha com `DerivativeTooLarge`.
- Cada capítulo e cada imagem vão para o temporário assim que ficam prontos, e a memória deles é liberada. O pacote inteiro nunca fica na memória.
- **Progresso:** as páginas lidas e, depois, os capítulos gravados. O cancelamento é conferido entre páginas e entre capítulos.

**Limites conhecidos:** duas colunas saem na ordem em que o PDF as desenha; listagem com número de linha em outra fonte sai como texto; os de "Código no PDF" (spec 07).

**Como verificar.** Além dos testes com PDFs gerados, os livros do corpus (fora do repositório) são convertidos e comparados com o EPUB oficial, quando existe: pelo menos 90% dos parágrafos e 95% das linhas de código iguais, com o recuo. Em todos, toda palavra do PDF está no EPUB, a não ser as de cabeçalho e rodapé repetidos, e o `epubcheck` não acusa erro.

## Fluxo

1. O usuário escolhe Converter → formato de destino, no documento aberto, ou acha o documento pelo botão "Converter" da Home (`Design/specs/04-home.md`). Só aparecem as conversões disponíveis para aquele documento (`Design/specs/05-document-view.md`). Documento inválido (spec 04) não oferece conversão.
2. **Documento protegido por senha** (spec 04): o Folio usa a senha do documento aberto ou pede a senha, e avisa antes de começar: "O documento convertido não terá senha." O usuário confirma ou desiste.
3. A conversão entra na **fila** e roda em segundo plano (ver "Execução").
4. O leitor de origem produz o modelo e o escritor de destino grava o resultado num temporário em `.folio/tmp/` (spec 01).
5. Sem erro, o temporário é publicado **atomicamente, sem sobrescrita**, no destino final.
6. O índice registra o novo documento e a relação `converted_to`, com os `modified_at` dos dois arquivos (spec 04).
7. O derivado abre no Reader (e entra nos recentes, spec 06), e o toast confirma: "{nome do derivado} criado · {nome do original} preservado".
8. O derivado pode ser lido, movido, compartilhado e convertido de novo como qualquer outro.

**Destino:** na 0.1.0, sempre o diretório do original (de um link simbólico, o diretório do link, spec 04), com o nome do original e a extensão nova: `Trabalho.pdf` → `Trabalho.docx`. O JPEG ganha a extensão `.jpg` (`Foto.png` → `Foto.jpg`). Se o nome já existir, sufixo automático (`Trabalho (1).docx`, spec 01); nunca sobrescreve. Não há escolha de outro diretório.

**Falha:** o temporário é descartado, o original fica intacto, o usuário recebe a mensagem de erro e nenhuma relação é registrada. Temporários órfãos de uma conversão interrompida (app fechado, queda de energia) são removidos na próxima abertura do workspace (spec 01).

## Execução

- **Em segundo plano:** a conversão roda numa thread do core e nunca trava a interface. O usuário pode continuar lendo e navegando.
- **Fila, uma por vez:** pedir outra conversão enquanto uma roda coloca a nova na fila. Uma de cada vez mantém o uso de memória previsível (o modelo de um documento grande, com imagens, ocupa memória) e simplifica a ordem dos sufixos de colisão.
- **Progresso:** o core informa a etapa (lendo, escrevendo) e, quando dá para medir, a fração: na 0.1.0, as páginas lidas de um PDF, a única leitura longa, e as páginas gravadas na conversão de PDF para imagens. Os outros escritores não têm fração: o Typst compila o PDF de uma vez, e os demais são rápidos. Os eventos da fila (`Queued`, `Started`, `Progress`, `Finished`, `Failed`, `Cancelled`, por id do pedido) saem por um canal que o `src-tauri` repassa à interface. O `Finished` traz o documento derivado e, quando a saída é uma pasta (ver "Saída em pasta"), a pasta; nesse caso o documento é o primeiro arquivo dela. No PDF → EPUB, traz também quantos caracteres não tiveram leitura confiável e em que páginas; o toast do fim então fica fixo e diz isso: "{nome do derivado} criado · {N} caracteres não puderam ser lidos (páginas 3, 7 e 12)", com no máximo cinco páginas e "e mais N" no resto. A interface mostra um toast que não some sozinho enquanto a conversão roda: "Convertendo {nome} para {formato}… 40%", com "Cancelar". Itens na fila aparecem como "Na fila".
- **Cancelar:** o core confere o pedido de cancelamento entre as páginas de um PDF lido e logo antes de publicar o derivado. Cancelada, a conversão descarta o temporário, não registra relação e não abre nada; o toast confirma "Conversão cancelada". Um item na fila sai dela sem começar.
- **Erro inesperado:** um panic durante uma conversão conta como falha daquele pedido (`WriteFailed`, com o motivo só no log). O evento `Failed` sai como em qualquer outra falha, a memória volta ao sistema e a fila segue para o próximo pedido.
- Fechar o app com conversão em andamento a interrompe; o temporário é limpo na próxima abertura (spec 01).
- **Memória:** ao fim de cada pedido (concluído, com falha ou cancelado), o app devolve ao sistema a memória que a conversão liberou, para não ficar no patamar do pico depois dela. No Linux com glibc, isso é o `malloc_trim`, e o app também fixa o limite de `mmap` do alocador em 128 KiB na abertura, para que os buffers grandes de uma conversão não fragmentem as arenas. Nas outras plataformas, o alocador fica como está.

## Imagens

As imagens que o leitor de origem reconhece (spec 07) entram no destino que aceita imagem (MD, DOCX, PDF):

- **Do MD:** as mesmas regras da exibição (spec 07, "Imagens no Markdown"). Imagem local dentro do workspace entra no destino, imagem remota **não é baixada**: o destino recebe o texto alternativo no lugar dela, e o endereço como link quando o formato aceita link.
- **Do DOCX:** as imagens embutidas no próprio arquivo.
- **Do PDF:** as imagens raster que o leitor extrai (spec 07): o JPEG que o PDF desenha como ele é, copiado como está, e as outras em PNG; um PDF digitalizado vira um documento só de imagens, sem texto.
- **Para TXT:** imagem vira o texto alternativo entre colchetes (`[Diagrama da arquitetura]`); sem texto alternativo, some.
- **Para MD:** o MD não embute imagem. As imagens são gravadas numa pasta ao lado do derivado, `{nome do derivado}.assets/`, com nomes sequenciais e a extensão do tipo (`Trabalho.assets/imagem-1.png`), e o MD aponta para cada uma por caminho relativo: `![Diagrama](Trabalho.assets/imagem-1.png)`. O nome da pasta é o mesmo em qualquer idioma (convenção do Typora). Sem imagens, não há pasta.

**Publicação com pasta de imagens** (garantia 2 da spec 01):

1. O MD e a pasta nascem juntos num diretório temporário em `.folio/tmp/`.
2. O nome final é escolhido para os dois ao mesmo tempo: o menor sufixo em que **o arquivo e a pasta** estão livres (`Trabalho (1).md` com `Trabalho (1).assets/`). O MD aponta para o nome final da pasta.
3. **A pasta é publicada primeiro, depois o MD**, os dois sem sobrescrita. O MD nunca aparece apontando para uma pasta que não existe.
4. Se a publicação do MD falhar depois da pasta, a pasta volta para `.folio/tmp/` (rename no mesmo filesystem) e é descartada. Nada fica pela metade no workspace.

A pasta é um diretório comum: aparece na árvore e pode ser movida, renomeada ou excluída como qualquer pasta. As imagens dentro dela não são documentos e não aparecem (spec 04).

## Critério mínimo de qualidade

Uma conversão só entra na 0.1.0 se, num corpus de documentos reais por formato de origem:

1. **Nenhum texto se perde nem muda de ordem.** Exceção: PDF digitalizado, que não tem texto.
2. **A estrutura que a origem tem chega ao destino:** títulos continuam títulos, listas continuam listas, ênfase continua ênfase.
3. **O destino abre sem erro nem aviso** no programa de referência do formato (LibreOffice para DOCX, um leitor de PDF, um editor de texto para MD e TXT).

A conversão que não atingir o critério sai da 0.1.0 em vez de atrasar o lançamento, e o dropdown deixa de oferecê-la.

**Como verificar:**

- Os itens 1 e 2 têm teste de integração por conversão (`crates/folio-core/tests/conversions.rs`), com uma amostra por formato de origem: o derivado é relido e comparado com o original, palavra por palavra e em títulos, listas e ênfase (menos no TXT, que não tem marcação).
- No corpus real, `cargo run -p folio-core --example conversion_corpus -- <corpus> <saída>` converte cada documento para os outros três formatos num workspace novo em `<saída>/Folio`, e `scripts/check-derivatives.sh <saída>/Folio <corpus>` abre os derivados nos programas de referência (item 3). Os itens 1 e 2 no corpus são conferidos à mão.

**Resultado (Linux, 2026-11-26):** as 12 conversões ficam na 0.1.0. O corpus foram os documentos dos spikes S2 e S4: 9 PDFs (entre eles um de 190 MB, um digitalizado, um com JPEG2000 e um protegido), 13 DOCX e os 12 PDFs que o LibreOffice gera desses DOCX. Não há MD nem TXT reais no corpus: essas origens ficam cobertas pelos testes de integração.

1. **Abrir sem erro (item 3):** todos os derivados abrem no LibreOffice e no `pdftotext`, sem erro nem aviso. Os documentos protegidos falham com `PasswordRequired`, como esperado (o corpus não passa senha).
2. **Texto e estrutura (itens 1 e 2):** PDF → DOCX, MD e TXT e DOCX → MD e TXT não perdem texto, e a estrutura chega igual; DOCX → PDF só difere pelos limites do leitor de PDF (abaixo). O corpus achou três bugs, corrigidos: tabulação do DOCX juntando palavras (spec 07), espaços encolhidos pela justificação do PDF e palavra longa invadindo a célula vizinha numa tabela do PDF ("Escritores").
3. **Limites do leitor de PDF, não da conversão:** o derivado em PDF tem o texto inteiro, mas, relido, um número digitado no início do parágrafo vira item de lista (spec 07), e uma URL quebrada entre duas linhas volta com um espaço no ponto da quebra, porque o leitor junta as linhas com espaço.

**Resultado dos pares novos (Linux, 2026-12-21):** os pares 1 a 6, até o commit `f54af92`, rodaram num corpus gerado para a verificação (nenhum documento real do usuário). Cada par ficou conforme o critério, com as ressalvas abaixo; nenhuma falha de item.

- **Corpus:** 8 ODT (os 3 de `tests/fixtures/odt` e 5 gerados pelo LibreOffice a partir de HTML, MD e DOCX, com títulos, listas aninhadas, ênfase, tabela, imagem, link, 60 capítulos e um documento vazio); 23 imagens, 18 e mais 5 de casos extremos (JPEG: com EXIF, GPS e orientação 6, XMP e ICC injetados byte a byte, progressivo, CMYK, cinza, ICC incompleto, 3000 x 2000; PNG: RGBA, paleta, 16 bits, cinza, `pHYs` e `tEXt`, 150 dpi, `iCCP` mais `eXIf` mais `tEXt`, 8 x 8, duas capturas de tela); mais JPEG com ICC de CMYK, JPEG cinza com ICC de RGB, PNG cinza com alfa, JPEG e PNG truncados; 4 XLSX (várias abas, uma oculta, uma de gráfico, datas, porcentagem, moeda, fórmulas, erro, booleano, número de 20 dígitos, `1E+30`, acentos, CJK, vírgula, aspas e quebra de linha na célula); 18 PDFs (os de `tests/fixtures/pdf` e do corpus do S13, um de 30 páginas, um com senha de dono, um com senha de usuário, dois protegidos sem a senha). Os pares rodaram por um executável fora do repositório, só com a API pública do `folio-core`.
- **Ferramentas:** LibreOffice 26.8.3.1, `qpdf` 12.4.2, Poppler 26.11.0 (`pdfinfo`, `pdftotext`, `pdftoppm`, `pdfimages`), ImageMagick 7.1.2-36, libjpeg-turbo 3.2.1 (`djpeg`), Python 3.14 (sem `openpyxl` nem `PIL`; os chunks de PNG e os segmentos de JPEG foram lidos por um leitor próprio, com conferência do CRC). Não havia `exiftool`, `pngcheck` nem `jpeginfo`: o EXIF, o XMP e o ICC foram comparados byte a byte e a densidade pelos chunks, e o item 3 das imagens usou `magick` e `djpeg` sem avisos no `stderr`.

| Par | Item 1 (texto ou pixels) | Item 2 (estrutura ou metadados) | Item 3 (abre sem erro) |
| --- | --- | --- | --- |
| ODT → PDF | passa | passa | passa |
| ODT → MD | passa | passa | passa |
| ODT → TXT | passa | não se aplica (TXT não tem marcação) | passa |
| JPG → PNG | passa | passa | passa |
| PNG → JPG | passa | passa | passa |
| JPG → PDF | passa | passa | passa com ressalva (JPEG truncado) |
| PNG → PDF | passa | passa | passa |
| XLSX → CSV (pasta) | passa | passa | passa |
| PDF → PNG e PDF → JPG (pasta) | passa | passa | passa |

1. **ODT → PDF, MD, TXT:** a sequência de palavras é igual à do `soffice --convert-to txt` do ODT (TXT e MD) e à do PDF que o próprio LibreOffice gera do ODT (`pdftotext -layout`), em todos os ODT. No MD, títulos (`#`, `##`), listas ordenadas e aninhadas, tabela, negrito, itálico, link e imagem (`.assets/`) chegam; o ODT vazio vira MD só com o front matter e TXT e PDF vazios (PDF de uma página). O PDF abre no `qpdf --check`, `pdfinfo`, `pdftotext` e `pdftoppm` sem mensagem, e mostra títulos, listas e ênfase. Diferenças esperadas: o MD acrescenta o front matter, e a URL do link aparece depois do texto no TXT. No `s12-marked` e no `s12-unmarked` a ordem das palavras do PDF só difere da do LibreOffice por onde o marcador de página cai no meio da extração `-raw`; sem os marcadores a sequência é idêntica.
2. **JPG → PNG:** os pixels do PNG são idênticos aos do `djpeg` (diferença 0 em todos os JPEG, inclusive o CMYK, igual ao `magick -colorspace sRGB`). EXIF, XMP e ICC saem byte a byte iguais, a densidade vira `pHYs` por metro (300 dpi vira 11811), e o ICC incompleto, o de CMYK e o de RGB num JPEG cinza ficam de fora, como a spec manda.
3. **PNG → JPG:** qualidade 100, 4:4:4, erro quadrático médio entre 0,2% e 0,4% dos pixels compostos sobre branco (o de 16 bits e o de paleta incluídos). O `eXIf` sai byte a byte igual e o ICC de RGB entra; sem `eXIf`, o EXIF mínimo leva título, autor e `DateTimeOriginal`; cinza e cinza com alfa viram JPEG de um componente; a densidade passa para o JFIF (300 e 150 dpi). Não verificados: PNG cinza com ICC `GRAY` e XMP em `iTXt`, que o corpus não cobriu.
4. **JPG → PDF e PNG → PDF:** o JPEG entra com os mesmos bytes (`pdfimages -all` devolve o arquivo idêntico, até o CMYK e o progressivo), e o PNG entra sem perda: as amostras do fluxo do PDF são iguais às do PNG, em 8 e 16 bits. O tamanho da página sai da densidade (300 dpi em 640 x 480 dá 153,6 x 115,2 pt; 150 dpi em 300 x 150 dá 144 x 72 pt). A orientação 6 do JPEG troca os lados da página (115,2 x 153,6 pt). O JPEG truncado entra como está, como a spec manda, e é a única exceção do item 3: o `qpdf --check` avisa "error decoding stream data", e o `pdfimages -list` e o `pdftotext` não dizem nada.
5. **XLSX → CSV:** uma pasta com um CSV por aba, na ordem da pasta de trabalho, com a aba oculta, sem a aba de gráfico, UTF-8 com BOM e CRLF. Os valores batem, célula a célula, com a exportação do LibreOffice por aba. As diferenças são as que a spec manda: datas em ISO 8601 (`2026-05-01T12:30:00`), porcentagem como número (`0.256`), todos os dígitos (`12345678901234567000`, onde o LibreOffice mostra `1.23456789012346E+019`) e o valor da fórmula. O LibreOffice abre os CSV sem erro e lê o UTF-8 (acentos, CJK, aspas e quebra de linha na célula).
6. **PDF → PNG e PDF → JPG:** em todos os PDFs o número de imagens é o de páginas, com zeros à esquerda (`lo_30pages-01` a `-30`), 300 dpi no `pHYs` e no JFIF, e a mesma ordem: a página `n` de cada imagem é a mais parecida com a página `n` do `pdftoppm -r 300` (30 de 30, 3 de 3). O tamanho é o da página a 300 dpi (A4 sai 2480 x 3507, um pixel a menos que o arredondamento do Poppler). Uma amostra lida a olho (duas colunas) tem o texto legível e igual ao do Poppler. As 172 imagens abrem sem aviso no `magick`, com CRC correto. O PDF com senha de dono abre sem senha, o com senha de usuário converte com ela e os protegidos sem ela falham com `PasswordRequired`, sem pasta.

Observações, sem falha do critério:

- **JPEG truncado → PNG não falha:** o decodificador preenche com cinza uniforme a área que falta e o PNG sai com o tamanho inteiro (3000 x 2000), sem erro. A spec só manda falhar com `ReadFailed` uma imagem que não decodifica; vale decidir se uma varredura cortada deve contar. Reproduz com `head -c 20000 grande.jpg > truncado.jpg` e a conversão JPG → PNG.
- **Não verificados por falta de ferramenta:** `exiftool` (conferido por comparação binária) e `pngcheck` (conferido por CRC e `magick`). O CSV abre no LibreOffice em modo headless, não na interface.

## Erros

Além dos da spec 04 (`InvalidDocument`, `PasswordRequired`, `WrongPassword`) e da 07 (`ReadFailed`):

| Erro | Quando |
|---|---|
| `ConversionUnavailable` | Pedido de uma conversão que não está disponível: fora das 12 da 0.1.0 e dos pares novos já implementados |
| `WriteFailed` | O escritor não conseguiu gerar o destino (ex.: erro de compilação do Typst); o motivo técnico vai para o log |
| `ScannedPdf` | PDF → EPUB de um PDF digitalizado: "Este PDF é digitalizado: as páginas são imagens, sem texto para montar um livro" |
| `DerivativeTooLarge` | PDF → EPUB de um PDF cujo EPUB passaria de 128 MiB descompactado, mesmo com as imagens reduzidas |
| `TooLarge` | O original passa do limite de 128 MiB de leitura (spec 07, "Arquivos grandes"); a conversão nem começa |
| `ConversionCancelled` | O usuário cancelou; a interface mostra só o toast de cancelamento, sem tom de erro |

Um DOCX ou ODT com mais nós de XML que o limite (spec 07, "Arquivos grandes") falha com `ReadFailed`.

Erros de disco (cheio, sem permissão) seguem a spec 01.

## Critérios de aceite

- [x] As 12 conversões que passarem no critério mínimo funcionam pela interface, cada uma com teste de integração no `folio-core`.
- [x] O original tem o mesmo hash antes e depois de qualquer conversão, inclusive das que falham.
- [x] Uma conversão interrompida no meio não deixa arquivo final nem relação no índice.
- [x] Colisão de nome nunca sobrescreve.
- [x] Texto com caracteres especiais do Typst (`#`, `$`, `*`, `_`, `@`, `<`) sai literal no PDF.
- [x] Converter um documento protegido avisa que o derivado não terá senha e só começa depois da confirmação.
- [x] Converter um PDF grande não trava a interface e mostra o progresso.
- [x] Cancelar descarta o temporário: nenhum arquivo final, nenhuma relação, original intacto.
- [x] Duas conversões pedidas em seguida rodam uma depois da outra, sem colisão de nome.
- [x] O derivado nasce no diretório do original e abre no Reader, com o toast de confirmação.
- [x] Imagem remota de um MD não é baixada na conversão; imagem local entra no DOCX e no PDF.
- [x] Converter para MD um documento com imagens grava as imagens em `{nome}.assets/`, o MD as referencia por caminho relativo e o Folio as exibe.
- [x] Se o nome do MD ou da pasta já existir, os dois ganham o mesmo sufixo; uma falha ao publicar o MD não deixa a pasta no workspace.
- [x] Os formatos novos só oferecem os pares da tabela "Pares dos formatos novos", cada um depois de implementado; nenhum par fora dela aparece no menu Converter.
- [x] Um par que gera vários arquivos gera sempre uma pasta, publicada inteira ou não publicada, com os arquivos em ordem e cada um com a relação `converted_to`.
- [x] Os metadados de imagem passam de um formato para o outro pelo mapeamento, com o EXIF e o perfil de cor inteiros quando o destino os guarda.
- [x] Um XLSX com abas ocultas vira uma pasta com um CSV por aba, inclusive as ocultas, com os valores sem perda.
- [x] Um PDF de 30 páginas vira uma pasta com 30 imagens a 300 dpi, em ordem.
- [ ] PDF → EPUB aparece no menu Converter de um PDF, e o EPUB gerado abre no Folio e passa no `epubcheck` sem erro.
- [ ] Um link do PDF para um site abre o mesmo endereço no EPUB, e um link interno leva ao título ou à página de destino.
- [ ] Um PDF digitalizado, com ou sem texto de OCR, é recusado com uma mensagem própria, sem deixar arquivo.
- [ ] Com outline, os capítulos e o sumário do EPUB são os do outline, e cada entrada leva ao seu título; sem outline, saem dos títulos.
- [ ] A lista de páginas do EPUB tem o rótulo impresso de cada página, e número de página, cabeçalho e rodapé repetidos não aparecem no meio do texto.
- [ ] Uma palavra hifenizada no fim da linha volta inteira, e uma palavra que tem hífen o mantém.
- [ ] Um parágrafo e um bloco de código que atravessam a virada de página saem inteiros, com o recuo do código.
- [ ] A chamada de uma nota de rodapé leva à nota, e a nota volta à chamada; sem par, o texto fica onde está.
- [ ] Tabela desenhada sai como tabela, com as mesmas linhas e colunas; a que não dá para montar com segurança, a fórmula em linha própria e o desenho viram imagem, com o texto deles no EPUB.
- [ ] Um caractere sem leitura confiável vira `�`, e o fim da conversão diz quantos são e em que páginas.
- [ ] Todo o texto do PDF chega ao EPUB, na mesma ordem, a não ser cabeçalho e rodapé repetidos.
- [ ] O EPUB gerado respeita os limites que o Folio abre (128 MiB descompactado, 10 MB por imagem), também com um PDF cheio de imagens.
- [ ] Converter o mesmo livro cinco vezes seguidas, inclusive com cancelamento e falha no meio, não aumenta a memória em repouso depois da segunda vez.
- [ ] Cancelar entre capítulos descarta o temporário, sem arquivo final nem relação no índice.
