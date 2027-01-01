# 16 · ODT

O documento de texto do OpenDocument (LibreOffice Writer, Google Docs, OnlyOffice). O leitor próprio interpreta o ODT no `folio-core`. O Typst embarcado compõe as páginas e gera um PDF em memória para o pdf.js exibir no Reader e na Entrada. Essa estratégia é a B2.

**Situação atual:** reconhecimento, modelo semântico, exibição paginada (Typst e pdf.js, no Reader e na Entrada) e "Abrir com" já implementados; a exibição como HTML do ODT foi retirada. Pendente: o aceite final do B2-10, com a comparação visual e as medições na integração final, no Linux e no Android. O S12 tem medições no Linux e no Android.

O ODT nunca é gravado. Ele converte pelos pares da spec 08 (hoje: PDF, MD e TXT), e o menu Converter oferece só esses destinos.

## S12 · Fidelidade e memória da exibição paginada

Antes da integração, verificar se o Typst reproduz a diagramação de referência e medir o custo de abrir o PDF em memória. O S3 da spec 08 mediu a escrita de PDF a partir de Markdown. Aqui o percurso inclui leitura de ODT, composição, transferência e exibição no app.

- Montar um ODT sintético sem dados pessoais, com quatro páginas A4, margens de 2 cm, duas páginas-mestras e um único PNG no cabeçalho da segunda mestre. O primeiro parágrafo escolhe essa mestre. Incluir deslocamento vertical negativo, uma linha desenhada, estilos mistos, parágrafos vazios, tabulações e três marcas de paginação, duas dentro de parágrafos, uma delas dentro de uma lista.
- Usar o LibreOffice apenas como referência local. Comparar o mesmo arquivo no Folio e no Writer, página a página. Conferir tamanho e posição da imagem, linhas de texto que começam e terminam cada página, espaçamentos, continuidade da lista, seleção, cópia e links. Repetir sem as marcas automáticas. O relatório real, se disponível, só entra na conferência local. Não versionar o relatório nem imagens ou PDFs dele.
- Medir no Linux e no Android, com o mesmo aparelho e build por comparação. Comparar a abertura do ODT com a do PDF equivalente já pronto. Registrar tempo até a primeira página utilizável, pico de memória do app e do WebView, memória após fechar e comportamento em reaberturas. Separar composição e exibição. Incluir documentos longos e com imagens grandes.
- Registrar resultados, versões, fontes usadas e eventuais diferenças aqui. Antes de integrar, definir os limites de composição e saída com base nas medições. Se houver cortes, páginas espúrias, conteúdo perdido, travamento ou crescimento persistente de memória, corrigir e repetir. Se a B2 não atender, apresentar as evidências ao mantenedor antes de mudar de estratégia.

### Resultados do protótipo

No Writer 26.8.3 e no Typst 0.15.1, as variantes com e sem marcas produzem quatro páginas A4. Ambas têm as linhas 1–35, 36–74, 75–113 e 114–150 nas mesmas páginas e uma imagem de 3 × 1 cm por página. A imagem usa um só recurso no PDF e, na rasterização a 72 dpi, ocupa a mesma altura e difere até um pixel horizontal nas bordas. O pdf.js 6.5.438 extraiu as 150 linhas e o destino do link. O Writer usa Liberation Serif e o protótipo usa Libertinus Serif. O protótipo calibra o fluxo e a transição de página para esta amostra. A fidelidade de estilos e listas em arquivos arbitrários, e a seleção e cópia pela interface do Folio, entram nas provas da integração.

Medições de desenvolvimento com execução local, composição num processo separado, canvas a 150% e descarte da sessão do pdf.js a cada fechamento. Na coluna de preparação estão composição e transferência. Os tempos são medianas de quatro aberturas no WebKitGTK 2.54.3 e de cinco no WebView do Redmi 23053RN02A.

