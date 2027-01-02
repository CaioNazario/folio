# 07 · Reader

O Reader oferece a mesma experiência de leitura para os formatos da 0.1.0: **PDF, TXT, MD e DOCX**. CSV, TSV, XLSX e ODS são tabelas e têm spec própria (spec 12), assim como JPG e PNG (spec 13), EPUB (spec 14), RTF (spec 15) e ODT (spec 16); o palco, os controles, os estados e os atalhos desta spec valem para eles no que não for dito lá. PPTX fica para depois.

Esta spec cobre duas partes: a **exibição** (o que o usuário vê no palco) e os **leitores**, que transformam um arquivo no modelo de documento. Os leitores servem ao Reader, à conversão (spec 08), ao cache de metadados (tabela `document_metadata`, spec 04) e, no futuro, à busca no conteúdo.

## Spikes

Resolver antes de implementar a parte que cada spike bloqueia. O resultado vai para a seção da spec que ele decide e para o "Resultado" do spike.

### S1 · Leitor de PDF: PDFium ou hayro

**Bloqueia:** o leitor de PDF e os metadados de PDF (abaixo) e as conversões a partir de PDF (spec 08).

**Pergunta:** qual biblioteca dá ao leitor de PDF o texto de cada caractere com posição, fonte, tamanho e peso, com qualidade suficiente para deduzir a estrutura?

**Candidatos:**
- `pdfium-render` (PDFium, o motor do Chrome; MIT/Apache): robusto e completo, mas exige embarcar a `libpdfium` por plataforma (~5 MB cada).
- `hayro` (Rust puro; MIT/Apache): sem binário extra e mais simples de distribuir, inclusive no Android. Não está confirmado se expõe texto com posição.

**Como testar:** um corpus de ~10 PDFs reais em `crates/folio-core/tests/fixtures/pdf/`: artigo acadêmico em duas colunas, contrato, relatório com tabelas, slides exportados, PDF gerado pelo Word, PDF gerado pelo LaTeX, PDF com fontes sem mapa Unicode, PDF digitalizado. Para cada biblioteca, extrair caracteres com posição e fonte e comparar:

1. Texto completo e na ordem de leitura (contra o texto copiado de um leitor de PDF)
2. Posição, tamanho e peso da fonte disponíveis por caractere ou trecho
3. Metadados do dicionário Info (título, autor, assunto, palavras-chave, datas, versão)
4. Tempo de extração do corpus
5. Tamanho somado ao app e esforço de empacotar para Linux e Android

**Decisão:** o hayro, se cumprir 1, 2 e 3; senão, o PDFium.

**Resultado:** o hayro cumpre 1, 2 e 3; o leitor de PDF usa `hayro-interpret` 0.9 e `hayro-font` 0.5 (2026-11-16).

O corpus foi gerado, não colhido: 11 PDFs feitos com LibreOffice (contrato, relatório com tabelas, artigo em duas colunas, slides do Impress, o `relatorio.docx` das fixtures exportado, um manual de 301 páginas), Ghostscript (fontes Type1 como as do LaTeX), à mão (as 14 fontes padrão sem embutir; fonte Type3 sem mapa Unicode), ImageMagick (página digitalizada) e qpdf (senha). O programa do spike ficou fora do repositório, porque depende da `libpdfium` baixada. As duas bibliotecas foram comparadas no Linux x86_64, com a `libpdfium` 160.0.8165 do `bblanchon/pdfium-binaries`:

| Critério | hayro | PDFium |
|---|---|---|
| 1. Texto e ordem (palavras e ordem contra o `pdftotext`, página a página) | 100% nos 9 PDFs com texto | 100% |
| 2. Posição e tamanho | Por glifo: a matriz dá origem e tamanho; a largura de avanço dá o fim | Por caractere (`origin`, `loose_bounds`, `scaled_font_size`) |
| 2. Fonte e peso | Por casamento: cada glifo traz a identidade do programa da fonte, e o leitor a casa com as fontes dos recursos da página, carregadas pelo `FontCache` público; o dicionário dá `BaseFont`, `FontWeight`, `Flags` e `ItalicAngle`. Certo em todas as fontes do corpus, inclusive Type1 e padrão | `font_weight` errado: Liberation Serif Bold sai 400, Times-Bold 555 e Times-Roman 580, fonte padrão 0; não marca itálico em Type1 |
| 3. Metadados | Info inteiro e versão do cabeçalho; os textos vêm em bytes (o leitor decodifica UTF-16BE com BOM e PDFDocEncoding), as datas já estruturadas | Info como texto, datas como texto `D:...` |
| 4. Tempo (manual de 301 páginas, 1,37 milhão de caracteres) | 0,6 a 0,8 s | 1,4 a 2,3 s; procura fontes do sistema para as fontes padrão |
| 5. Tamanho e empacotamento | +4,5 MB no binário (LTO, com as fontes padrão e CMaps embutidas); Rust puro, compila para Android pelo cargo | `libpdfium.so` de 8,3 MB (Linux x86_64) e 6,8 MB (Android arm64), uma por plataforma, carregada em tempo de execução |

Os dois casos em que nenhuma biblioteca extrai texto são os esperados: a página digitalizada não tem caracteres, e a fonte Type3 sem mapa Unicode não tem texto recuperável (o hayro devolve "sem Unicode"; o PDFium devolve o código do caractere como se fosse a letra).

Senha, nas duas bibliotecas: RC4 de 40 e 128 bits e AES de 128 e 256 bits abrem com a senha certa; sem ela ou com a errada, o hayro dá `PasswordProtected`, sem distinguir os dois casos. Um PDF com só senha de dono abre sem senha, mas recusa uma senha errada.

Robustez: 84 PDFs do corpus truncados ou com bytes trocados ao acaso. Nenhum pânico nem travamento; o hayro leu 62 e o PDFium 51.

Riscos que o corpus gerado não cobre e que os testes do leitor devem cobrir com PDFs reais: PDF do Word e do pdflatex (fonte Type1 com `FontFile`), texto em CJK, e fontes declaradas nos recursos de um Form XObject em vez dos da página (o casamento precisa descer nos recursos dos XObjects).

### S2 · pdf.js no WebKitGTK e no WebView do Android

**Bloqueia:** a exibição de PDF (abaixo).

**Pergunta:** o `pdfjs-dist` atual roda no WebKitGTK do Linux e no WebView do Android, com o worker carregado dentro do Tauri?

**Como testar:** abrir os PDFs do corpus do S1 no app (`npm run tauri dev`), com o worker do pdf.js empacotado pelo Vite. Conferir renderização, seleção de texto, zoom e uso de memória num PDF de 300 páginas. Medir também um PDF de 200 MB entregue pela ponte (`tauri::ipc::Response`): memória e tempo até a primeira página. Se não aguentar, o pdf.js passa a ler por faixas de bytes, servidas por um protocolo próprio do app pelo id do documento (nunca o protocolo de assets, que expõe o filesystem). Confirmar a CSP da seção "Segurança do webview".

**Resultado:** resolvido no Linux, com o `pdfjs-dist` 6.5 e o `PDFViewer` do próprio pdf.js. No Android, um primeiro teste (29/11/2026, Redmi 12, build de debug) abriu um PDF de uma página com página e zoom; falta o corpus e a medição no build de release. Medido no build de release, com o worker empacotado pelo Vite:

| PDF | Tamanho | Bytes pela ponte | Primeira página |
|---|---|---|---|
| Manual de 301 páginas | 0,6 MB | 4 ms | 145 ms |
| Relatório de 2 páginas | 0,1 MB | 2 ms | 167 ms |
| Imagens em JPEG 2000, sem WebAssembly | 0,1 MB | 2 ms | 350 ms |
| Grande, 20 páginas | 190 MB | 3,9 s | 4,7 s |

- Renderização, seleção de texto, zoom e o pedido de senha (`onPassword`) funcionam no WebKitGTK.
- O PDF de 190 MB pela ponte inteira levou o pico de memória a 764 MB no processo do webview e a 409 MB no do app. É aceitável: a leitura por faixas de bytes não entra agora e volta só se um caso real pedir.
- **Sem WebAssembly:** a CSP sem `'wasm-unsafe-eval'` bloqueia o WebAssembly, e o pdf.js cai nos decodificadores em JavaScript (`*_nowasm_fallback.js`), servidos junto com os outros recursos dele (cmaps, fontes padrão). Um PDF com imagens em JPEG 2000 renderiza igual.
- **Worker sem `blob:`:** o worker vem de um arquivo do app (`pdf.worker.min.mjs?url` no Vite), e `worker-src 'self'` basta.

