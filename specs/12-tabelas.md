# 12 · Tabelas

Arquivos de dados em tabela: **CSV e TSV**, e as planilhas **XLSX e ODS**, com as abas. Esta spec cobre o reconhecimento, a leitura em pedaços (um CSV pode ter vários GB), as abas, a posição, os metadados e os commands. A aparência está em `Design/specs/15-tabela.md`.

Só leitura, com uma exceção: o XLSX converte para CSV, uma pasta com um CSV por aba, pelos pares da spec 08. O ODS e o CSV/TSV ainda não convertem (`ideias.md` não é spec; até virar spec, o menu Converter não aparece para eles).

## Formatos

| Formato | Extensões (sem diferenciar maiúsculas) | Assinatura exigida |
|---|---|---|
| CSV | `.csv`, `.tsv` | Texto, como o TXT (spec 04): começa com a marca de UTF-16 (`FF FE` ou `FE FF`), ou não tem byte nulo nos primeiros 8 KiB |
| XLSX | `.xlsx` | ZIP (`PK\x03\x04`) que contém `xl/workbook.xml`; ou, se protegido por senha, o contêiner criptografado do Office (CFB, `D0 CF 11 E0`, com os streams `EncryptionInfo` e `EncryptedPackage`), como no DOCX (spec 04) |
| ODS | `.ods` | ZIP (`PK\x03\x04`) com uma entrada `mimetype` cujo conteúdo, sem espaços nas pontas, é `application/vnd.oasis.opendocument.spreadsheet` |

O `.tsv` é um CSV com o separador fixo em tab. Os dois são o formato `csv` no índice (`documents.format`, spec 04); XLSX e ODS são os formatos `xlsx` e `ods`.

`.xls` (o formato binário antigo do Excel), `.xlsm` (com macros), `.xlsb` e `.fods` não são documentos (spec 04).

---

## CSV e TSV

### Sem limite de tamanho

O limite de 128 MiB do Reader (spec 07, "Arquivos grandes") **não vale** para o CSV: nada do arquivo atravessa a ponte inteiro, e a memória usada não cresce com o tamanho dele. Um CSV de 10 GB abre como um de 10 KB; só a contagem de linhas demora mais.

### Decodificação

Como o TXT (spec 07, leitor de TXT), com `encoding_rs`: pela marca de início (BOM) quando existe (UTF-8, UTF-16 LE ou BE), senão UTF-8, com fallback para Windows-1252. A codificação é decidida pelos primeiros 64 KiB e vale para o arquivo inteiro; um byte inválido no meio vira `�`, sem falhar.

### Separador

- `.tsv`: tab.
- `.csv`: detectado nos primeiros 64 KiB entre `,`, `;`, tab e `|`. Vence o que dá o mesmo número de campos (mais de um) no maior número de linhas; empate fica com `,`. Nenhum dá mais de um campo: `,`, e o arquivo é uma tabela de uma coluna.
- Campos entre aspas duplas seguem a RFC 4180: o separador e a quebra de linha dentro das aspas fazem parte do campo, e `""` é uma aspa. `\r\n` e `\n` encerram a linha.
- Uma linha em branco (sem nenhum caractere) é ignorada: não é dado, não conta na contagem nem na numeração das linhas.

### Leitura em pedaços

1. **Abrir** lê só os primeiros 64 KiB: codificação, separador, cabeçalho e o número de colunas. O palco já mostra as primeiras linhas.
2. **Contagem em segundo plano:** o core percorre o arquivo uma vez, em sequência, sem guardar o conteúdo, e anota a posição em bytes do início de uma linha a cada 1.000 linhas (o índice esparso). Usa o mesmo parser da leitura, então uma quebra de linha dentro de aspas não conta como linha nova. O índice fica em memória enquanto o documento está aberto; não vai para o banco. Ele é refeito a cada abertura.
3. **Trechos:** o frontend pede linhas por intervalo (`table_rows`), no máximo 500 linhas e 100 mil células por pedido: uma tabela larga recebe menos linhas (100 mil ÷ colunas, ao menos uma), e o frontend pede o resto a partir da última linha que veio. Vale também para as planilhas. O core pula para a posição anotada mais próxima antes do início e lê dali até o fim do trecho. Um trecho além do que a contagem já alcançou é lido em sequência a partir da última posição anotada.
4. **Progresso:** cada resposta traz quantas linhas a contagem já achou e se terminou. Enquanto não termina, o total aparece como "12.400.000 linhas até agora" e a rolagem vai até onde já foi contado.
5. **Fechar** o documento (`close_table`) cancela a contagem e solta o índice. Um `table_rows` de uma tabela que não está aberta a abre antes, como o `open_table`.