| Alvo e entrada | Preparação e transferência | Exibição da primeira página | Até a primeira página |
|---|---:|---:|---:|
| Linux · PDF pronto | 2 ms | 125 ms | 127 ms |
| Linux · ODT de 4 páginas | 132 ms | 109 ms | 242 ms |
| Linux · ODT de 34 páginas | 246 ms | 118 ms | 354 ms |
| Linux · ODT com PNG de 3.072 × 3.072 | 861 ms | 386 ms | 1.244 ms |
| Redmi · PDF pronto | 7 ms | 294 ms | 301 ms |
| Redmi · ODT de 4 páginas | 569 ms | 296 ms | 847 ms |
| Redmi · ODT de 34 páginas | 1.018 ms | 304 ms | 1.328 ms |
| Redmi · ODT com PNG de 3.072 × 3.072 | 3.580 ms | 556 ms | 4.299 ms |

No Linux, o processo de composição atingiu aproximadamente 67 MiB de RSS na amostra, 70 MiB na de 34 páginas e 94 MiB na da imagem grande. Para o WebKitGTK, os picos do processo web foram aproximadamente 228 MiB com PDF pronto, 225 MiB com ODT, 247 MiB com 34 páginas e 358 MiB com imagem grande. Após fechar ficaram em 199, 197, 205 e 224 MiB, respectivamente. No Redmi, a primeira abertura em cada processo levou 453 ms para o PDF pronto e 1.820 ms para o ODT. A composição da amostra atingiu 45 MiB de RSS. O app de teste atingiu 122 MiB de PSS com PDF pronto e 117 MiB com ODT, terminando em 110 e 112 MiB. Os casos de 34 páginas e de imagem grande atingiram 59 e 82 MiB de RSS na composição, e 104 e 106 MiB de PSS no app de teste. Após fechar, o PSS ficou em 90 e 101 MiB. Esse PSS cobre o processo do app. O renderizador do WebView roda separado. PSS e RSS vêm de processos e medições diferentes.

**Limites iniciais para a integração.** Limitar a composição a 128 páginas, 32 MiB de PDF e 10 milhões de pixels por imagem, com até 20 milhões de pixels somados por recurso distinto. Verificar os pixels dos recursos raster pelo cabeçalho, antes da decodificação, e contar recursos com os mesmos bytes uma vez. A composição inicial exige um cabeçalho raster com dimensões válidas. A seleção de raster de reserva para SVG fica na etapa de fluxo. Aplicar os limites de expansão durante a composição. O teste de 34 páginas manteve o custo de abertura abaixo de 1,4 s no Redmi, enquanto decodificar e exportar uma única imagem de 9,4 milhões de pixels elevou a mediana para 4,3 s. Os limites são conservadores e a prova de carga no Reader deve exercitar os casos próximos aos tetos.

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
- `styles.xml`: estilos com nome e padrões (`office:styles`), estilos automáticos, layouts de página e páginas-mestras (`office:master-styles`), inclusive o conteúdo dos cabeçalhos e rodapés;
- `meta.xml`: os metadados.

As imagens vêm das entradas do pacote apontadas por `xlink:href` (normalmente `Pictures/...`). O `manifest.xml` só é lido para reconhecer a senha (ver "Protegido por senha").

### Estilos

Um parágrafo ou trecho aponta para um estilo (`text:style-name`). O estilo é procurado primeiro nos estilos automáticos e depois nos estilos com nome. A herança segue `style:parent-style-name` até 16 níveis, e uma cadeia mais longa ou circular para ali.

O nome que vale é o `style:name` interno, que não muda com o idioma, e não o `style:display-name`, que o LibreOffice traduz. No nome interno, o espaço vem codificado como `_20_`: `Heading_20_1`, `Text_20_body`, `Preformatted_20_Text`. Um estilo automático (`P1`, `T3`) vale pelo pai dele.