### S4 · Fidelidade do docx-preview

**Bloqueia:** a exibição de DOCX (abaixo).

**Pergunta:** o `docx-preview` exibe DOCX reais com fidelidade de layout razoável, e como contar páginas?

**Como testar:** corpus de ~10 DOCX reais (trabalho acadêmico com sumário, contrato, documento com tabelas e imagens, documento do Google Docs exportado). Comparar com o LibreOffice: texto, estilos, tabelas, imagens, cabeçalho e rodapé. Verificar o que a opção de quebra de página produz como contagem de páginas.

**Resultado:** resolvido no Linux, com o `docx-preview` 0.4.1; o Android fica para quando a plataforma entrar no roadmap. O corpus teve 12 DOCX: 9 exportados do Google Docs (os documentos do dia a dia do mantenedor) e 3 públicos salvos pelo Word (dois trabalhos acadêmicos com sumário, da UFU, e um contrato do DNIT). Cada um foi comparado com o PDF que o LibreOffice gera dele.

- **Fidelidade:** texto, estilos, listas, tabelas, sumário, cabeçalho, rodapé e fontes embutidas saem equivalentes ao LibreOffice. Todos abrem em menos de 1 segundo (o maior, de 6,3 MB, em 0,6 s), sem nenhum bloqueio da CSP.
- **Problemas achados, todos corrigidos no protótipo:**
  - **Imagem flutuante sumia:** o preflight do Tailwind limita `img` a `max-width: 100%`, e o `docx-preview` põe a imagem flutuante numa caixa de 0×0. Dentro do DOCX, as imagens ficam sem esse limite.
  - **Imagem ancorada à página ou à margem saía fora do lugar** (capa de página inteira, fundo de cabeçalho): o `docx-preview` a posiciona pelo parágrafo. Um patch no `docx-preview` (`patch-package`) passa a posicioná-la na página, respeita o alinhamento ao centro e põe atrás do texto a que é `behindDoc`; cada página isola o próprio empilhamento.
  - **EMF não aparece** (formato do Windows que nenhum webview desenha): um EMF que só embrulha um bitmap (um único registro `EMR_STRETCHDIBITS`, caso do brasão do contrato) vira BMP no frontend, lido do `blob:` que o `docx-preview` criou. No WebKitGTK, ler esse `blob:` passa pela CSP atual; no Android, conferir.
- **Páginas:** o `docx-preview` não diagrama. Ele quebra nas quebras explícitas e, com `ignoreLastRenderedPageBreak: false`, nas marcas que o Word grava ao salvar (`w:lastRenderedPageBreak`). Uma marca logo depois de outra quebra abre uma página vazia; as páginas sem texto nem imagem são removidas depois da renderização.

| DOCX | Word | LibreOffice | `docx-preview` |
|---|---|---|---|
| Trabalho acadêmico (Word) | 36 | 37 | 35 |
| Monografia (Word) | 31 | 31 | 27 |
| Contrato (Word) | 10 | 10 | 9 |
| Regulamento (Google Docs, 2 quebras explícitas) | — | 12 | 3 |
| Especificação técnica (Google Docs, sem quebras) | — | 17 | 1 |

Um DOCX salvo pelo Word chega perto do total; a diferença vem de páginas para as quais o Word não gravou marca (26 marcas para 31 páginas, na monografia) e de marcas dentro de tabela, que o `docx-preview` não procura (uma, no contrato). Um DOCX do Google Docs não tem marcas: sem quebra explícita, o documento é uma página só, longa.

## Arquitetura

```text
                  ┌─ bytes / texto / HTML ─▶ exibição no webview (React)
arquivo ─▶ core ──┤
                  └─ leitor ─▶ modelo de documento ─▶ conversão, metadados, busca
```

- **A exibição acontece no webview.** Cada formato tem um componente de exibição em React, atrás de uma interface comum (página atual, total, zoom, navegação). O core não renderiza páginas: ele entrega ao frontend o conteúdo de que cada exibição precisa.
- **Os leitores rodam no `folio-core`**, em Rust, e produzem o modelo de documento.
- O frontend nunca lê arquivos diretamente: pede o conteúdo por command, pelo id estável do documento (spec 04).

## Exibição

| Formato | Engine | O core entrega | Páginas |
|---|---|---|---|
| PDF | `pdfjs-dist` (pdf.js) | Bytes do arquivo | Exatas, do próprio PDF |
| DOCX | `docx-preview` | Bytes do arquivo (decifrados em memória, se protegido) | Aproximadas: as quebras explícitas e as marcas de página que o Word grava ao salvar, sem páginas vazias (o `docx-preview` não diagrama páginas; S4) |
| MD | `comrak` → HTML, sanitizado com `ammonia` | HTML pronto e o front matter separado | Rolagem contínua |
| TXT | Própria (texto com `white-space: pre-wrap`) | Texto decodificado (ver o leitor de TXT) | Rolagem contínua |
| RTF | Leitor próprio → modelo de documento → HTML, sanitizado com `ammonia` (spec 15) | HTML pronto, como o MD | Rolagem contínua |
| ODT | Leitor próprio → Typst → pdf.js (spec 16) | PDF de exibição em memória | Páginas compostas pelo Typst |

- **Bytes pela ponte:** PDF, DOCX e a representação paginada do ODT chegam como binário puro (`tauri::ipc::Response`), sem JSON nem base64.
- **Markdown seguro:** o `comrak` roda sem HTML embutido (`render.unsafe = false`) e a saída passa pelo `ammonia`. Um `.md` nunca executa script no app.
- **Documento protegido por senha** (spec 04): o PDF pede a senha pelo `onPassword` do pdf.js; o DOCX pede a senha no frontend, e o core decifra com `office-crypto` antes de entregar os bytes. A senha vai junto no command e nunca é guardada; o conteúdo decifrado nunca vai para o disco.
- **Front matter:** só em YAML, entre linhas `---` no início do arquivo. É separado do corpo e não aparece como texto: os campos vão para os metadados (spec 04) e aparecem em Informações. Um bloco entre `+++` (TOML) não é reconhecido e aparece como texto comum.
- **Controles** (aparência em `Design/specs/05-document-view.md`): zoom, página atual e total, navegação entre páginas e tela cheia. Em MD, TXT e RTF, que rolam continuamente, só há o zoom. Zoom de 50% a 300%, em passos de 10%, igual para todos os documentos durante a sessão.
- **Posição:** o documento abre onde o usuário parou (página no PDF, no DOCX e no ODT, fração da rolagem no MD, no TXT e no RTF), e a exibição informa a posição ao sair (spec 06).

### PDF

- **Rolagem contínua:** o `PDFViewer` do pdf.js mostra as páginas uma abaixo da outra e só renderiza as que estão perto da tela. A página atual é a que o pdf.js considera visível; o cabeçalho mostra "N de T".
- **Zoom:** 100% é a página atual ocupando a largura do palco, e o zoom multiplica a partir daí. No fullscreen, 100% é a página inteira cabendo no palco (`Design/specs/14-fullscreen.md`). O ajuste é recalculado quando o palco muda de tamanho (janela, rotação, fullscreen).
- **Teclas de página:** próxima, anterior, primeira e última página (ver "Atalhos de teclado").
- **Posição:** a página atual é salva como `Page`. Ao reabrir, o documento vai para ela; se o PDF agora tem menos páginas, vai para a última.
- **Senha:** o pdf.js pede pelo `onPassword`, e o palco mostra o estado Senha. A senha vai direto para o pdf.js, nunca para o core.
- **Links:** destinos internos (sumário, referências) o pdf.js resolve sozinho, indo à página. Os outros vão para o `follow_link`, como no MD.
- **Falha:** se o pdf.js não consegue abrir o documento, o palco mostra Falha ao exibir, e o erro vai para o console.
- **Recursos do pdf.js:** o worker é empacotado pelo Vite (`pdf.worker.min.mjs?url`). Os cmaps, as fontes padrão, os perfis ICC e os decodificadores em JavaScript (`*_nowasm_fallback.js`) são copiados do `pdfjs-dist` para `pdfjs/` no build, pelo `vite-plugin-static-copy`, e nunca versionados. O pdf.js roda com `useWasm: false`: os `.wasm` não são copiados (S2).