**Linhas irregulares:** uma linha com menos campos que as colunas completa com vazios; com mais, os campos a mais aparecem em colunas novas, sem nome, quando o trecho que as contém chega.

**Limites:**
- Um campo passa para o frontend com no máximo 32 KiB; o resto é cortado e o campo vem marcado como cortado.
- Uma linha (registro) com mais de 16 MiB, quase sempre uma aspa sem fechamento, faz a leitura parar ali: as linhas anteriores continuam visíveis e o palco avisa "Não foi possível ler o arquivo depois da linha N". O trecho que a alcança devolve as linhas lidas antes dela e `failed_after_row` = N; a contagem para em N e termina.

### Metadados do CSV

Extraídos dos primeiros 64 KiB, sem percorrer o arquivo, e guardados em `document_metadata` (spec 04):

- `pages`: ausente.
- `extra`: `columns` (número de colunas), `separator`, `encoding`, `header` (se a primeira linha é cabeçalho).
- `extra.rows`: o total de linhas de dado, preenchido no cache quando uma contagem do Reader termina para aquele `size` e `modified_at`. Antes disso, Informações não mostra linhas.

---

## Planilhas: XLSX e ODS

### Engine

O crate `calamine` (MIT, Rust puro, sem `unsafe` no código dele; avaliado em 11/12/2026 na versão 0.40). Ele lê XLSX e ODS de um `Read + Seek` em memória, o que permite entregar a ele os bytes de um XLSX já decifrado. O `calamine` não tem limite próprio contra ZIP-bomba nem contra a repetição de células do ODS: os limites abaixo são conferidos pelo core **antes** de entregar os bytes a ele.

- **XLSX:** as células são lidas em sequência (`worksheet_cells_reader`) e guardadas pelo core só as que têm valor. Nunca se monta a grade densa (`worksheet_range`): uma aba com uma célula em A1 e outra em XFD1048576 seria uma grade de 17 bilhões de células.
- **ODS:** o `calamine` lê o `content.xml` inteiro e guarda todas as abas na abertura; não há leitura por linhas. Por isso o limite de células do ODS vale para a soma das abas (ver "Limites").
- **Fórmula:** a célula mostra o **valor calculado que o arquivo guardou** (o `<v>` do XLSX, o `office:value` do ODS). O Folio não calcula fórmulas. Uma fórmula sem valor guardado (arquivo gerado por uma biblioteca que não calcula) aparece vazia.

### Leitura

Uma planilha não é lida aos pedaços como o CSV: um ZIP não permite pular para o meio de uma parte comprimida. Abrir uma aba carrega as células dela na memória do core, e os trechos (`table_rows`) saem dessa cópia.

1. **Abrir** (`open_table`) lê a lista de abas e carrega a aba pedida (a da posição salva; sem ela, a primeira visível). A contagem termina na abertura: `complete` já vem verdadeiro, e o total de linhas é exato.
2. **Uma aba por vez:** trocar de aba solta as células da anterior e carrega a nova. No ODS, que o `calamine` lê inteiro, as abas ficam todas carregadas enquanto o documento está aberto.
3. **Trechos** e **fechar:** como no CSV (no máximo 500 linhas por pedido; `close_table` solta tudo).

**A grade começa em A1**, como na planilha: uma tabela que começa em C3 mostra as colunas A e B e as linhas 1 e 2 vazias. As colunas vão de A até a última coluna com valor na aba, e as linhas, da 1 até a última linha com valor. Linhas vazias no meio aparecem vazias (diferente do CSV, onde a linha em branco é ignorada); células com só formatação, sem valor, não contam.