Para o modelo semântico, o leitor usa:
- o nome na cadeia de herança, para citação e código;
- em `style:text-properties`, o negrito (`fo:font-weight` `bold`, ou numérico a partir de 600) e o itálico (`fo:font-style` `italic` ou `oblique`); o valor mais próximo na cadeia vale sobre o do pai;
- em `style:paragraph-properties`, a quebra de página (`fo:break-before` e `fo:break-after` com o valor `page`).

### Do ODT ao modelo de documento

Esta tabela rege a projeção semântica da spec 07. A exibição usa também os dados de diagramação descritos em "Exibição", antes que a projeção descarte informações. O leitor compartilha a leitura do pacote, a resolução de estilos e os recursos. A página calculada não divide um parágrafo em dois no modelo nem multiplica o recurso de um cabeçalho.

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

**Fica de fora do modelo semântico** o conteúdo de cabeçalhos e rodapés, a geometria dos desenhos e a formatação visual de cada trecho. Notas de rodapé e de fim (`text:note`), comentários (`office:annotation`), histórico de alterações (`text:tracked-changes`) e formulários também ficam fora da exibição. O texto aparece no estado atual do documento. Nos elementos desconhecidos do corpo, os filhos entram e a marca é ignorada.

### Tipografia

A tipografia do documento inteiro (spec 07) sai dos estilos com nome:
- **Corpo:** o `Text_20_body`. Sem ele, o `Standard`. Sem nenhum dos dois, nenhum estilo com nome. Cada propriedade (tamanho, família, negrito, itálico) vem do estilo mais próximo da cadeia que a define, com o estilo padrão de parágrafo (`style:default-style` da família `paragraph`) como último elo, mesmo quando o `Text_20_body` ou o `Standard` existe sem aquela propriedade.
- **Títulos:** o `Heading_20_N` de cada nível, até o nível mais alto que tem estilo. Um nível que falta no meio usa o estilo `Heading` (pai dos `Heading_20_N` no LibreOffice) e, sem ele, a face do corpo.

O valor de cada propriedade é herdado pela cadeia: o tamanho é o `fo:font-size` em pontos, a família é o `style:font-name` resolvido pelo `svg:font-family` da declaração `style:font-face`, e o negrito e o itálico seguem a regra de "Estilos". Um tamanho em porcentagem é aplicado ao tamanho do pai.

## Protegido por senha

Um ODT com senha de abertura tem `manifest:encryption-data` no `META-INF/manifest.xml`. Ele não abre e dá `UnsupportedProtection`, como o ODS: o `office-crypto` não decifra o contêiner do ODF. O reconhecimento lê o `manifest.xml` em sequência e só até 1 MiB, com a mesma regra do ODS (spec 12, "Protegidas por senha"); na tabela de protegidos da spec 04, o ODT entra ao lado do ODS. Os metadados de um ODT protegido não são extraídos, porque o `meta.xml` também está cifrado.

**No Reader e na Entrada**, a indicação de proteção impede pedir a composição. Se o command for chamado diretamente ou o arquivo mudar, o core verifica a proteção do pacote aberto e recusa a leitura antes de processar o corpo. A interface mostra `UnsupportedProtection`, sem pedir senha.

## Exibição

### Página e conteúdo

