# 16 · ODT

O documento de texto do OpenDocument (LibreOffice Writer, Google Docs, OnlyOffice). O Folio o lê pelo modelo de documento (spec 07) e o exibe como exibe o MD e o RTF.

**Situação:** implementada, exceto a conversão (que fica para depois): reconhecimento, leitor, exibição no Reader e na Entrada e "Abrir com" do Android.

Só leitura: a conversão de ODT fica para depois; o menu Converter não aparece para este formato.

## Formato

| Formato | Extensão (sem diferenciar maiúsculas) | Assinatura exigida |
|---|---|---|
| ODT | `.odt` | ZIP (`PK\x03\x04`) com uma entrada `mimetype` cujo conteúdo, sem espaços nas pontas, é `application/vnd.oasis.opendocument.text` |

No índice, o formato `odt`; MIME `application/vnd.oasis.opendocument.text`. A verificação do `mimetype` é a mesma do ODS (spec 12), com outro valor: um ODS renomeado para `.odt`, ou um `.odt` que não é ZIP, aparece como inválido. Como no EPUB, a assinatura não abre o `content.xml`: um ODT com `mimetype` certo e o pacote quebrado é válido no índice e falha ao abrir (`ReadFailed`).

**Fora deste formato:** o ODT plano (`.fodt`, um XML só), o modelo (`.ott`) e o documento mestre (`.odm`) não são reconhecidos.

## Leitor

Base: `zip` + `quick-xml`, como o DOCX (spec 07, "Leitores"). Nenhuma dependência nova.

O leitor lê três partes do pacote:
- `content.xml`: o corpo (`office:body/office:text`) e os estilos automáticos (`office:automatic-styles`);
- `styles.xml`: os estilos com nome (`office:styles`) e o estilo padrão de parágrafo;
- `meta.xml`: os metadados.

As imagens vêm das entradas do pacote apontadas por `xlink:href` (normalmente `Pictures/...`). O `manifest.xml` só é lido para reconhecer a senha (ver "Protegido por senha").

### Estilos

Um parágrafo ou trecho aponta para um estilo (`text:style-name`). O estilo é procurado primeiro nos estilos automáticos e depois nos estilos com nome. A herança segue `style:parent-style-name` até 16 níveis, e uma cadeia mais longa ou circular para ali.

O nome que vale é o `style:name` interno, que não muda com o idioma, e não o `style:display-name`, que o LibreOffice traduz. No nome interno, o espaço vem codificado como `_20_`: `Heading_20_1`, `Text_20_body`, `Preformatted_20_Text`. Um estilo automático (`P1`, `T3`) vale pelo pai dele.

Do estilo, o leitor usa:
- o nome na cadeia de herança, para citação e código;
- em `style:text-properties`, o negrito (`fo:font-weight` `bold`, ou numérico a partir de 600) e o itálico (`fo:font-style` `italic` ou `oblique`); o valor mais próximo na cadeia vale sobre o do pai;
- em `style:paragraph-properties`, a quebra de página (`fo:break-before` e `fo:break-after` com o valor `page`).

### Do ODT ao modelo de documento