**Numeração das linhas:** a coluna de números mostra o número da linha na planilha, para bater com o Excel e o LibreOffice. Com cabeçalho, a linha do cabeçalho é a 1 e a primeira de dado é a 2. A posição salva (`Sheet { sheet, row }`, abaixo) continua contando linhas de dado a partir de 1, como no CSV.

### Abas

- **Ordem:** a da pasta de trabalho.
- **Ocultas não aparecem:** uma aba oculta (`hidden` e `veryHidden` no XLSX, `table:display="false"` no ODS) não vira aba no palco, como no Excel e no LibreOffice. Uma pasta de trabalho só com abas ocultas abre a primeira delas.
- **Abas de gráfico** (`chartsheet` do XLSX) e de diálogo não têm células: não aparecem. Uma pasta de trabalho sem nenhuma aba de células (só gráficos) não abre: `ReadFailed`, estado Falha ao exibir.
- **Aba vazia:** abre e mostra o estado vazio da tabela (`Design/specs/15-tabela.md`).
- **Identidade:** cada aba é identificada pela posição dela na pasta de trabalho, a partir de 1, contando as ocultas e as de gráfico. É o número que vai na posição salva e nos commands.

### Valores das células

O core entrega cada célula de planilha com o tipo, e o frontend escolhe como mostrá-la no idioma ativo (`Design/specs/15-tabela.md`):

| Tipo | O que o core entrega |
|---|---|
| Texto | O texto, cortado em 32 KiB como no CSV |
| Número | O valor (`f64`). Inteiros grandes que o XLSX guarda como texto continuam texto |
| Data e hora | Data e hora locais, sem fuso, em ISO 8601 (`AAAA-MM-DDTHH:MM:SS`), quando o formato da célula é de data. O sistema de datas de 1904 do Mac é respeitado. Uma duração vira texto ISO 8601 em horas, minutos e segundos (`PT36H00M00S`): a do ODS como o arquivo a guarda, a do XLSX (formato de duração, como `[h]:mm:ss`) calculada do valor em dias |
| Booleano | Verdadeiro ou falso |
| Erro | O código do erro como texto (`#DIV/0!`, `#N/A`, `#REF!`...) |

O formato de exibição da célula (casas decimais, moeda, porcentagem, máscara) **não é aplicado**: o `calamine` só diz se o número é uma data. `0,25` com formato de porcentagem aparece como `0,25`. Fica para depois, se fizer falta.

**Fica de fora:** células mescladas (o valor aparece na célula de cima à esquerda; as outras ficam vazias), linhas e colunas ocultas (aparecem normalmente), cores de fundo e de texto, comentários, imagens, gráficos e hiperlinks das células (só o texto). No ODS e no CSV, também os estilos. No XLSX, a aparência da seção seguinte é lida; painel congelado e altura de linha continuam de fora.

### Aparência (XLSX)

Só o XLSX traz aparência. O `calamine` entrega a posição, o valor e o id do formato de cada célula na mesma leitura da aba. O core resolve a aparência desse id em `styles.xml` e, para caixas de seleção, em `featurePropertyBag.xml`. As larguras e os metadados das tabelas são lidos do mesmo pacote ZIP em sequência, sem montar a aba em árvore. A parte da aba e a de estilos são localizadas pelas mesmas regras usadas na leitura dos valores.