- **Página-mestra.** Resolver `style:master-page-name` pelo estilo do parágrafo ou título e seus pais. Usar o `style:page-layout-name` da mestre ativa. Sem indicação inicial, usar a primeira mestre disponível. Uma nova indicação troca o estilo de página sem duplicar a quebra. Respeitar a sequência de mestres (`style:next-style-name`) e repetir a atual se não houver sucessora. Uma mestre que se repete é válida.
- **Geometria.** Respeitar largura, altura, orientação e as quatro margens do documento. Resolver medidas físicas em cm, mm, polegadas e pontos. Sem layout utilizável, usar os padrões do escritor PDF (spec 08). Valores inválidos não podem gerar dimensões negativas de página ou cálculos sem fim.
- **Cabeçalhos e rodapés.** Compor texto, campos de página e imagens da mestre em cada página correspondente, fora do fluxo do corpo. Usar a variante de primeira página quando definida. Resolver o número da página atual no campo `text:page-number`. Uma imagem do cabeçalho, mesmo sem referência no corpo, aparece em todas as páginas que o usam.
- **Quadros e linhas.** Resolver `draw:frame` e `draw:image` no corpo e nas mestres, com o tamanho declarado, a âncora e a posição em relação ao parágrafo ou à página. Preservar o deslocamento negativo em relação à âncora e a sobreposição intencional de `run-through`. Para imagens em linha, respeitar o ponto de inserção. Desenhar linhas simples (`draw:line`) pelos extremos. Respeitar a seleção de imagem e o texto alternativo da tabela do modelo. Desenhos complexos e objetos incorporados ficam de fora.
- **Texto.** Aplicar por propriedade o valor mais próximo no trecho, parágrafo, ancestrais e padrão. Preservar família, tamanho, peso, itálico, sublinhado, tachado, sobrescrito, subscrito, cor do texto e fundo. Usar a família solicitada quando disponível na composição local. Na ausência dela, escolher uma substituta embarcada da mesma classe e manter o texto legível. Registrar no S12 as substituições testadas. Nenhuma fonte é baixada.
- **Parágrafos.** Preservar alinhamento, recuos, espaçamentos anterior e posterior, entrelinhas, espaços explícitos, tabulações com suas paradas e quebras de linha. O leitor paginado mantém os parágrafos vazios e as tabulações explícitas nos dados para a composição. A projeção semântica continua seguindo as regras da tabela do modelo para vazios e tabulações. Parágrafos vazios ocupam espaço. Se não houver conteúdo visível em nenhuma parte da página, mostrar o estado vazio da spec 07.
- **Listas e tabelas.** Preservar níveis, marcadores, sequência e recuos das listas. Respeitar larguras de coluna, células mescladas, bordas, fundos e alinhamento das células. Ao atravessar páginas, manter a ordem, sem perder ou repetir conteúdo nem reiniciar a numeração.
- **Paginação.** Respeitar as quebras explícitas e evitar folhas vazias criadas pela combinação de quebras. `text:soft-page-break` indica onde o editor paginou. Aproveitar a marca quando compatível com o espaço disponível, inclusive no meio de um parágrafo ou item de lista. Se ausente, obsoleta ou coincidente com outra quebra, deixar a composição distribuir o conteúdo sem forçar outra página. Fontes substituídas e diferenças de composição podem alterar a paginação em relação ao editor.

### Composição e ponte

O core resolve o ODT e fornece dados ao Typst embarcado (spec 08). O template é controlado pelo Folio. Texto, estilos e nomes do pacote entram como dados, sem interpolação em código Typst, execução de macros, leitura de caminhos externos ou acesso à rede. O template de conversão dos outros formatos mantém seu comportamento.

A composição roda fora da thread da interface. O Reader e a Entrada usam respectivamente `get_document_bytes` e `get_inbox_document_bytes` para obter a representação paginada. O ODT sai do caminho de HTML do Markdown. A ponte entrega o PDF como binário, sem JSON ou base64. Para ODT vazio, a resposta binária vazia sinaliza o estado vazio antes de chamar o pdf.js. Pacote inválido ou falha de composição retorna erro tipado.

O PDF existe só em memória. Não há arquivo temporário, derivado, registro de conversão ou modificação do original. Identidade, nome, formato, ações, links e Informações continuam pertencendo ao ODT. O Reader usa o total efetivamente composto para navegar. Os metadados continuam seguindo "Metadados", sem compor o documento durante a indexação.

Liberar as estruturas de leitura e composição assim que deixarem de ser necessárias. Ao trocar ou fechar o documento, descartar resultados atrasados e liberar a sessão do pdf.js e os recursos associados. Trocas rápidas não podem acumular composições pesadas simultâneas nem exibir uma resposta do documento anterior.