| ODT | Modelo |
|---|---|
| `text:h` | Título do nível `text:outline-level`: sem o atributo, nível 1; acima de 6, nível 6. Um `text:h` com `text:is-list-header` também é título |
| `text:p` | Parágrafo. Parágrafo vazio (sem texto nem imagem) é descartado |
| `text:p` com o estilo `Quotations` na cadeia | Citação. Parágrafos seguidos com esse estilo formam uma só citação |
| `text:p` com o estilo `Preformatted_20_Text` na cadeia | Código, sem linguagem. Parágrafos seguidos formam um só bloco, unidos por quebra de linha, e os espaços e tabulações ficam como estão; um parágrafo vazio no meio do código vira linha vazia. Um parágrafo comum vazio entre dois deles os separa em dois blocos |
| `text:span` com negrito ou itálico no estilo; parágrafo cujo estilo tem negrito ou itálico | Ênfase. Trechos vizinhos com a mesma ênfase se juntam, como no DOCX |
| `text:a` | Link para o `xlink:href` (URL, `#âncora` ou caminho relativo) |
| `text:line-break` | Quebra de linha |
| `text:tab` | Um espaço: o modelo não tem paradas de tabulação |
| `text:s` | `text:c` espaços (1 sem o atributo, no máximo 1.000) |
| Espaço em branco do texto | Como o ODF manda: sequências de espaço, tabulação e quebra de linha do XML viram um espaço só. Só `text:s` e `text:tab` guardam espaços seguidos |
| `text:list` | Lista. É ordenada quando o estilo da lista (`text:list-style`, procurado nos estilos automáticos e nos com nome) define aquele nível com `text:list-level-style-number` e `style:num-format` não vazio (sem formato, o LibreOffice grava uma lista sem numeração); com `text:list-level-style-bullet` ou `-image`, ou sem estilo, não é. Quando a `text:list` e as listas que a contêm não têm `text:style-name`, vale o `style:list-style-name` do estilo do parágrafo do primeiro item, ou de um pai dele (é como o Writer aplica a numeração dos estilos "List Number" e "Numbering 123"). Uma `text:list` dentro de `text:list-item` aninha no item. `text:list-header` vira item |
| `table:table` | Tabela. Cada `table:table-row` (inclusive as de `table:table-header-rows`) vira linha, e cada `table:table-cell` vira célula, com os parágrafos dela (cada um no estilo que tem, como no corpo; os vazios e os elementos deixados de fora do corpo, como notas e comentários, não entram) unidos por quebra de linha. `table:covered-table-cell` (a parte escondida de uma célula mesclada) vira célula vazia. `table:number-columns-repeated` e `table:number-rows-repeated` repetem a célula ou a linha, e as repetições vazias no fim da linha ou da tabela são descartadas (ver "Limites"). Tabela sem linhas, depois do descarte, não gera bloco |
| `draw:frame` com `draw:image` | Bloco de imagem no ponto em que aparece, partindo o parágrafo em dois se cair no meio dele, como no DOCX. O texto alternativo é o `svg:desc` do quadro; sem ele, o `svg:title`. Com mais de um `draw:image` no quadro (o Writer grava o SVG primeiro e um PNG de reserva depois), vale o primeiro que está no pacote e tem formato reconhecido. Quadros dentro de notas e comentários ficam de fora com eles. A imagem vale pela assinatura (PNG, JPEG, GIF, WebP ou SVG). Imagem vinculada fora do pacote, `draw:object` (fórmulas, gráficos), de outro tipo (EMF, WMF) ou maior que o limite de imagem do Reader é ignorada |
| `draw:frame` com `draw:text-box` | Os blocos da caixa de texto entram no ponto em que o quadro aparece. Numa célula de tabela, os parágrafos da caixa entram como linhas da célula e a imagem fica de fora (a célula guarda só texto). Num título (`text:h`, `text:index-title`), os blocos do quadro (imagem ou caixa de texto) entram logo depois do título, sem colar texto nele |
| Parágrafo ou título com `fo:break-before="page"` no estilo | Quebra de página antes, menos no início do documento e logo depois de outra quebra. Vale também para o parágrafo do `text:index-title`. Quebras de página só existem no nível de cima do documento: dentro de item de lista, célula e caixa de texto, são descartadas |
| Parágrafo ou título com `fo:break-after="page"` no estilo | Quebra de página depois, menos no fim do documento |
| `text:section`, `text:soft-page-break`, `text:bookmark*`, `text:reference-mark*` | Transparentes: o conteúdo entra, a marca não |
| Campos (`text:page-number`, `text:date`, `text:title`, `text:sequence`...) | O texto que o campo mostra, já gravado pelo editor dentro do elemento |
| Sumário e índices (`text:table-of-content`, `text:alphabetical-index`...) | Os parágrafos do `text:index-body`, como parágrafos comuns. O `text:index-title` vira título, como os outros `text:h` |

**Fica de fora do modelo**, como no DOCX e no RTF (spec 07): notas de rodapé e de fim (`text:note`), comentários (`office:annotation`), alterações registradas (`text:tracked-changes`; o texto aparece como está no documento), cabeçalho e rodapé de página (ficam no `styles.xml` e não são lidos), formas e desenhos (`draw:custom-shape`, `draw:line`), formulários, cores, fontes e alinhamento de cada trecho. Um elemento que o leitor não conhece é atravessado: os filhos dele entram, a marca não.

### Tipografia