- **O que é lido:** negrito e itálico (da fonte do formato da célula), tamanho da fonte, alinhamento horizontal (`left`, `center` ou `right`) e a caixa de seleção. O tamanho é relativo à fonte padrão do arquivo (a fonte 0): 14 numa padrão de 10 vira `1,4`; igual ao padrão, não há tamanho. Cores continuam de fora.
- **Ponte:** a aba entrega a paleta de estilos (`CellStyle`: `bold`, `italic`, `size`, `align`, `checkbox`) em `TableInfo.sheetLook.styles`, sem repetidos: formatos iguais na aparência viram um estilo só. Cada célula com aparência leva `style`, o índice na paleta; a célula de aparência padrão não leva nada. Sem nenhum estilo, `sheetLook` é nulo. Com o cabeçalho ativo e alguma célula estilizada na primeira linha, `TableInfo.headerCellMetadata` traz uma entrada por coluna da grade: `{ kind, truncated, style }` para a célula com estilo e `null` para as demais; o texto fica só em `columns`. Sem cabeçalho, sem estilo na primeira linha, no CSV, no ODS e na aba grande demais, o campo é omitido. Ao desligar o cabeçalho, a primeira linha volta ao corpo com seus estilos e o campo some.
- **Caixa de seleção:** o Excel a grava como uma extensão do formato da célula (`xfpb:xfComplement i="N"`). O `i` indexa a lista `MappedFeaturePropertyBags` da bag `XFComplements`; dali vai a uma bag `XFComplement`, ao seu `XFControls`, ao `CellControl` e, por fim, a uma bag `Checkbox` (os ids são as posições das `bag`, de 0). Qualquer elo que falte, ou que não termine em `Checkbox`, significa que não é caixa. O valor da célula continua sendo o booleano.
- **Larguras das colunas:** vêm do `<cols>` da aba (`<col min max width>`, com `width` em caracteres, a largura do dígito da fonte padrão) e do `defaultColWidth` do `<sheetFormatPr>`. O core entrega a largura na unidade do arquivo (caracteres); a conversão em pixels é do frontend. Em `TableInfo.sheetLook`, `widths` traz uma entrada por coluna da grade (`null` para a coluna sem `<col>`) e `defaultWidth` a largura das colunas sem largura. Um `min`/`max` gigante nunca cria mais entradas que a largura da grade, e só os primeiros 16.384 `<col>` são lidos. Sem `<cols>` nem `defaultColWidth`, os campos ficam vazios; o `sheetLook` só existe se houver estilo, largura ou linha de cabeçalho de tabela.
- **Tabelas do Excel:** a aba aponta para `xl/tables/tableN.xml` pelos `<tablePart r:id>` e pelos relacionamentos dela (`xl/worksheets/_rels/sheetN.xml.rels`). A parte pode ser referenciada por um caminho relativo à aba ou a partir da raiz do pacote, com ou sem barra inicial. Cada tabela tem `ref` (por exemplo `A4:H105`) e `headerRowCount` (1 se omitido; `0` é sem cabeçalho). `sheetLook.headerRows` traz as linhas da planilha (a partir de 1) que são cabeçalho de alguma tabela, sem repetidas e em ordem. Uma parte de tabela que falta ou está quebrada é ignorada, sem derrubar a aba.
- **Palpite do cabeçalho:** quando a aba tem pelo menos uma tabela do Excel e o usuário ainda não escolheu, o cabeçalho é a linha 1 só se alguma tabela tem a linha de cabeçalho nela; senão a grade fica sem cabeçalho (A, B, C…). O conteúdo da linha 1 não entra nesse palpite. Sem tabelas, vale a regra de "Cabeçalho". A escolha salva do usuário sempre vence.
- **Falha:** sem `styles.xml`, com ele quebrado, com mais de 256 níveis de XML ou com mais de 65.536 fontes ou formatos, a aba abre sem estilos de célula. Se o `calamine` não consegue ler o `styles.xml`, o pacote é aberto sem ele (as datas passam a aparecer como números). Os limites de tamanho e de ZIP-bomba continuam valendo. Acima de 5 milhões de células com formato, incluindo as vazias, a aba abre sem estilos de célula e conserva as larguras e os metadados de tabela. Referências explícitas de linha ou coluna que ultrapassam a grade do Excel são erros de leitura da aba (`ReadFailed`).

### Limites