### DOCX

- **Páginas em rolagem contínua:** o `docx-preview` (`breakPages`, `ignoreLastRenderedPageBreak: false`, sem comentários) monta uma página por trecho entre quebras: as explícitas, as de seção, a "quebra de página antes" e as marcas que o Word grava ao salvar. As páginas sem texto nem imagem são removidas depois da renderização (S4). A página atual é a que ocupa o terço de cima do palco; o cabeçalho mostra "N de T". A página pedida (campo, teclas de página ou posição salva) é a informada até a pessoa rolar, mesmo que, por ser baixa, ela não chegue a esse terço.
- **Zoom, teclas de página e posição:** como no PDF. 100% é a página ocupando a largura do palco, pela largura que o próprio DOCX declara; no fullscreen, a página inteira (`Design/specs/14-fullscreen.md`). O zoom e o redimensionamento da janela mantêm o ponto lido dentro da página.
- **Aparência:** as páginas ficam uma abaixo da outra, com o fundo `--paper` e a sombra da página (`Design/specs/05-document-view.md`, 5.5). Dentro do DOCX as imagens não têm `max-width` (o preflight do Tailwind encolheria a zero as flutuantes), e cada página isola o próprio empilhamento.
- **Imagem ancorada à página ou à margem:** posicionada na página, não no parágrafo, com o alinhamento ao centro e o `behindDoc` respeitados. Vem de um patch no `docx-preview` (`patches/`, aplicado pelo `patch-package` no `postinstall`); ao atualizar o `docx-preview`, refazer o patch ou conferir se ele ainda é preciso.
- **Imagem que o webview não desenha:** um EMF que só embrulha um bitmap (um registro `EMR_STRETCHDIBITS`, sem outros desenhos) vira BMP. O resto (EMF vetorial, WMF) vira o espaço reservado de imagem `unsupported`, com o texto alternativo, como no MD.
- **Senha:** o core recusa os bytes com `PasswordRequired`, e o palco mostra o estado Senha. A senha volta no `get_document_bytes`; com a errada, o core responde `WrongPassword` e o erro aparece no campo. A senha vive só no estado do documento aberto: trocar de documento a descarta.
- **Links:** `#marcador` (sumário, referências cruzadas) rola até o marcador no próprio documento. Os outros vão para o `follow_link`, como no MD.
- **Criptografia do DOCX protegido:** quando o stream `EncryptionInfo` do contêiner cifrado passa de 16 KiB, o core recusa o arquivo como documento inválido (`ReadFailed`) antes de decifrar. Um real tem poucos KB. O limite existe porque o `office-crypto` lê esse XML com um `quick-xml` antigo, sujeito a tempo quadrático e alocação sem limite (RUSTSEC-2026-0194 e 0195): com ele, um DOCX protegido malicioso nunca chega a esse parser.
- **Aninhamento do XML:** uma parte do pacote com elementos aninhados além de 256 níveis é recusada como documento inválido (`ReadFailed`), no leitor do core. Um documento real não passa de algumas dezenas; sem o limite, um XML malicioso aninhado em centenas de milhares de níveis estoura a pilha e derruba o app, sem como conter.
- **Nós do XML na leitura em segundo plano:** nos metadados do DOCX, do ODT e das planilhas, uma parte lida como árvore tem no máximo 1.000.000 de nós (elementos, atributos e textos), o mesmo limite do pacote EPUB (spec 14). Acima dele, `ReadFailed` (no ODT, o corpo só deixa de ser contado: spec 16). O `word/document.xml` do DOCX fica fora do limite, porque dele só saem as quebras de página, contadas em sequência, sem árvore, e uma tag dele com mais nós que o limite é recusada. Os limites de abrir e converter estão em "Arquivos grandes".
- **Falha:** se o `docx-preview` não consegue renderizar, o palco mostra Falha ao exibir, e o erro vai para o console.
- **Memória:** o `docx-preview` serve as imagens, as fontes embutidas e os marcadores de lista como URLs `blob:` e nunca as revoga; cada uma prende os bytes no WebKit enquanto o app estiver aberto (+11 a 19 MB por abertura de um DOCX de 6,6 MB). Ao fechar o documento, o frontend revoga todas as URLs `blob:` da página; se a renderização terminar depois do fechamento, revoga as que vieram depois. A imagem trocada pelo BMP ou pelo espaço reservado tem a URL revogada na troca.

### Arquivos grandes

- **MD e TXT acima de 10 MB:** o core lê só os primeiros 10 MB, corta no fim da última linha completa e avisa que cortou. O palco mostra "Arquivo grande: mostrando os primeiros 10 MB". Um caractere UTF-8 partido pelo corte é descartado, sem fazer o texto cair no Windows-1252; uma linha única maior que o limite é cortada no último caractere inteiro. A conversão e os metadados continuam usando o arquivo inteiro.
- **PDF e DOCX:** entregues inteiros, até 128 MiB (`MAX_DOCUMENT_BYTES`, o mesmo no desktop e no Android). Acima disso o core recusa o arquivo com `TooLarge`: confere o tamanho no disco antes de ler e, se o arquivo crescer durante a leitura, para no primeiro byte além do limite. O mesmo limite vale para tudo que o core lê inteiro para a memória: o Reader, a pré-visualização da Entrada (spec 09) e a conversão (spec 08). O S2 abriu um PDF de 190 MB em menos de 5 segundos, mas os bytes passam pela ponte e ganham uma cópia no WebView: o limite protege o app de um arquivo que só existe para esgotar a memória.
- **DOCX descompactado:** a soma das partes do pacote depois de descompactadas também não passa de 128 MiB. Um DOCX pequeno que descompacta além disso (ZIP-bomba) é tratado como documento inválido (`ReadFailed`), conferido no core antes de entregar os bytes ao `docx-preview`, que os descompactaria sem limite no WebView, e também ao ler o pacote.
- **Nós do XML ao abrir e converter:** ao abrir um ODT e ao converter um DOCX ou ODT, as partes lidas como árvore também têm o limite de 1.000.000 de nós (no DOCX: `styles.xml`, os `.rels` e `docProps/*.xml`; no ODT: `content.xml`, `styles.xml` e `meta.xml`), conferido no parser, antes de a árvore existir. Na conversão, duas partes têm até 2.400.000 nós cada: o `word/document.xml`, que um livro longo faz crescer, e o `word/numbering.xml`, em que o Word acumula definições de lista em documentos antigos. O número foi escolhido para um pico de cerca de 1 GB: medido em release no corpo, a pior forma (cadeias de elementos com um filho, mais texto) chega a 945 MiB, e a 975 MiB com o `numbering.xml` e o `docProps/core.xml` também nos limites deles. Um DOCX de 1.009 páginas gerado pelo LibreOffice tem 418.686 nós. Acima do limite, `ReadFailed`. Abrir um DOCX no leitor não passa por essa leitura (o `docx-preview` recebe os bytes).

### Links

Clicar num link dentro do documento (MD, DOCX ou PDF) nunca navega o webview. O frontend intercepta o clique e pergunta ao core o que o link é; a decisão fica no core:

| Link | O que acontece |
|---|---|
| `http:`, `https:`, `mailto:` | **Sempre pergunta:** um diálogo mostra o endereço completo, com "Abrir" e "Cancelar". Só depois de "Abrir" vai para o navegador ou o app de e-mail do sistema, pelo `open_url` do `plugin-opener` chamado no Rust |
| Relativo, para um documento do workspace (`[ver](../Notas.md)`) | Abre esse documento no Folio |
| Relativo, para outro arquivo do workspace ou para fora dele | Nada abre; toast "Este link aponta para um arquivo que o Folio não abre" |
| `#âncora` | Rola até o ponto, no MD; vai à página de destino, no PDF; rola até o marcador, no DOCX |
| Qualquer outro esquema (`file:`, `javascript:`...) | Ignorado |