A tipografia do documento inteiro (spec 07) sai dos estilos com nome:
- **Corpo:** o `Text_20_body`. Sem ele, o `Standard`. Sem nenhum dos dois, nenhum estilo com nome. Cada propriedade (tamanho, família, negrito, itálico) vem do estilo mais próximo da cadeia que a define, com o estilo padrão de parágrafo (`style:default-style` da família `paragraph`) como último elo, mesmo quando o `Text_20_body` ou o `Standard` existe sem aquela propriedade.
- **Títulos:** o `Heading_20_N` de cada nível, até o nível mais alto que tem estilo. Um nível que falta no meio usa o estilo `Heading` (pai dos `Heading_20_N` no LibreOffice) e, sem ele, a face do corpo.

O valor de cada propriedade é herdado pela cadeia: o tamanho é o `fo:font-size` em pontos, a família é o `style:font-name` resolvido pelo `svg:font-family` da declaração `style:font-face`, e o negrito e o itálico seguem a regra de "Estilos". Um tamanho em porcentagem é aplicado ao tamanho do pai.

## Protegido por senha

Um ODT com senha de abertura tem `manifest:encryption-data` no `META-INF/manifest.xml`. Ele não abre e dá `UnsupportedProtection`, como o ODS: o `office-crypto` não decifra o contêiner do ODF. O reconhecimento lê o `manifest.xml` em sequência e só até 1 MiB, com a mesma regra do ODS (spec 12, "Protegidas por senha"); na tabela de protegidos da spec 04, o ODT entra ao lado do ODS. Os metadados de um ODT protegido não são extraídos, porque o `meta.xml` também está cifrado.

**Na Entrada:** a listagem já informa `protected`, e o frontend, ao ver um ODT protegido, mostra a mesma mensagem de `UnsupportedProtection` do Reader sem chamar o core para ler o conteúdo; nenhum tipo da ponte muda. Se o `inbox_markdown_content` for chamado mesmo assim, ele não lê o `content.xml`: a assinatura do arquivo diz que é protegido, e ele falha com `ReadFailed`, como proteção de fundo.

## Exibição

Igual à do RTF (spec 15, "Exibição"):
- **Rolagem e posição:** rolagem contínua, zoom de 50% a 300%, posição `Scroll { fraction }` (spec 06), como o MD.
- **Links:** pelo `follow_link`, como no MD (spec 07, "Links").
- **Aparência:** a tipografia do Folio na página. A formatação que o modelo não guarda não aparece: o ODT é lido pela estrutura, não pela aparência.
- **Entrada:** a pré-visualização da Entrada (spec 09) exibe ODT como exibe o MD.
- **Commands:** os mesmos do MD. O `markdown_content` e o `inbox_markdown_content` despacham pelo formato: um ODT é lido inteiro (até `MAX_DOCUMENT_BYTES`), e o `truncated` é sempre `false`. Não há command próprio do ODT.

Não há spec de design própria: o ODT usa a exibição do MD (`Design/specs/05-document-view.md`), como o RTF.

## Limites

- **Tamanho do arquivo:** até 128 MiB (`MAX_DOCUMENT_BYTES`), lido inteiro, como o DOCX: acima disso, `TooLarge`, conferido antes de ler.
- **Descompactado (ZIP-bomba):** a soma das entradas do pacote depois de descompactadas não passa de 128 MiB, conferida antes de ler o `content.xml`. Acima disso, `ReadFailed`.
- **Imagens:** cada entrada de imagem do pacote é lida uma vez só, e a soma dos bytes das imagens emitidas no documento não passa de 128 MiB (`MAX_DOCUMENT_BYTES`): passado o teto, as imagens seguintes são ignoradas, como a imagem acima do limite, sem falhar o documento.
- **XML:** 256 níveis de aninhamento em cada parte lida, como no DOCX (spec 07): passou, `ReadFailed`.
- **Repetição de células:** as repetições (`number-columns-repeated`, `number-rows-repeated`) contam célula por célula. A soma das células de todas as tabelas do documento não passa de 1 milhão: acima disso, `ReadFailed`. As repetições vazias do fim, descartadas antes, não contam: é o que o LibreOffice grava numa tabela com linhas ou colunas em branco. Uma linha sem células (ou cujas células vazias repetidas foram descartadas) conta como uma célula por repetição, e o tamanho em memória da linha vazia entra no total de bytes abaixo, para que `number-rows-repeated` enorme numa linha vazia no meio da tabela falhe em vez de travar. Também soma, em todas as tabelas, o tamanho do conteúdo das células já repetido (o tamanho em memória de cada trecho de texto, ênfase, link e quebra de linha, com o texto e o destino que guarda, vezes as repetições de coluna e de linha), contados antes de montar qualquer célula: acima de 128 MiB (`MAX_DOCUMENT_BYTES`), `ReadFailed`.
- **Listas e tabelas aninhadas** contam no aninhamento do XML; não há limite próprio.