No protótipo S12, a imagem vem dos recursos da mestre, com tamanho e deslocamento lidos do ODT. O protótipo usa as variantes de cabeçalho e rodapé da primeira página quando definidas, resolve o campo com o número da página composta e desenha a linha pelos extremos lidos. Corpo e mestres compartilham a leitura e o orçamento de imagens do pacote. Uma referência externa é descartada mesmo se houver uma entrada do ZIP com o mesmo nome.

### Controles e posição

No workspace e na Entrada, usar o visualizador paginado do PDF, com texto selecionável, cópia, links tratados pelas regras da spec 07, página atual e total, atalhos, zoom de 50% a 300% e tela cheia (Design 05 e 14). A Entrada não grava posição no workspace.

No workspace, gravar `Page { page }` a partir de 1 (spec 06). Ao reabrir uma posição antiga em fração, esperar o total real de páginas e restaurar a página aproximada conforme a spec 06. A primeira gravação válida após a abertura passa a guardar a página. Falha ou fechamento antes da restauração não apaga a posição anterior.

## Limites

- **Tamanho do arquivo:** até 128 MiB (`MAX_DOCUMENT_BYTES`), lido inteiro, como o DOCX: acima disso, `TooLarge`, conferido antes de ler.
- **Descompactado (ZIP-bomba):** a soma das entradas do pacote depois de descompactadas não passa de 128 MiB, conferida antes de ler o `content.xml`. Acima disso, `ReadFailed`.
- **Imagens:** cada entrada de imagem do pacote é lida uma vez só, e a soma dos bytes das imagens emitidas no documento não passa de 128 MiB (`MAX_DOCUMENT_BYTES`): passado o teto, as imagens seguintes são ignoradas, como a imagem acima do limite, sem falhar o documento.
- **XML:** 256 níveis de aninhamento em cada parte lida, como no DOCX (spec 07): passou, `ReadFailed`.
- **Repetição de células:** as repetições (`number-columns-repeated`, `number-rows-repeated`) contam célula por célula. A soma das células de todas as tabelas do documento não passa de 1 milhão: acima disso, `ReadFailed`. As repetições vazias do fim, descartadas antes, não contam: é o que o LibreOffice grava numa tabela com linhas ou colunas em branco. Uma linha sem células (ou cujas células vazias repetidas foram descartadas) conta como uma célula por repetição, e o tamanho em memória da linha vazia entra no total de bytes abaixo, para que `number-rows-repeated` enorme numa linha vazia no meio da tabela falhe em vez de travar. Também soma, em todas as tabelas, o tamanho do conteúdo das células já repetido (o tamanho em memória de cada trecho de texto, ênfase, link e quebra de linha, com o texto e o destino que guarda, vezes as repetições de coluna e de linha), contados antes de montar qualquer célula: acima de 128 MiB (`MAX_DOCUMENT_BYTES`), `ReadFailed`.
- **Listas e tabelas aninhadas** contam no aninhamento do XML; não há limite próprio.
- **Composição:** aplicar os limites anteriores também aos estilos e recursos das mestres. Reutilizar a imagem decodificada do cabeçalho. Validar dimensões de imagens e limitar o custo de expansão, a quantidade de páginas e os bytes de saída antes de esgotar a memória. Os valores e as medições que os justificam são entregas do S12. Antes de expandir o XML para o modelo paginado, limitar o conjunto de partes de layout a 65.536 nós e 2 MiB de texto, atributos e espaços explícitos já contados pela expansão. O teto de páginas é conferido antes da exportação do PDF e os bytes são conferidos antes de devolver a resposta. Exceder os limites internos dá `ReadFailed`, sem retornar PDF parcial. Antes desses limites, que olham a árvore pronta, o parser já para em 1.000.000 de nós em `content.xml`, `styles.xml` e `meta.xml`, também no ODT → MD e TXT (spec 07, "Arquivos grandes").

## Metadados