- **Tamanho do arquivo:** até 128 MiB (`MAX_DOCUMENT_BYTES`, spec 07, "Arquivos grandes"), como o DOCX: acima disso, `TooLarge`, conferido antes de ler.
- **Descompactado (ZIP-bomba):** a soma das partes do pacote depois de descompactadas não passa de 128 MiB, como no DOCX. Uma planilha pequena que descompacta além disso é tratada como inválida por dentro (`ReadFailed`), conferido no core antes de entregar os bytes ao `calamine`.
- **Células:** no máximo 5 milhões de células com valor por aba carregada (`MAX_SHEET_CELLS`). No ODS, o `calamine` monta todas as abas já na abertura, em grade densa: o limite vale para a soma das abas e conta o que ele alocaria, numa leitura em sequência do `content.xml` feita **antes** de entregar o arquivo ao `calamine`. Por aba, contam as células de cada linha do arquivo até a última não vazia (as vazias antes dela inclusive, com as repetições de coluna) e o retângulo usado (das primeiras às últimas linha e coluna com valor, com as repetições de linha e de coluna); vale o maior dos dois. Uma única célula longe de A1 é barata (retângulo 1 × 1); duas células distantes (A1 e a linha 1.000.000, coluna 1.000) passam do limite sem que nada seja alocado. Acima do limite, a aba não abre, e o palco mostra "Esta aba é grande demais para o Folio abrir (máximo de 5 milhões de células)", com as outras abas ainda acessíveis:
  - **XLSX** (aba a aba): o `open_table` responde normalmente, com `sheet_too_large` = o limite, `columns` e `rows` vazios e `sheets` e `sheet` como sempre, para a barra de abas continuar. O `table_rows` dessa aba devolve `SheetTooLarge { max_cells }`; as outras abas abrem.
  - **ODS** (a soma das abas passa do limite): a planilha inteira não abre, e o `open_table` devolve `SheetTooLarge { max_cells }`, sem abas.
- **XML:** o `calamine` lê o XML em sequência, sem recursão; as partes que o core lê em árvore (as propriedades do documento) seguem o limite de 256 níveis de aninhamento do DOCX (spec 07).

### Protegidas por senha

- **XLSX com senha de abertura:** decifrado com o `office-crypto`, em memória, como o DOCX (spec 04, "Documentos protegidos por senha"), inclusive o limite de 16 KiB do stream `EncryptionInfo` (spec 07). O palco mostra o estado Senha; a senha vai no `open_table`. Os bytes decifrados ficam na memória do core enquanto o documento está aberto, para trocar de aba sem pedir a senha de novo, e são soltos no `close_table`. Nunca vão para o disco.
- **ODS com senha de abertura** (o `META-INF/manifest.xml` tem `manifest:encryption-data`): o `office-crypto` só decifra o contêiner do Office, não o do ODF. O reconhecimento lê o `manifest.xml` em sequência, só até 1 MiB (um real tem poucos KB); uma `encryption-data` além disso não é vista ali, e o leitor a encontra ao abrir. O ODS protegido é **válido e protegido** no índice (aparece na árvore e na busca), mas não abre: `UnsupportedProtection`, e o palco mostra "Este arquivo está protegido por senha num formato que o Folio ainda não abre", com "Mostrar na pasta".
- **Proteção de planilha ou de estrutura** (impede editar, não abrir; `sheetProtection` e `workbookProtection` no XLSX, `table:protected` no ODS) não é criptografia: a planilha abre normalmente, sem pedir nada.
- Documento protegido não tem metadados extraídos (spec 04).

### Metadados das planilhas

Lidos das propriedades do pacote, sem carregar as abas, e guardados em `document_metadata` (spec 04):

| Formato | De onde |
|---|---|
| XLSX | `docProps/core.xml`, com as regras do DOCX (spec 07, "Metadados"): título, autor, assunto, palavras-chave, comentários, revisão, idioma e datas |
| ODS | `meta.xml`: título (`dc:title`), autor (`meta:initial-creator`; sem ele, `dc:creator`), assunto (`dc:subject`), palavras-chave (cada `meta:keyword`), comentários (`dc:description`, em `extra.comments`), revisão (`meta:editing-cycles`, em `extra.revision`), criação (`meta:creation-date`) e modificação (`dc:date`); uma data sem fuso, como o LibreOffice grava, é tomada como UTC |

- `pages`: ausente.
- `extra.sheets`: o número de abas visíveis.
- Um arquivo sem as propriedades só tem `extra.sheets`.
- `xl/workbook.xml`, `xl/_rels/workbook.xml.rels`, `docProps/core.xml` e `meta.xml` além de 1.000.000 de nós: `ReadFailed` (spec 07, "Arquivos grandes"). As palavras-chave seguem o limite da spec 04.

---

## Cabeçalho

Vale para o CSV e para cada aba de planilha.

