# 12 · Tabelas

Arquivos de dados em tabela: **CSV e TSV**. XLSX e ODS entram aqui na etapa B, com as abas. Esta spec cobre o reconhecimento, a leitura em pedaços (um CSV pode ter vários GB), a posição, os metadados e os commands. A aparência está em `Design/specs/15-tabela.md`.

Só leitura: a conversão de tabelas fica para depois (`ideias.md` não é spec; até virar spec, o menu Converter não aparece para estes formatos).

## Formatos

| Formato | Extensões (sem diferenciar maiúsculas) | Assinatura exigida |
|---|---|---|
| CSV | `.csv`, `.tsv` | Texto, como o TXT (spec 04): começa com a marca de UTF-16 (`FF FE` ou `FE FF`), ou não tem byte nulo nos primeiros 8 KiB |

O `.tsv` é um CSV com o separador fixo em tab. Os dois são o formato `csv` no índice (`documents.format`, spec 04).

## Sem limite de tamanho

O limite de 128 MiB do Reader (spec 07, "Arquivos grandes") **não vale** para o CSV: nada do arquivo atravessa a ponte inteiro, e a memória usada não cresce com o tamanho dele. Um CSV de 10 GB abre como um de 10 KB; só a contagem de linhas demora mais.

## Decodificação

Como o TXT (spec 07, leitor de TXT), com `encoding_rs`: pela marca de início (BOM) quando existe (UTF-8, UTF-16 LE ou BE), senão UTF-8, com fallback para Windows-1252. A codificação é decidida pelos primeiros 64 KiB e vale para o arquivo inteiro; um byte inválido no meio vira `�`, sem falhar.

## Separador

- `.tsv`: tab.
- `.csv`: detectado nos primeiros 64 KiB entre `,`, `;`, tab e `|`. Vence o que dá o mesmo número de campos (mais de um) no maior número de linhas; empate fica com `,`. Nenhum dá mais de um campo: `,`, e o arquivo é uma tabela de uma coluna.
- Campos entre aspas duplas seguem a RFC 4180: o separador e a quebra de linha dentro das aspas fazem parte do campo, e `""` é uma aspa. `\r\n` e `\n` encerram a linha.
- Uma linha em branco (sem nenhum caractere) é ignorada: não é dado, não conta na contagem nem na numeração das linhas.

## Cabeçalho

- **Adivinhado:** a primeira linha é cabeçalho, a menos que algum campo dela esteja vazio, ou seja um número ou uma data (o mesmo reconhecimento de número e data vale para os dois casos: inteiro ou decimal, com `,` ou `.`, com sinal; datas `AAAA-MM-DD`, `DD/MM/AAAA` e `DD-MM-AAAA`, com hora opcional).
- **Corrigido pelo usuário:** o botão "Primeira linha é cabeçalho" (`Design/specs/15-tabela.md`) troca a escolha. A escolha do usuário fica salva por documento e vale nas próximas aberturas, até ele trocar de novo.
- Onde fica: tabela `table_settings` do banco do workspace (`document_id` PK com FK para `documents` e `ON DELETE CASCADE`, `has_header` booleano), numa migração nova (spec 02). Perder o banco perde só essa preferência, e o cabeçalho volta a ser adivinhado.
- Sem cabeçalho, as colunas se chamam A, B, C… (como numa planilha), e a primeira linha é dado.

## Leitura em pedaços

1. **Abrir** lê só os primeiros 64 KiB: codificação, separador, cabeçalho e o número de colunas. O palco já mostra as primeiras linhas.
2. **Contagem em segundo plano:** o core percorre o arquivo uma vez, em sequência, sem guardar o conteúdo, e anota a posição em bytes do início de uma linha a cada 1.000 linhas (o índice esparso). Usa o mesmo parser da leitura, então uma quebra de linha dentro de aspas não conta como linha nova. O índice fica em memória enquanto o documento está aberto; não vai para o banco. Ele é refeito a cada abertura.
3. **Trechos:** o frontend pede linhas por intervalo (`table_rows`), no máximo 500 por pedido. O core pula para a posição anotada mais próxima antes do início e lê dali até o fim do trecho. Um trecho além do que a contagem já alcançou é lido em sequência a partir da última posição anotada.
4. **Progresso:** cada resposta traz quantas linhas a contagem já achou e se terminou. Enquanto não termina, o total aparece como "12.400.000 linhas até agora" e a rolagem vai até onde já foi contado.
5. **Fechar** o documento (`close_table`) cancela a contagem e solta o índice. Um `table_rows` de uma tabela que não está aberta a abre antes, como o `open_table`.