O caminho relativo é resolvido a partir do diretório do documento e precisa continuar dentro do workspace (nunca em `.folio/`); os escapes `%` são decodificados, e o fragmento e a query depois do arquivo (`Notas.md#secao`) são ignorados. O documento de destino precisa estar no índice e no disco. O command é `follow_link`: o core resolve o link e responde com um `LinkTarget` com tag `kind`: `External`, `Document`, `Unsupported`, `Anchor` ou `Ignored`. O `follow_link` **não abre nada**: um `External` volta para o frontend, que chama `open_external_link` com o mesmo id, o mesmo link e os textos da pergunta no idioma ativo. O core resolve de novo, e só um `External` segue: o Rust pergunta ao usuário num diálogo nativo e, se ele confirma, abre o endereço, porque o webview não tem acesso ao `plugin-opener` (spec 10).

**Validação, também para links externos:** o id do documento precisa existir no índice mesmo para `http`, `https` e `mailto` (um id desconhecido é `DocumentNotFound`), e um endereço com mais de 4096 bytes (`MAX_EXTERNAL_URL_BYTES`) é `Ignored`. Isso limita o que um script no WebView consegue mandar para fora, e a pergunta é a barreira: ela vive fora do WebView, então nenhum script a responde.

**Diálogo "Abrir link externo?":** o diálogo nativo do sistema (`tauri-plugin-dialog`, chamado no Rust), não um Dialog do WebView, porque um script no WebView conseguiria responder a um diálogo do próprio WebView. O frontend manda os textos no idioma ativo (`ExternalLinkPrompt`: título, texto, "Abrir" e "Cancelar"); o Rust monta a mensagem com o texto, o host e o endereço completo, que ele mesmo resolveu, de modo que um script pode mudar as palavras, mas não o endereço mostrado. O host é o que decide para onde o link vai (`external_link_host`, no core): em minúsculas, o que vem depois de `usuario@` e, num domínio internacional, em punycode (`xn--...`), para que um domínio com letras parecidas não se passe por outro; num `mailto:`, o domínio do endereço. Cancelar, `Esc` e fechar o diálogo não abrem nada. Não há "sempre permitir este site". A aparência é a do sistema (GTK no Linux, AlertDialog no Android).

**Âncoras no MD:** cada título do HTML sai com `id="folio-h-<âncora>"`, gerado do texto do título pelo comrak (minúsculas, espaços viram `-`, pontuação sai; um título repetido ganha `-1`, `-2`...), sem link de âncora ao lado. O prefixo impede que um título tome um id do próprio app. O `Anchor` traz o fragmento com os escapes `%` decodificados e sem o prefixo; o frontend rola até o elemento `folio-h-` + fragmento.

### Imagens no Markdown

O HTML de um `.md` nunca carrega imagem por conta própria. Depois do `ammonia`, o core reescreve cada `<img>`:

| Origem da imagem | Resultado |
|---|---|
| Arquivo dentro do workspace, relativo ao documento | Embutido no HTML como `data:` (PNG, JPEG, GIF, WebP ou SVG, confirmados por assinatura) |
| Arquivo fora do workspace, inexistente ou de outro tipo | Espaço reservado com o texto alternativo |
| Remota (`https://...`) | **Não é baixada:** espaço reservado com o texto alternativo e o endereço como link. O Folio é offline-first, e uma imagem remota avisaria um terceiro de que o documento foi aberto |

Limite de 10 MB por imagem e 50 MB por documento; o que passar vira espaço reservado. O tamanho é conferido antes da leitura: um arquivo grande demais nunca é lido. SVG só entra como `<img>`, onde não executa script. A reescrita vem depois do `ammonia`, que remove qualquer `data:` vindo do próprio documento: só sobrevive o que o core gerou. Para isso, antes de gerar o HTML, o core troca o endereço de cada imagem por um marcador `folio-image:N`, que o `ammonia` deixa passar, e depois troca cada marcador pelo resultado.

**Espaço reservado:** `<span data-folio-image="motivo">texto alternativo</span>`, com o motivo `remote`, `missing`, `outside`, `unsupported` (esquema que não é `http(s)`, ou conteúdo que não é imagem reconhecida) ou `too-large`. A imagem remota também leva o endereço como link. O core não escreve texto de interface no HTML: o frontend rotula e estiliza o espaço reservado pelo motivo.

### Estados do palco

O palco tem um estado para cada situação, todos com os tokens e componentes de `Design/specs/06-components.md` e textos do i18n:

| Estado | Quando | O que mostra |
|---|---|---|
| Carregando | O conteúdo ainda não chegou | Nada nos primeiros 300 ms (para não piscar); depois, "Abrindo…" |
| Senha | Documento protegido (spec 04) | Campo de senha e "Abrir" no próprio palco; senha errada mostra o erro no campo |
| Inválido | Documento inválido (spec 04) | O motivo ("Este arquivo não é um PDF válido") e "Mostrar na pasta" |
| Não encontrado | O arquivo sumiu do disco | "Este documento não está mais no disco"; a árvore é reconciliada (spec 05) |
| Falha ao exibir | Passou na assinatura, mas o leitor ou a engine falhou (arquivo corrompido por dentro) | "Não foi possível exibir este documento", com "Tentar de novo" e "Mostrar na pasta". O detalhe técnico vai para o log |
| Vazio | MD, TXT, RTF ou ODT sem conteúdo | "Documento vazio" |
| DRM | EPUB protegido por DRM (spec 14) | "Este livro está protegido por DRM e não pode ser aberto pelo Folio" e "Mostrar na pasta" |
| Proteção não suportada | ODS protegido por senha (spec 12) | "Este arquivo está protegido por senha num formato que o Folio ainda não abre" e "Mostrar na pasta" |

### Informações

O menu Mais tem o item **Informações** (`Design/specs/05-document-view.md`), que abre uma janela com tudo o que o Folio sabe do documento, num único command:

- **Arquivo:** nome, local (caminho relativo), formato, tamanho, criado e modificado.
- **Documento:** os metadados do formato (spec 04): título, autor, assunto, palavras-chave, datas internas, páginas e os campos de `extra`. Extraídos na hora se o cache estiver velho. Em documento protegido, "Protegido por senha: metadados não extraídos". Se o conteúdo não pôde ser lido (um PDF truncado, um DOCX com o XML quebrado), "Não foi possível ler os metadados", e o resto do diálogo aparece normalmente.
- **Conversão:** de qual documento ele veio (formato e data) e quais derivados tem, cada um com o aviso de desatualizado, se houver (spec 04). Clicar num deles abre o documento.

O command é `get_properties` e devolve um `DocumentProperties`: o `Document` (arquivo), o `location` (projeto e pastas), o `metadata` e as ligações de conversão (`convertedFrom`, `derivatives`). `metadata` vem vazio quando nada foi extraído: documento protegido, inválido ou com conteúdo ilegível (o leitor falha com `ReadFailed`, que o command não propaga: o motivo vai para o log); o frontend escolhe a mensagem por `protected` e `valid`, e um documento válido e sem proteção sem metadados é o de conteúdo ilegível. A aparência, os textos e o caso de falha do command estão em `Design/specs/05-document-view.md`, 5.6.

### Atalhos de teclado

Valem com a visualização de documento aberta e o foco fora de campos de texto:

| Tecla | Ação |
|---|---|
| `Page Down`, `→` / `Page Up`, `←` | Próxima / página anterior (PDF, DOCX e ODT) ou rolagem de uma tela (MD, TXT) |
| `Home` / `End` | Primeira / última página, ou início / fim |
| `Ctrl` `+` / `Ctrl` `-` / `Ctrl` `0` | Mais zoom / menos zoom / 100% |
| `F11` | Liga e desliga o fullscreen (`Design/specs/14-fullscreen.md`) |
| `Ctrl` `B` | No fullscreen, abre e fecha a gaveta |
| `Esc` | Fecha o menu aberto; sem menu, fecha a gaveta; sem gaveta, sai do fullscreen |

### Fora da 0.1.0

- **Procurar no documento** (`Ctrl+F`): fica para depois, junto com a busca no conteúdo.

### Segurança do webview