Do `meta.xml`, com a mesma regra do ODS (spec 12, "Metadados das planilhas"), guardados em `document_metadata` (spec 04):
- título (`dc:title`);
- autor (`meta:initial-creator`; sem ele, `dc:creator`);
- assunto (`dc:subject`);
- palavras-chave (cada `meta:keyword`);
- comentários (`dc:description`, em `extra.comments`);
- revisão (`meta:editing-cycles`, em `extra.revision`);
- criação (`meta:creation-date`) e modificação (`dc:date`). Uma data sem fuso, como o LibreOffice grava, é tomada como UTC.

**Páginas:** o `meta:page-count` de `meta:document-statistic`, que o editor grava ao salvar. Sem ele, ou se não for um número, a conta é aproximada: uma página, mais uma por quebra de página explícita, como no DOCX. Se o corpo não puder ser lido para a conta (limites, XML), as páginas são 1 e o resto dos metadados vem do `meta.xml` do mesmo jeito. Para essa conta, `content.xml` e `styles.xml` somados têm no máximo 1.000.000 de nós e 32 MiB de texto e atributos, com os espaços de `text:s` expandidos; o `meta.xml` tem o mesmo limite, e acima dele a leitura é `ReadFailed` (spec 07, "Arquivos grandes"). A conta também aceita no máximo 50.000 estilos (`style:style`), porque a tabela deles ocupa muito mais que o XML: acima disso, ela fica em 1 página.

**Parágrafo partido por quadros:** os pedaços só repetem o estilo e o destino do link. Se o que eles repetem passar de 128 MiB no documento, `ReadFailed`, também ao abrir e converter.

Propriedade vazia é ignorada. Um ODT sem `meta.xml` só tem as páginas.

## Erros

Os da spec 04 e 07:
- `DocumentNotFound`;
- `InvalidDocument` (não é ZIP, ou o `mimetype` é outro);
- `UnsupportedProtection` (senha de abertura);
- `ReadFailed` (ZIP ou XML quebrado, sem `content.xml`, aninhamento ou células além do limite, pacote que descompacta além de 128 MiB, falha ou limite interno de composição);
- `TooLarge`.

## Ordem de implementação

A ordem abaixo é sequencial. Cada tarefa preserva os comportamentos já cobertos e inclui a prova indicada. O S12 define os limites antes do uso da composição no app. A conversão pública de ODT, um modelo universal e um editor estão fora desta entrega.

| Tarefa | Entrega | Prova de conclusão |
|---|---|---|
| B2-01 · S12 | Provar o percurso pelo Typst e pdf.js com a amostra sintética e um protótipo isolado. Registrar comparação, medições e limites nesta spec. | Quatro páginas A4 com a mesma imagem, texto íntegro, custo conhecido nos dois alvos e limitações registradas. |
| B2-02 · Estilos de página | Estender a leitura de estilos para resolver mestres, herança, sucessão, dimensões e margens. | O primeiro parágrafo escolhe a segunda mestre. Sem indicação ou sem estilos, o leitor aplica os padrões. Ciclos de herança não travam a leitura. |
| B2-03 · Recursos | Ler cabeçalhos, rodapés, campos, imagens ancoradas e linhas. Compartilhar as validações do corpo. | Uma única imagem interna com deslocamento negativo aparece na mestre certa. Referências externas não são carregadas. |
| B2-04 · Texto | Preservar estilos por trecho, propriedades de parágrafo, vazios e tabulações no percurso visual. | Um trecho redefine só uma propriedade herdada. Os vazios ocupam espaço na exibição e a projeção semântica continua inalterada. |
| B2-05 · Composição | Produzir PDF em memória com páginas, cabeçalhos e quebras a partir dos dados do leitor. Aplicar limites e isolamento do Typst. | Texto selecionável, sem página inicial espúria, com e sem marcas automáticas. Entradas malformadas falham sem PDF parcial. |
| B2-06 · Fluxo | Completar listas, tabelas, linhas e quebras internas. Comparar a amostra integral com o S12. | Lista que atravessa páginas mantém numeração e texto. Tabela mesclada mantém larguras, bordas e conteúdo em ordem. |
| B2-07 · Ponte | Integrar os bytes no workspace e na Entrada, mantendo erros, proteção e liberação de recursos. | Os dois caminhos entregam a mesma exibição. Vazio, senha, tamanho e pacote inválido têm estados distintos. Nenhum derivado é criado. |
| B2-08 · Retomada e Reader | Trocar a exibição do workspace e a unidade de posição juntas. Reutilizar o visualizador PDF e manter a identidade ODT. | Posição antiga de 100% abre na última página. Página 1 nova reabre na primeira. Navegação, links, zoom e tela cheia funcionam. |
| B2-09 · Entrada | Ativar a mesma visualização na prévia e retirar o encaminhamento restante do ODT para o HTML. | A prévia troca de arquivo sem mostrar o anterior. MD e RTF continuam em HTML. Abrir com mantém o formato. |
| B2-10 · Aceite | Repetir a comparação visual e de memória com a integração final no Linux e no Android. | Evidência por critério abaixo, incluindo os testes de regressão, as medições finais e eventuais pendências. |