- **Adivinhado:** a primeira linha é cabeçalho, a menos que algum campo dela esteja vazio, ou seja um número ou uma data (o mesmo reconhecimento de número e data vale para os dois casos: inteiro ou decimal, com `,` ou `.`, com sinal; datas `AAAA-MM-DD`, `DD/MM/AAAA` e `DD-MM-AAAA`, com hora opcional). Na planilha, uma célula de tipo número, data ou booleano também conta como dado. Como a grade da planilha começa em A1, uma tabela que não começa ali (linha 1 com células vazias) fica sem cabeçalho. Numa aba de XLSX com tabelas do Excel, o palpite vem das tabelas, não da linha 1 (spec acima, "Aparência (XLSX)").
- **Corrigido pelo usuário:** o botão "Primeira linha é cabeçalho" (`Design/specs/15-tabela.md`) troca a escolha. A escolha do usuário fica salva por documento (e, na planilha, por aba) e vale nas próximas aberturas, até ele trocar de novo.
- Onde fica: tabela `table_settings` do banco do workspace (`document_id` PK com FK para `documents` e `ON DELETE CASCADE`, `has_header` booleano), para o CSV; e tabela `sheet_settings` (`document_id` com FK para `documents` e `ON DELETE CASCADE`, `sheet` inteiro a partir de 1, `has_header` booleano; PK `document_id` + `sheet`), para as planilhas, numa migração nova (spec 02). Perder o banco perde só essa preferência, e o cabeçalho volta a ser adivinhado.
- Sem cabeçalho, as colunas se chamam A, B, C… (como numa planilha), e a primeira linha é dado.

## Arquivo mudou com o documento aberto

Se o tamanho ou o `modified_at` mudam, o próximo `table_rows` devolve `DocumentChanged`, e o palco reabre o documento do começo da posição salva. Vale para o CSV e para as planilhas.

## Posição

Variantes de `ReadingPosition` (spec 06, "Continuar de onde parou"):

- **CSV:** `Row { row }`, a primeira linha de dado visível, a partir de 1.
- **Planilha:** `Sheet { sheet, row }`: a aba aberta (pela posição na pasta de trabalho, a partir de 1) e a primeira linha de dado visível nela, a partir de 1.

Trocar o cabeçalho não renumera a posição salva. Ao reabrir, a tabela vai para ela; se o arquivo agora tem menos linhas, vai para a última; se a aba não existe mais ou ficou oculta, abre a primeira aba visível, na linha 1. Enquanto a contagem do CSV não chegou na linha, o palco mostra a posição assim que ela for contada. Durante a sessão, cada aba lembra a própria linha do topo (no frontend); só a aba aberta e a linha dela são salvas.

## Busca

A busca do Folio é pelo nome do arquivo (spec 06): tabelas e planilhas entram nela como qualquer documento. O conteúdo não é indexado, como nos outros formatos.

## Entrada

A pré-visualização da Entrada (spec 09) não exibe tabelas nem planilhas: o palco mostra "O Folio ainda não exibe este formato", com "Mostrar na pasta". Mover o arquivo para o workspace o abre normalmente.

## Commands

| Command | Recebe | Devolve |
|---|---|---|
| `open_table` | `id`; `sheet` (opcional, planilha); `password` (opcional, XLSX protegido) | `TableInfo`: `has_header`, `header_guessed` (se veio da adivinhação), `columns` (os nomes, ou A, B, C…), as primeiras linhas e a posição salva. No CSV, `encoding` e `separator`. Na planilha, `sheets` (as abas visíveis: posição e nome), `sheet` (a aberta) e `sheet_too_large` (o limite de células, quando a aba aberta passa dele; ver "Limites") e, no XLSX com cabeçalho estilizado, `header_cell_metadata` (ver "Aparência (XLSX)") |
| `table_rows` | `id`, `sheet` (opcional, planilha: outra aba que a aberta a carrega antes), `start` (linha de dado, a partir de 0), `count` (até 500; a resposta para em 100 mil células) | `TableRows`: `rows` (cada campo com o valor, o tipo na planilha, e se foi cortado), `counted` (linhas contadas até agora), `complete`, `failed_after_row` (a linha N depois da qual a leitura falhou, ou ausente; só no CSV) |
| `set_table_header` | `id`, `sheet` (opcional, planilha), `has_header` | `TableInfo` atualizado |
| `close_table` | `id` | nada; cancela a contagem, solta o índice, as células carregadas e os bytes decifrados |