A CSP do app fica em `app.security.csp` no `tauri.conf.json`:

```text
default-src 'self';
script-src 'self';
style-src 'self' 'unsafe-inline';
img-src 'self' data: blob:;
font-src 'self' data: blob:;
worker-src 'self';
connect-src 'self' ipc: http://ipc.localhost;
object-src 'none'; frame-src 'none'; base-uri 'none'; form-action 'none'
```

- Nenhuma origem de rede: o webview não carrega nada de fora, nem por engano de um documento.
- Sem `'wasm-unsafe-eval'`: o pdf.js usa os decodificadores em JavaScript (S2).
- **Em desenvolvimento** (`app.security.devCsp`): a mesma lista, com `ws://localhost:1420` e `ws://localhost:1421` a mais no `connect-src`, para o recarregamento do Vite. O build de release usa só a `csp`.
- `style-src 'unsafe-inline'`: o `docx-preview` injeta os estilos do documento.
- `blob:`: imagens e fontes do `docx-preview`. O worker do pdf.js é um arquivo do app (`worker-src 'self'`).
- **A CSP é travada por teste:** `src-tauri/tests/csp.rs` lê o `tauri.conf.json` e compara cada diretiva da `csp` e da `devCsp` com a lista exata acima. Afrouxar uma (por exemplo, acrescentar `'unsafe-eval'` ou uma origem de rede) ou acrescentar uma diretiva quebra o teste, então a mudança passa a ser consciente e revisada: quem a faz atualiza esta seção e o teste juntos.
- **O webview nunca navega para fora do app:** um plugin do Tauri (`src-tauri/src/navigation.rs`) recusa, no Rust, toda navegação cujo endereço não seja o do próprio app (`tauri://localhost`, `http(s)://tauri.localhost` no Windows e no Android e, só em build de debug, o servidor do Vite em `http://localhost:1420`). Vale para qualquer origem do clique, inclusive o que escapar do `preventDefault` de um display (botão do meio, um display futuro). O app também não abre janelas novas: não há handler de `window.open`, e o WebKitGTK não cria a janela sem ele.
- **DOCX sanitizado no frontend:** o `docx-preview` monta o HTML sem sanitizador, então `features/document/docx/sanitizeRendered.ts` limpa a árvore logo depois do `renderAsync`, antes de o `docxEngine` entregá-la (o que `docxEngine` faz com ela, como medir páginas e consertar imagens, já usa a árvore limpa). Remove os elementos `script`, `iframe`, `frame`, `frameset`, `object`, `embed`, `applet`, `form`, `base`, `meta` e `link`; todo atributo `on*`; os atributos de endereço (`href`, `xlink:href`, `src`, `action`, `formaction`, `background`, `poster`) cujo esquema não seja `http`, `https`, `mailto` ou nenhum (relativo ou `#âncora`), com `blob:` e `data:image/` aceitos só em `src`; e, nos estilos (`<style>` e atributo `style`), os `@import` e os `url(...)` que não sejam `blob:` ou `data:`. O esquema é lido depois de tirar espaços e caracteres de controle, que o navegador ignora (`java\nscript:`). A CSP continua valendo por baixo: a limpeza é a segunda barreira.
- **Endurecimento pendente (não feito):** o contêiner do documento com `contain: paste` e `isolation: isolate`, para um CSS do DOCX não redesenhar a interface (prompt falso). Pede validação visual com o corpus do S4.

O S2 tirou da lista o `'wasm-unsafe-eval'` e o `blob:` do worker. O S4 rodou com a lista acima sem nenhum bloqueio, e o `docx-preview` usa o resto: estilos em `<style>` (`'unsafe-inline'`), imagens e fontes embutidas em `blob:`.

## Modelo de documento

Representação neutra de um documento, no `folio-core`. Os leitores produzem o modelo; os escritores da spec 08 o consomem.

```text
Documento { metadados, blocos: [Bloco], tipografia }

Tipografia { corpo: Face, titulos: [Face] }        ← um rosto por nível de título, do 1 em diante
Face { familia?, tamanho? (meios-pontos), negrito, italico }

Bloco:  Titulo { nivel 1–6, conteudo: [Inline] }
        Paragrafo { conteudo: [Inline] }
        Lista { ordenada, itens: [[Bloco]] }        ← itens podem ter listas aninhadas
        Citacao { blocos: [Bloco] }
        Codigo { linguagem?, texto }
        Tabela { linhas: [[celula: [Inline]]] }     ← simples: sem células mescladas
        Imagem { bytes, mime, texto_alternativo }
        Separador
        QuebraDePagina

Inline: Texto | Negrito [Inline] | Italico [Inline] | CodigoInline | Link { destino, [Inline] } | QuebraDeLinha
```

**Fica de fora do modelo na 0.1.0:** notas de rodapé, cabeçalho e rodapé de página, colunas, cores, fontes e tamanhos de cada trecho, comentários e revisões, campos (sumário, numeração automática). Numa conversão, o texto desses elementos é preservado quando possível como parágrafo comum; a formatação se perde. A tipografia é do documento inteiro, não por trecho: a fonte e o tamanho do corpo e de cada nível de título. Só o leitor de PDF a preenche; os outros a deixam vazia.

## Leitores