**Linhas irregulares:** uma linha com menos campos que as colunas completa com vazios; com mais, os campos a mais aparecem em colunas novas, sem nome, quando o trecho que as contém chega.

**Limites:**
- Um campo passa para o frontend com no máximo 32 KiB; o resto é cortado e o campo vem marcado como cortado.
- Uma linha (registro) com mais de 16 MiB, quase sempre uma aspa sem fechamento, faz a leitura parar ali: as linhas anteriores continuam visíveis e o palco avisa "Não foi possível ler o arquivo depois da linha N". O trecho que a alcança devolve as linhas lidas antes dela e `failed_after_row` = N; a contagem para em N e termina.

**Arquivo mudou com o documento aberto:** se o tamanho ou o `modified_at` mudam, o próximo `table_rows` devolve `DocumentChanged`, e o palco reabre o documento do começo da posição salva.

## Posição

Nova variante de `ReadingPosition` (spec 06, "Continuar de onde parou"): `Row { row }`, a primeira linha de dado visível, a partir de 1. Trocar o cabeçalho não renumera a posição salva. Ao reabrir, a tabela vai para ela; se o arquivo agora tem menos linhas, vai para a última. Enquanto a contagem não chegou nela, o palco mostra a posição assim que ela for contada.

## Metadados

Extraídos dos primeiros 64 KiB, sem percorrer o arquivo, e guardados em `document_metadata` (spec 04):

- `pages`: ausente.
- `extra`: `columns` (número de colunas), `separator`, `encoding`, `header` (se a primeira linha é cabeçalho).
- `extra.rows`: o total de linhas de dado, preenchido no cache quando uma contagem do Reader termina para aquele `size` e `modified_at`. Antes disso, Propriedades não mostra linhas.

## Busca

A busca do Folio é pelo nome do arquivo (spec 06): CSVs entram nela como qualquer documento. O conteúdo não é indexado, como nos outros formatos.

## Commands

| Command | Recebe | Devolve |
|---|---|---|
| `open_table` | `id` | `TableInfo`: `encoding`, `separator`, `has_header`, `header_guessed` (se veio da adivinhação), `columns` (os nomes, ou A, B, C…), as primeiras linhas e a posição salva |
| `table_rows` | `id`, `start` (linha de dado, a partir de 0), `count` (até 500) | `TableRows`: `rows` (cada campo com o texto e se foi cortado), `counted` (linhas contadas até agora), `complete`, `failed_after_row` (a linha N depois da qual a leitura falhou, ou ausente) |
| `set_table_header` | `id`, `has_header` | `TableInfo` atualizado |
| `close_table` | `id` | nada; cancela a contagem e solta o índice |

Os tipos derivam `ts_rs::TS`. Os erros são os da spec 04 e 07 (`DocumentNotFound`, `InvalidDocument`, `ReadFailed`), mais `DocumentChanged`.

## Critérios de aceite

- [ ] `.csv` e `.tsv` aparecem na árvore, na busca, em Favoritos e em Recentes; um `.csv` binário (com byte nulo) aparece como inválido.
- [ ] Separadores `,`, `;`, tab e `|` são detectados; campos entre aspas com separador e quebra de linha dentro ficam num campo só.
- [ ] O cabeçalho é adivinhado pela regra acima; a troca pelo botão fica salva e vale ao reabrir.
- [ ] Um CSV de 10 GB abre e mostra as primeiras linhas em menos de 1 segundo; a memória do processo não cresce com o tamanho do arquivo; ir para uma linha perto do fim, depois da contagem, leva menos de 1 segundo.
- [ ] A posição (linha) é salva e restaurada ao reabrir.
- [ ] Um arquivo alterado com o documento aberto é relido, sem mostrar linhas misturadas.
- [ ] Uma aspa sem fechamento não trava o app nem estoura a memória.
- [ ] Os testes do core cobrem separador, aspas, cabeçalho, codificações (UTF-8, UTF-16, Windows-1252), índice esparso e trechos, com arquivos gerados no próprio teste.