## Metadados

Do `meta.xml`, com a mesma regra do ODS (spec 12, "Metadados das planilhas"), guardados em `document_metadata` (spec 04):
- título (`dc:title`);
- autor (`meta:initial-creator`; sem ele, `dc:creator`);
- assunto (`dc:subject`);
- palavras-chave (cada `meta:keyword`);
- comentários (`dc:description`, em `extra.comments`);
- revisão (`meta:editing-cycles`, em `extra.revision`);
- criação (`meta:creation-date`) e modificação (`dc:date`). Uma data sem fuso, como o LibreOffice grava, é tomada como UTC.

**Páginas:** o `meta:page-count` de `meta:document-statistic`, que o editor grava ao salvar. Sem ele, ou se não for um número, a conta é aproximada: uma página, mais uma por quebra de página explícita, como no DOCX. Se o corpo não puder ser lido para a conta (limites, XML), as páginas são 1 e o resto dos metadados vem do `meta.xml` do mesmo jeito.

Propriedade vazia é ignorada. Um ODT sem `meta.xml` só tem as páginas.

## Erros

Os da spec 04 e 07:
- `DocumentNotFound`;
- `InvalidDocument` (não é ZIP, ou o `mimetype` é outro);
- `UnsupportedProtection` (senha de abertura);
- `ReadFailed` (ZIP ou XML quebrado, sem `content.xml`, aninhamento ou células além do limite, pacote que descompacta além de 128 MiB);
- `TooLarge`.

## O que muda nas outras specs

Na implementação, no mesmo commit da feature (o ODT não aparece nelas antes disso):

- **04 (documentos):**
  - a linha do ODT na tabela de formatos;
  - `odt` na coluna `format` do índice;
  - o MIME na lista de tipos;
  - o ODT na tabela de protegidos.
- **06 (busca, favoritos, recentes):**
  - ODT no filtro de formato;
  - ODT ao lado de MD, TXT e RTF na tabela de posições.
- **07 (reader):** a linha do ODT nas tabelas de exibição, leitores e metadados.
- **09 (entrada):**
  - ODT no "Abrir com" do Android, com o MIME `application/vnd.oasis.opendocument.text`;
  - ODT no seletor de importação.
- **00 (visão geral):** o ODT sai de "planejada" no mapa.
- **Design:**
  - `Design/specs/05-document-view.md`: "MD, TXT, RTF e ODT rolam continuamente";
  - a chave de i18n do nome do formato no filtro da busca (`Design/specs/11-i18n.md`).

## Critérios de aceite

- [ ] `.odt` aparece na árvore, na busca, em Favoritos e em Recentes. Um `.odt` que é um ODS renomeado, ou que não é ZIP, aparece como inválido.
- [ ] ODT salvo pelo LibreOffice Writer, pelo Google Docs e pelo OnlyOffice abre com títulos, parágrafos, ênfase, listas (ordenadas, não ordenadas e aninhadas), citações, código, tabelas (inclusive com células mescladas), imagens PNG e JPEG com texto alternativo e links.
- [ ] O documento abre igual com a interface do LibreOffice em português e em inglês: os estilos valem pelo nome interno, não pelo traduzido.
- [ ] Notas de rodapé, comentários, cabeçalho e rodapé nunca aparecem como texto; o texto dos campos e do sumário aparece como o editor gravou.
- [ ] Um ODT com senha dá `UnsupportedProtection`, sem ler o conteúdo.
- [ ] Entradas malformadas (ZIP truncado, XML quebrado, 100.000 elementos aninhados, cadeia de estilos circular, repetição gigante de células, pacote que descompacta além de 128 MiB) falham com `ReadFailed`, sem travar, sem entrar em pânico e sem estourar a memória.
- [ ] Os metadados do `meta.xml` e as páginas chegam ao cache conforme "Metadados".
- [ ] A posição (rolagem) é salva e restaurada; a pré-visualização da Entrada exibe ODT.
- [ ] O Folio aparece no "Abrir com" do Android e do desktop para `.odt`.
- [ ] Os testes do core cobrem o reconhecimento, cada linha da tabela do modelo, os estilos e a herança, os limites e os metadados, com ODTs montados no próprio teste e alguns ODTs reais pequenos em `crates/folio-core/tests/fixtures/odt/`.