| Formato | Base | O que é nosso | O que reconhece na 0.1.0 |
|---|---|---|---|
| TXT | — | Decodificar com `encoding_rs`: pela marca de início (BOM) quando existe (UTF-8, UTF-16 LE ou BE), senão UTF-8, com fallback para Windows-1252. Separar parágrafos por linha em branco (ou só com espaços); uma quebra simples vira quebra de linha dentro do parágrafo, e `\r\n` conta como `\n` | Parágrafos |
| MD | `comrak` (árvore do Markdown, com tabelas, tachado, listas de tarefas e front matter com delimitador `---`) + `saphyr` (YAML 1.2 em Rust puro, sem `unsafe`; o `serde_yaml` está descontinuado) | Traduzir a árvore do comrak para o modelo. Tachado vira texto comum, item de tarefa vira item de lista, quebra suave vira espaço. Tags HTML inline são descartadas e o texto entre elas fica; um bloco HTML inteiro é descartado. O leitor não toca no disco: quem o chama resolve cada endereço de imagem, com as regras de "Imagens no Markdown". Imagem encontrada vira bloco de imagem (um parágrafo com texto em volta dela se divide em dois); imagem remota vira link com o texto alternativo, sem ser baixada; o resto (ausente, fora do workspace, grande demais, imagem dentro de título, célula ou ênfase) vira o texto alternativo | Tudo do modelo |
| DOCX | `zip` + `quick-xml` | Ler `document.xml`, `styles.xml`, `numbering.xml`, as relações de `document.xml` e `docProps/core.xml` e traduzir. O estilo vale pelo nome (`w:name`), não pelo id, que o Word traduz (`Ttulo1`): "heading N" vira título, "Quote" e "Intense Quote" viram citação (parágrafos seguidos numa só). Numeração vira lista, ordenada a menos que o formato do nível seja `bullet` ou `none`, aninhada pelo nível (`w:ilvl`). Negrito e itálico (desligados por `w:val` `0`, `false` ou `off`) viram ênfase, e runs vizinhos com a mesma ênfase se juntam. `w:hyperlink` vira link para o alvo da relação ou para `#âncora`. `w:br` de página vira quebra de página; o resto de `w:br`, quebra de linha. Tabulação (`w:tab` no run) vira um espaço: o modelo não tem paradas de tabulação, e sem o espaço as palavras dos dois lados se juntariam. Parágrafo com "quebra de página antes" (`w:pageBreakBefore`, no parágrafo ou no estilo, herdado por `w:basedOn`; o do parágrafo vale sobre o do estilo, e `w:val` `0`, `false` ou `off` desliga) começa com uma quebra de página, menos no início do documento e logo depois de outra quebra. Imagem embutida (PNG, JPEG, GIF, WebP ou SVG, pela assinatura) vira bloco de imagem no ponto em que aparece, com o `descr` como texto alternativo; imagem vinculada ou de outro tipo (EMF, WMF) é ignorada. Célula de tabela junta os parágrafos com quebra de linha. Parágrafo vazio é descartado; documento sem `w:body` é vazio | Tudo do modelo, menos código e separador, que não têm equivalente no DOCX |
| PDF | `hayro-interpret` (interpreta a página e entrega cada glifo com Unicode e posição) + `hayro-font` (fonte de cada glifo, pelo casamento descrito no S1) | **A dedução da estrutura**, na ordem do conteúdo, sem reordenar pela geometria (um processador de texto desenha uma coluna depois da outra). Glifo sem Unicode é descartado. Um espaço sobre o qual a letra seguinte é escrita também: ele não ocupa lugar na página, e alguns PDFs o deixam no meio da palavra (só vale quando a fonte dá largura ao espaço). Uma linha toda fora da área visível da página (a CropBox) também não é lida, nem uma imagem toda fora dela: são marcas da gráfica, que nenhum leitor de PDF mostra. Uma linha que aparece em parte fica inteira. Texto contornado que repete, na mesma posição, o que acabou de ser desenhado (o negrito simulado por preenchimento e contorno) é lido uma vez; texto só contornado é lido normalmente. Uma linha nova começa quando a linha de base se move mais de meio corpo; um espaço entra onde o vão entre glifos passa de 0,15 do corpo e não há espaço, e também onde a caneta volta mais de um corpo para a esquerda, como num cabeçalho cujo número, à direita, é desenhado antes do título. O corpo é a altura do texto na página: comprimir, esticar ou inclinar as letras não o muda. Só o limite do vão, que é horizontal, usa a média geométrica entre a altura e a escala horizontal. Linhas do mesmo tamanho (o do primeiro glifo visível; numa linha com letras de prosa que começa com outra coisa, como código, marcador, ícone ou número de nota, que costumam vir em outro corpo, o da maioria das letras e algarismos de prosa da linha), com a linha de base até 1,8 corpo abaixo da anterior (ou mais, num texto de entrelinha larga: até 1,15 vez a entrelinha daquele tamanho no documento, medida até 2,5 corpos, e só se a linha anterior vai até perto da borda direita, tem pelo menos 15 corpos de largura e não é entrada de sumário impresso, com fileira de pontos ou com um vão maior que 2 corpos entre duas palavras), formam um parágrafo, unidas por espaço, ou por nada depois de uma linha que termina em hífen (o hífen fica; código inline terminado em hífen só se une assim a outro código) ou já termina em espaço (o Typst deixa o espaço no fim da linha justificada). Dentro dessa distância, um parágrafo novo começa em três casos: a linha vem recuada de 0,8 a 3 corpos em relação à margem do parágrafo (ou alinhada com um parágrafo recuado de uma linha só, como num diálogo) e a anterior fechou a frase, com `.`, `:`, `!` ou `?` fora de código, mesmo seguidos de aspas ou parêntese de fechamento; a linha começa em negrito na margem do parágrafo, que também começa em negrito, e a anterior fechou a frase e não termina em negrito, como cada termo de um glossário; ou a distância passa de 1,15 vez a entrelinha daquele tamanho no documento e a anterior é curta ou fechou a frase. Num item de lista só conta a distância, e só para uma linha que começa à esquerda do texto do item. Título não se parte assim. O corpo do texto é o tamanho com mais glifos no documento; um tamanho a partir de 1,15 vez o corpo é título, com o nível pela ordem dos tamanhos, do maior (1) ao sexto. Negrito que cobre o título inteiro é descartado do texto e vai para a tipografia. **Tipografia:** para o corpo e para cada nível de título, o tamanho, a família e a ênfase da maioria dos glifos daquele tipo de texto; negrito ou itálico quando mais da metade dos glifos os têm. A família é o `FontFamily` do descritor da fonte, quando existe; senão sai do `BaseFont`, sem o prefixo de subconjunto (`ABCDEF+`), sem o estilo depois de hífen ou vírgula (`-Bold`, `,Bold`), sem os sufixos PostScript (`PSMT`, `MT`, `PS`) e com as palavras separadas pelas maiúsculas (`LiberationSerif` → Liberation Serif, `TimesNewRomanPSMT` → Times New Roman). Nome que não parece palavras, como o `CMR10` do LaTeX, e fonte Type3 não dão família. Ênfase vem do dicionário da fonte do glifo, procurado nos recursos da página e dos Form XObjects que ela desenha: negrito por `FontWeight` a partir de 600, ou, sem ele, pelo nome (bold, black, heavy, semibold, demi) ou, quando o nome não diz o peso, por `StemV` a partir de 110 (o CMBX10 do pdflatex tem 114, o CMR10 69): vale para nome que não parece palavras e para o que diz "Medium", que pode ser o negrito da família; em `MinionPro` o nome decide, e também em todo nome que diz um estilo sem peso (regular, italic, oblique), como `LMRoman10-Regular`, seja qual for o `StemV`; ou pela flag ForceBold; itálico pela flag Italic, por `ItalicAngle` diferente de zero ou pelo nome (italic, oblique). Uma linha que começa com marcador (`•`, `◦`, `▪`, `–`, `-` ou `*`, seguido de espaço) ou número de até três algarismos com `.` ou `)` abre um item de lista; o marcador sai do texto, itens seguidos formam uma lista, ordenada se o primeiro for numerado, e um item recuado mais de 2 pt em relação ao menos recuado aninha sob o anterior. Limite conhecido: o modelo não guarda o número de início da lista, então um parágrafo que começa com um número digitado (`2. Objetivo`, um título numerado à mão) vira item de lista e perde o número; um título assim deixa de ser título. Entre páginas entra uma quebra de página. **Imagens:** só as raster (máscara stencil fica de fora). Um JPEG que o PDF desenha como ele é (só o filtro `DCTDecode`, cores em `DeviceRGB`, `DeviceGray` ou `ICCBased` de 1 ou 3 componentes, sem `SMask`, `Mask` nem `Decode`) é copiado como está, sem decodificar; o perfil ICC fica de fora, e as cores valem como sRGB. Qualquer outra imagem (CMYK, outros espaços de cor, máscaras, cores remapeadas, outros filtros) é decodificada e gravada em PNG, com transparência quando há máscara suave do mesmo tamanho; imagem menor que 24 pt nos dois lados (marcador, enfeite) ou com mais de 25 megapixels é descartada, esta sem ser decodificada. Cada imagem entra na ordem do conteúdo, como o texto: depois do bloco (título, parágrafo ou item de lista) cujo texto a página desenhou antes dela, sem partir esse bloco; desenhada antes de todo texto, abre a página. Não tem texto alternativo; uma página digitalizada gera só a imagem (o Folio não faz OCR). Página sem texto nem imagem não gera blocos | Títulos, parágrafos, listas, ênfase, imagens e código (ver "Código no PDF"). Tabelas não são reconhecidas: tabela vira parágrafos |

O leitor de PDF é a peça de maior risco do Reader e da conversão: um PDF guarda posição na página, não estrutura. Um PDF digitalizado (só imagem) produz um documento só de imagens, sem texto; OCR está fora da 0.1.0.

**Senha:** os leitores de PDF e DOCX recebem uma senha opcional. Sem ela, um documento protegido falha com `PasswordRequired`; com a errada, `WrongPassword` (spec 04). O leitor de DOCX decifra com `office-crypto`, em memória; a senha é ignorada num DOCX sem proteção. O `office-crypto` não confere a senha: com a errada, o resultado não é um ZIP, e isso vira `WrongPassword`. Um contêiner cifrado malformado é `ReadFailed`, inclusive quando o `office-crypto` entra em pânico com ele (o pânico é contido, e por isso o build falha se algum perfil usar `panic = "abort"`, que impediria contê-lo). O leitor de PDF tenta primeiro a senha vazia, que abre um PDF sem senha de usuário (só com senha de dono), e a senha recebida é ignorada nesse caso; senão, `PasswordProtected` do hayro vira `PasswordRequired` sem senha e `WrongPassword` com ela. Os bytes que o palco recebe (`document_bytes`) seguem a mesma regra: DOCX protegido sai decifrado; PDF sai como está, porque quem pede a senha é o pdf.js.

**Aninhamento do MD:** os limites abaixo existem porque alguns KB de marcadores estouram a pilha e derrubam o app. Um documento real fica em um dígito.