Os tipos derivam `ts_rs::TS`. Os erros são os da spec 04 e 07 (`DocumentNotFound`, `InvalidDocument`, `ReadFailed`, `TooLarge`, `PasswordRequired`, `WrongPassword`), mais `DocumentChanged`, `SheetTooLarge { max_cells }` e `UnsupportedProtection`.

## Critérios de aceite

### CSV

- [x] `.csv` e `.tsv` aparecem na árvore, na busca, em Favoritos e em Recentes; um `.csv` binário (com byte nulo) aparece como inválido.
- [x] Separadores `,`, `;`, tab e `|` são detectados; campos entre aspas com separador e quebra de linha dentro ficam num campo só.
- [x] O cabeçalho é adivinhado pela regra acima; a troca pelo botão fica salva e vale ao reabrir.
- [ ] Um CSV de 10 GB abre e mostra as primeiras linhas em menos de 1 segundo; a memória do processo não cresce com o tamanho do arquivo; ir para uma linha perto do fim, depois da contagem, leva menos de 1 segundo.
- [x] A posição (linha) é salva e restaurada ao reabrir.
- [x] Um arquivo alterado com o documento aberto é relido, sem mostrar linhas misturadas.
- [x] Uma aspa sem fechamento não trava o app nem estoura a memória.
- [x] Os testes do core cobrem separador, aspas, cabeçalho, codificações (UTF-8, UTF-16, Windows-1252), índice esparso e trechos, com arquivos gerados no próprio teste.

### Planilhas

- [x] `.xlsx` e `.ods` aparecem na árvore, na busca, em Favoritos e em Recentes; um `.xlsx` que é um DOCX renomeado (ZIP sem `xl/workbook.xml`) e um `.ods` com outro `mimetype` aparecem como inválidos.
- [x] As abas visíveis aparecem na ordem da pasta de trabalho; as ocultas e as de gráfico, não.
- [x] Texto, número, data, booleano e erro aparecem pelo tipo; uma fórmula mostra o valor guardado no arquivo.
- [x] A grade começa em A1 e a numeração bate com a da planilha, com e sem cabeçalho.
- [x] O cabeçalho é adivinhado por aba, e a troca fica salva por aba.
- [x] A posição (aba e linha) é salva e restaurada ao reabrir; uma aba que sumiu abre a primeira visível.
- [x] Um XLSX protegido por senha abre com a senha certa, recusa a errada, troca de aba sem pedir de novo e nunca grava o conteúdo decifrado; um ODS protegido aparece como protegido e mostra que não abre.
- [x] Uma planilha que descompacta além de 128 MiB é recusada antes de chegar ao `calamine`; uma aba acima de 5 milhões de células mostra o aviso, sem estourar a memória; um ODS com repetição gigante de uma célula com valor também.
- [x] Os metadados do XLSX e do ODS chegam ao cache conforme a tabela acima.
- [ ] Um XLSX entrega negrito, itálico, alinhamento e tamanho de fonte relativo das células; um `styles.xml` quebrado ou grande demais abre a planilha só com os valores.
- [ ] Uma célula com o controle de caixa de seleção do Excel é marcada como caixa; um booleano sem o controle não.
- [ ] As colunas de um XLSX trazem a largura do arquivo.
- [ ] A linha de cabeçalho de uma tabela do Excel vem marcada; uma tabela que começa abaixo da linha 1 não transforma a linha 1 em cabeçalho, e a escolha salva do usuário vence.
- [ ] CSV e ODS não têm aparência.
- [x] Os testes do core cobrem assinatura, abas (ordem, ocultas, gráfico), tipos de célula, fórmula com e sem valor guardado, limites, senha e metadados, com arquivos gerados no próprio teste. A única planilha versionada é o XLSX protegido por senha (`crates/folio-core/tests/fixtures/xlsx/protegido.xlsx`, duas abas, gerado uma vez pelo LibreOffice), porque o `office-crypto` só decifra: não há como cifrar no teste. Segue o precedente do `protegido.docx`.