## Critérios de aceite

- [ ] `.odt` aparece na árvore, na busca, em Favoritos e em Recentes. Um `.odt` que é um ODS renomeado, ou que não é ZIP, aparece como inválido.
- [ ] ODT salvo pelo LibreOffice Writer, pelo Google Docs e pelo OnlyOffice abre com títulos, parágrafos, ênfase, listas (ordenadas, não ordenadas e aninhadas), citações, código, tabelas (inclusive com células mescladas), imagens PNG e JPEG com texto alternativo e links.
- [ ] O documento abre igual com a interface do LibreOffice em português e em inglês: os estilos valem pelo nome interno, não pelo traduzido.
- [ ] Cabeçalho e rodapé aparecem nas páginas correspondentes sem entrar no corpo. Notas e comentários ficam de fora. O sumário mantém o texto gravado e o campo de página no cabeçalho ou rodapé acompanha a paginação.
- [ ] Um ODT com senha dá `UnsupportedProtection`, sem ler o conteúdo.
- [ ] Entradas malformadas (ZIP truncado, XML quebrado, 100.000 elementos aninhados, repetição de células acima do limite, pacote que descompacta além de 128 MiB) falham com `ReadFailed`, sem travar, sem entrar em pânico e sem estourar a memória.
- [ ] Herança de estilos circular ou com mais de 16 níveis interrompe a busca conforme "Estilos". O documento continua legível.
- [ ] Os metadados do `meta.xml` e as páginas chegam ao cache conforme "Metadados".
- [ ] A amostra S12 resulta em quatro páginas A4 com margens de 2 cm, uma logo em cada cabeçalho, linha, alinhamentos, tabulações e espaçamentos conferidos contra a referência.
- [ ] A ausência de marcas de paginação e uma marca obsoleta não provocam cortes, duplicações ou páginas vazias. Uma quebra no meio de um item preserva o número e o texto.
- [ ] Reader e Entrada usam o pdf.js em memória, com seleção, cópia, links, zoom, tela cheia, estados de erro e vazio. O arquivo continua ODT, sem gravação no original nem PDF no disco; o menu Converter oferece só os destinos da spec 08 (hoje: PDF, MD e TXT).
- [ ] Posições antigas em 0, fração intermediária e 1 são restauradas. Uma página nova é salva e restaurada, inclusive a primeira e páginas além do novo fim.
- [ ] No Linux e no Android, a leitura offline e a troca rápida de documentos atendem aos limites definidos no S12. Abertura, fechamento e reabertura não acumulam sessões ou resultados obsoletos.
- [ ] O Folio aparece no "Abrir com" do Android e do desktop para `.odt`.
- [ ] Os testes do core cobrem o reconhecimento, cada linha da tabela do modelo, os estilos e a herança, os limites e os metadados, com ODTs montados no próprio teste e alguns ODTs reais pequenos em `crates/folio-core/tests/fixtures/odt/`.