- **Corpo:** o que aninha além de 64 níveis no modelo (citação, lista, negrito, itálico, tachado, link, imagem) entra sem a marcação, só com o conteúdo. Além do limite, o endereço de um link e a imagem também saem, e fica o texto. Nenhum texto se perde e o documento abre.
- **Front matter:** com sequências ou mapas aninhados além de 64 níveis (contando o que um alias repete), não é interpretado e não gera metadados, como o YAML inválido. O mesmo vale quando o que âncoras, aliases e tags repetem passa de 1 MiB (o texto, mais um byte por valor, lista ou mapa copiado, o prefixo do `%TAG` em cada nó que usa o apelido, e a tag inteira, com o sufixo, em cada cópia do nó; nas tags do esquema do YAML, como `!!str`, o que conta é a tag em cada cópia de um escalar por âncora ou alias, não a escrita uma vez, e a de lista ou mapa não conta); o que está escrito sem repetição não tem limite. Uma chave que é lista ou mapa é ignorada, com o valor dela, no primeiro nível e nos de dentro; as outras chaves que não são texto entram como o texto escrito (`1.1` e `1.10` são duas). Chaves com o mesmo nome no mesmo mapa (`a` e `"a"`, `1` e `"1"`, `title` e `!x title`) são repetidas, e o front matter não gera metadados, como o YAML inválido.
- **Conversão para PDF:** esses limites garantem que o documento abre; a conversão para PDF ainda pode falhar em aninhamentos abaixo de 64 níveis.

### Código no PDF

Um PDF não diz o que é código, mas os livros técnicos o compõem em fonte de largura fixa, e a posição de cada glifo guarda a indentação. O leitor de PDF reconhece os dois e produz `Code` (bloco e inline). Vale para toda conversão que sai do PDF.

**Fonte de largura fixa:** pelas larguras, não pelo nome nem pela flag `FixedPitch`, que falta nas fontes de código de 4 dos 7 livros digitais do corpus. Entre os caracteres ASCII visíveis que o documento desenha com a fonte, pelo menos 5 letras diferentes, e 90% ou mais com a mesma largura de avanço (diferença de até 1/1000 do corpo). Além disso, ela desenha ao menos uma das letras estreitas `f i j l r t`, e todas as que desenha têm essa largura: na Helvetica, os algarismos e onze letras têm a mesma largura, e um rodapé curto passaria nos 90%. A tolerância existe porque a Inconsolata de um dos livros tem 3 caracteres fora do padrão. Um caractere cuja largura a fonte não informa não conta, nem o de largura 0 ou 1000, os valores que o PDF assume para a largura não declarada: sem essa regra, uma fonte sem larguras pareceria ter todas iguais. Um programa de fonte que desenha o mesmo caractere com duas larguras também não é de largura fixa: são duas fontes não embutidas, trocadas pela mesma. Uma variante pouco usada da fonte de código, como um negrito que só aparece numa palavra, não tem letras bastantes para ser decidida sozinha: ela vale como largura fixa quando desenha ao menos uma letra, o nome dela, sem o estilo, é o de uma fonte já reconhecida (`LMMono10-Italic` e `LMMono10-Regular`) e todas as larguras dela são iguais às dessa fonte. Texto invisível nunca conta: a camada de OCR de um livro digitalizado usa uma fonte só, de largura fixa, e o livro inteiro viraria código.

**Documento todo em largura fixa:** se mais da metade dos glifos visíveis está em fonte de largura fixa (contrato datilografado, RFC), ela é a fonte da prosa, e nada vira código.

**Linha de código:** começa com um glifo de largura fixa e não tem letra nem algarismo ASCII em outra fonte. Outros caracteres podem vir de outra fonte (`世`, `→`, `…`), porque a fonte de código costuma não os ter. Uma linha com `ReadRune 27`, em que o `27` está na fonte do texto (índice remissivo), não é código. Duas exceções:

- **Título:** uma linha em tamanho de título continua título.
- **Continuação de parágrafo:** uma linha inteira em largura fixa pode ser só o meio, ou o fim, de uma frase com código inline comprido. Ela continua o parágrafo, ou o item de lista, quando a linha anterior é prosa, chega a 80% ou mais da largura do texto e não fecha a frase (`.`, `:`, `!` ou `?` fora do código, mesmo seguidos de aspas ou parêntese de fechamento); quando a distância entre as duas é a entrelinha da prosa (com folga de 8%); e quando ela começa na margem do parágrafo. Se a linha de baixo também é código com a mesma entrelinha, é uma listagem, não uma continuação.

A linha de código vem antes da regra de lista: `- nome` ou `1. passo` em largura fixa não vira item.

**Bloco:** linhas de código seguidas, do mesmo tamanho, na mesma página, cada uma abaixo da anterior por até 3,2 corpos. O texto de cada linha sai da posição dos glifos:

- **Coluna:** a distância até a margem esquerda do bloco (o menor início de linha), dividida pela largura de um caractere e arredondada, em espaços. A largura é a mediana da distância entre glifos vizinhos do bloco, contada a partir dos caracteres ASCII (um ideograma ocupa duas colunas), e não a largura da fonte: há livro que comprime o código. O recuo comum a todas as linhas sai, e o alinhamento no meio da linha fica. Um glifo mais largo da mesma fonte, como um ideograma, ocupa as colunas que a largura dele dá. Um acento combinante só ocupa a largura que a fonte declara para ele, em geral nenhuma. Um espaço desenhado entre dois glifos nunca some, mesmo mais estreito que meia coluna (o de outra fonte). Uma linha leva no máximo 500 espaços de alinhamento, para um PDF malformado não esgotar a memória: o vão que passaria disso vira um espaço.
- **Linha em branco:** um vão maior que a entrelinha do bloco (o quartil inferior das distâncias) vira a quantidade de linhas vazias que cabe nele. Uma linha só de espaços, que alguns geradores desenham, não parte o bloco nem conta no texto: quem diz quantas linhas vazias há é o vão. Duas linhas do bloco nunca se juntam, e a entrelinha vale no mínimo meio corpo.
- **Hífen:** a linha que termina em hífen não se junta à seguinte, e o hífen opcional (U+00AD) desenhado vira `-`: é como a Consolas de um dos livros grava todo hífen, e um comando copiado com ele não roda.
- O bloco sai sem linguagem e sem ênfase: `Code` só guarda texto.

**Uma palavra solta:** um bloco de uma linha só e sem espaço (rótulo de figura, nome de arquivo) não vira bloco: é um parágrafo com código inline. Nos dois livros com gabarito, 7 de 52 casos assim eram blocos.

**Código inline:** um trecho em largura fixa no meio da prosa vira `Code` inline, dentro da ênfase, se houver. Um espaço entre dois trechos de código fica dentro do código, e o hífen opcional desenhado vira `-`, como no bloco. Um marcador ou número desenhado na fonte de código não abre item de lista no meio da prosa: nos livros do corpus, era código citado no começo da linha. Um título inteiro em largura fixa é texto comum, como já acontece com o negrito.

**Limites conhecidos:**

- Um bloco dividido entre duas páginas são dois blocos, com a quebra de página no meio, e o recuo do segundo é contado da margem dele.
- Uma linha que o livro quebrou para caber na página continua quebrada.
- Pseudocódigo em fonte proporcional não é reconhecido.
- Uma listagem colada a um parágrafo sem pontuação no fim, com uma linha em branco depois da primeira linha, perde essa linha para o parágrafo.
- Um comando de uma linha só, sem espaço extra depois de um parágrafo cuja última linha é cheia e não termina em pontuação, entra no parágrafo.
- A linha de uma listagem que a página separa do resto, quando é uma palavra só (`}`), vira parágrafo com código inline.
- Uma listagem com os números de linha em outra fonte, ou numa variante da fonte de código que só desenha algarismos ou sinais, é lida como prosa.
- Num PDF com uma camada invisível de texto sobre o texto visível, o texto sai dobrado, e a linha de código com essa camada é lida como prosa.
- Num livro em cirílico, grego ou chinês, uma linha de prosa que começa com um termo de código é lida como código: a regra só olha letras e algarismos ASCII.
- Num PDF que não desenha os espaços, o que vem depois de um sinal combinante fora de U+0300 a U+036F (tailandês, hebraico) pode sumir.
- Código composto com as letras espaçadas (meia coluna ou mais entre elas) sai com um espaço entre as letras: na página, ele é igual a letras soltas num PDF que não desenha os espaços, que é o caso comum (3 dos 7 livros digitais do corpus).
- Quando a fonte declara uma coluna para um acento combinante e a página não anda com ele, o vão depois do acento perde uma coluna; num PDF que não desenha os espaços, um espaço só some.
- Uma fonte de largura fixa com 1000 de largura, ou que não desenha nenhuma das letras estreitas, é lida como prosa.

**Medido** num protótipo da regra, fora do repositório (2026-12-23), contra a edição EPUB oficial ou o código publicado pelos autores. Os PDFs não entram no repositório.

| Livro | Gerador | Linhas do original | Iguais, com a indentação | Iguais, sem contar espaços |
|---|---|---|---|---|
| Pro Git | Asciidoctor PDF | 5.434 | 95,3% | 97,4% |
| Eloquent JavaScript | XeTeX | 4.447 | 99,2% | 99,6% |
| The Go Programming Language, cap. 1 | Ghostscript | 306 | 96,4% | 97,7% |

Das 11 linhas do Go que faltam, 10 não estão no livro (o código publicado as marca como posteriores), e a outra é a do `世界`, que o PDF grava como `BF`.

Do que o protótipo marcou como código, 96,0% (Pro Git) e 99,7% (Eloquent JavaScript) das linhas estão nos blocos do EPUB oficial. Clean Code, TDD by Example, Think Python e Open Data Structures não têm gabarito: foram conferidos por amostra. O Clean Code digitalizado em português não gera bloco nenhum.

### Metadados

Os leitores também extraem os metadados que vão para o cache `document_metadata` (spec 04), sem precisar montar o documento inteiro:

| Formato | De onde |
|---|---|
| PDF | Dicionário Info (título, autor, assunto, palavras-chave, datas, criador, produtor) e versão do cabeçalho; páginas exatas. Os textos são decodificados como UTF-16BE quando começam pela marca de ordem, senão como PDFDocEncoding; as palavras-chave são separadas por vírgula ou ponto e vírgula; as datas (`D:AAAAMMDDHHmmSS` com fuso) viram ms UTC; o criador, o produtor e a versão (`1.4`, `2.0`) vão para `extra` como `creator`, `producer` e `version`, e o `/Lang` do catálogo, aparado e como o arquivo o declara, como `language`. Propriedade em branco é ignorada |
| DOCX | `docProps/core.xml` (título, autor, assunto, palavras-chave, comentários, revisão, datas); páginas: o total que o Word grava ao salvar (`<Pages>` em `docProps/app.xml`); sem ele, ou se não for um número, aproximadas: uma, mais uma por quebra de página explícita (um DOCX do Google Docs não tem `app.xml`). As palavras-chave são separadas por vírgula ou ponto e vírgula; as datas vêm em W3CDTF; comentários (`dc:description`), revisão e idioma (`dc:language`, aparado) vão para `extra` como `comments`, `revision` e `language`. Propriedade vazia é ignorada, e um DOCX sem `core.xml` só tem as páginas |
| MD | Front matter: `title`, `author`, `tags` (ou `keywords`; lista ou um texto só), `date`; os demais campos vão para `extra`, convertidos de YAML para JSON. Uma etiqueta em branco é descartada, um `tags` ou `keywords` sem etiquetas (vazio, nulo, `[]`, `""`) não apaga o que o outro deu, um campo sem nome (`: rascunho`) é ignorado, e uma tag no mapa inteiro (`!post`) é ignorada. No título, no autor, na data e em cada etiqueta, um valor que o YAML não lê como texto (número, booleano ou com tag) vale pelo texto como foi escrito (`007` continua `007`); lista ou mapa não vale, e nulo é ausente, assim como um campo sem valor com uma tag do esquema do YAML (`!!int`); com `!!str`, é o texto vazio, como `""`. `date` vira a data de criação interna: instante RFC 3339, com ou sem espaço antes do deslocamento (`2026-11-15 14:30:00 -0300`), ou data com ou sem hora e sem fuso (`AAAA-MM-DD`, `AAAA-MM-DD HH:MM`), tomada como UTC (sem hora, meia-noite); uma data ilegível, como uma com um fuso que não dá para ler, fica em `extra` como texto. Front matter com YAML inválido, ou aninhado além do limite (ver "Leitores"), continua fora do corpo e não gera metadados |
| TXT | Nenhum: só o filesystem |
| CSV, XLSX, ODS | Spec 12 |
| JPEG, PNG | Spec 13 |
| EPUB | Spec 14 |
| RTF | Spec 15 |
| ODT | Spec 16 |

Documento protegido por senha não tem metadados extraídos (spec 04).

## Erros

Além dos da spec 04 (`DocumentNotFound`, `InvalidDocument`, `PasswordRequired`, `WrongPassword`):

| Erro | Quando |
|---|---|
| `ReadFailed` | O leitor não conseguiu montar o documento (ZIP ou XML quebrado, PDF corrompido por dentro, DOCX que descompacta além do limite); o motivo técnico vai para o log |
| `TooLarge` | O arquivo passa de 128 MiB (ver "Arquivos grandes"); carrega o limite, e a mensagem o mostra formatado pelo idioma: "Este documento é grande demais para o Folio abrir (máximo de 128 MB)". O palco mostra a mensagem e "Mostrar na pasta", como no estado Inválido |

## Restrição de plataforma

Nenhuma engine depende de binário do sistema. pdf.js e docx-preview rodam no webview, igual no Linux e no Android. O leitor de PDF é Rust puro (hayro, spike S1), com as 14 fontes padrão embutidas: não procura fontes do sistema.

## Critérios de aceite

- [x] Os quatro formatos abrem no palco com a aparência de `Design/specs/05-document-view.md`, nos temas escuro e claro.
- [x] PDF: página atual e total corretos, zoom e navegação entre páginas, texto selecionável.
- [x] DOCX: título, parágrafos, listas, tabelas e imagens aparecem com layout reconhecível.
- [x] MD: um `.md` com `<script>` ou `onerror=` não executa nada; o front matter aparece como metadados.
- [x] TXT em Windows-1252 e em UTF-16 com BOM abre com acentos corretos.
- [x] Cada leitor tem testes com arquivos de exemplo e produz o modelo esperado: TXT, MD e DOCX com arquivos em `crates/folio-core/tests/fixtures/`; PDF com documentos gerados no próprio teste (`tests/readers_pdf.rs`, pelo `krilla` com as fontes do `typst-assets`, e PDFs escritos à mão nos testes do leitor), sem PDF versionado.
- [ ] PDF com código em fonte de largura fixa: a conversão para MD traz blocos de código com a indentação do original, e um índice remissivo, um PDF digitalizado com OCR e um documento todo em largura fixa não geram bloco nenhum. No Pro Git e no Eloquent JavaScript, os números não ficam abaixo dos de "Código no PDF".
- [x] PDF digitalizado abre na exibição e produz no leitor um documento só com as imagens das páginas, sem erro.
- [x] PDF e DOCX protegidos por senha abrem com a senha certa; o DOCX é decifrado em memória.
- [x] Os metadados de PDF, DOCX e MD dos arquivos de exemplo (gerados no teste, no PDF) chegam ao cache conforme a tabela de metadados.
- [x] O documento reabre na posição em que o usuário parou.
- [x] Um link `https:` pergunta com o endereço completo e abre no navegador do sistema só depois de "Abrir"; um link relativo para outro documento do workspace abre no Folio; nenhum link navega o webview.
- [x] Imagem relativa dentro do workspace aparece no MD; imagem remota não é baixada e vira espaço reservado.
- [x] Um TXT de 50 MB abre sem travar, com o aviso de corte.
- [x] Cada estado do palco (carregando, senha, inválido, não encontrado, falha ao exibir, vazio) aparece na situação certa.
- [x] Informações mostra arquivo, metadados e conversões, com os avisos de desatualizado.
- [x] Os atalhos de teclado funcionam e não disparam enquanto o foco está num campo de texto.
- [x] A CSP está definida no `tauri.conf.json` e nenhum documento consegue carregar recurso da rede.
