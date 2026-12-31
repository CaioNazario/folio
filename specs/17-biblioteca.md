# 17 · Biblioteca

A Home mostra todos os documentos do workspace com capa, autor, assunto, idioma e progresso de leitura, e deixa pesquisar e filtrar por esses dados. Esta spec cobre os dados: a listagem, os filtros e as capas. A aparência está em `Design/specs/04-home.md`.

Vale para todos os formatos. Um documento sem algum dado aparece do mesmo jeito, sem ele: a biblioteca nunca esconde um arquivo por falta de metadado.

## O documento da biblioteca

`LibraryDocument` reúne o índice (spec 04), o cache de metadados e o estado de leitura (spec 06):

| Campo | De onde |
|---|---|
| `id`, `path`, `name`, `format`, `valid`, `protected`, `size`, `modifiedAt` | O `Document` do índice |
| `title` | O título dos metadados, aparado; vazio ou ausente, o nome do arquivo sem a extensão |
| `section` | Só no MD: o texto do primeiro título de nível 2 solto no corpo (o de dentro de citação ou de lista não conta), para a prévia; vazio nos outros formatos ou sem seção. Lido junto com os metadados e guardado em `extra` (`folio:section`), sem aparecer na interface |
| `author` | O autor dos metadados, aparado; em branco, vazio |
| `subjects` | O assunto e as palavras-chave, aparados, sem vazios e sem repetidos (ignorando maiúsculas) |
| `language` | `extra.language`, como o arquivo declara, aparado; em branco, vazio |
| `documentDate` | A criação declarada no documento; num livro, a publicação |
| `project` | O projeto, ou vazio na raiz do workspace |
| `openedAt` | O último acesso, quando está em `recent_documents` |
| `progress` | De 0 a 1, ou vazio (ver "Progresso") |

**Idioma:** o EPUB já grava `extra.language` (spec 14). O DOCX e o XLSX passam a gravar o `dc:language` do `core.xml`, e o PDF, o `/Lang` do catálogo, na mesma chave.

### Metadados sem espera

A listagem **nunca lê arquivos**: usa só o que já está em `document_metadata`. Um documento ainda sem cache, ou com o cache velho, aparece com o nome do arquivo e sem os outros dados.

1. Depois do escaneamento (spec 05), o core extrai em segundo plano os metadados que faltam ou envelheceram, um arquivo por vez, sem segurar o lock do banco durante a leitura.
2. A cada lote, no máximo uma vez por segundo, emite `library-changed`, e a interface pede a lista de novo.
3. Um arquivo que falha (corrompido, grande demais, em pânico no leitor) não para a fila: vai para o log e só é tentado de novo quando mudar ou quando a versão da extração subir. Um arquivo que não abre (sem permissão, por exemplo), ou uma falha do banco, não é marcado: o problema não está no conteúdo, e a abertura seguinte tenta de novo. A tentativa é gravada antes da leitura, porque um arquivo que estoura a pilha ou a memória derruba o app sem deixar erro: uma leitura interrompida é repetida na abertura seguinte e, depois de duas, o arquivo é pulado até mudar ou até a versão da extração subir.

**Quando a fila roda:** depois do escaneamento e, com o app aberto, sempre que o índice registra um documento novo ou alterado (reconciliação, importação, Entrada, conversão, restauração da lixeira). Mover e renomear também pedem: o cache é do documento e continua valendo, mas uma passada pode ter procurado no caminho antigo um arquivo ainda não lido, mesmo tendo terminado antes de o índice mudar. Durante um lote de escritas no índice nenhuma passada começa: os pedidos viram um só, no fim dele. Um arquivo que mudou no disco e ainda não foi reindexado é pulado, e é lido depois de reindexado. Há no máximo uma passada por vez; o que chega durante uma passada é lido por uma única passada extra, no fim dela. Sem nada a ler, a passada custa uma consulta, não grava nada e não emite `library-changed`. Um arquivo que não abriu (item 3) também é tentado de novo na passada seguinte.

Trocar de workspace ou fechar o app interrompe a fila, e o workspace que saiu não recebe outra passada. Se o app voltar a ele enquanto ainda o usa (spec 03), volta a receber passadas.

### Progresso

| Posição salva (spec 06) | Progresso |
|---|---|
| Fração (MD, TXT, RTF) | A própria fração |
| Página (PDF, DOCX, ODT) | Página sobre o total de páginas |
| Capítulo e fração (EPUB) | (capítulo − 1 + fração) sobre o total de capítulos |
| Linha ou aba (tabelas) | Vazio |

Sem um total confiável, o progresso é vazio. No DOCX e no ODT, o total só vale quando está gravado no arquivo: um total estimado pelo Folio não é o da paginação do Reader e daria "100%" na primeira página. O cache de metadados guarda se o total foi estimado (`folio:pagesEstimated`, em `extra`, que não aparece na interface); uma entrada de DOCX ou ODT sem essa marca é relida.

## Pesquisa e filtros

É uma busca diferente da busca da sidebar (spec 06), que continua por nome de arquivo. Aqui o texto procura também nos metadados, e o resultado é a biblioteca filtrada. As duas usam a mesma normalização (`folio_normalize`: sem acento e sem diferenciar maiúsculas).

`LibraryQuery`:

| Campo | Efeito |
|---|---|
| `text` | Todas as palavras precisam aparecer, em qualquer ordem |
| `scope` | Onde o texto procura: `all` (título, nome, autor e assuntos), `title` (título e nome), `author`, `subject`, `description`, `publisher` ou `language` (o nome da língua, enviado pela interface no idioma dela). A descrição é `extra.description` e, no DOCX, no XLSX e no ODF, também `extra.comments`; a editora é `extra.publisher`. Sem o campo, vale `all` |
| `languageNames` | Do código da língua principal (`pt`) para o nome no idioma da interface ("português"), usado pelo escopo `language`. Sem nome para a língua, o texto é comparado com o que o arquivo declara |
| `authors`, `subjects`, `languages`, `formats`, `projects` | Valores escolhidos em cada filtro |
| `yearFrom`, `yearTo` | Intervalo de anos, inclusivo; cada ponta é opcional |
| `modified` | Período da modificação: `any`, `last7Days`, `last30Days`, `thisYear` ou `earlierYears`, pelo `Clock` e no fuso local (ver "Modificado"). Combina com o intervalo de anos |

- **Dentro de um filtro, os valores somam** (qualquer um dos autores); **filtros diferentes se combinam** (o autor e o idioma).
- **Ano:** o de `documentDate`; sem ele, o de `modifiedAt`. O `documentDate` é lido em UTC, como é gravado, e o `modifiedAt`, no fuso local.
- **Idioma:** comparado pela língua principal. `pt`, `pt-BR` e `por` são o mesmo valor, `pt`. `und` (língua indeterminada, com ou sem escrita, como `und-Latn`) conta como sem idioma.
- **Modificado:** contado em dias de calendário no fuso local, com hoje. `last7Days` é hoje mais os 6 dias anteriores; `last30Days`, hoje mais os 29 anteriores; `thisYear`, o ano atual; `earlierYears`, os anos menores que o atual. Uma data no futuro entra em `last7Days` e `last30Days`, entra em `thisYear` só se for do ano atual e nunca entra em `earlierYears`.
- **Sem valor:** autor, assunto, idioma e projeto aceitam o valor vazio, `""`, que acha os documentos sem aquele dado. Nas contagens, esses documentos aparecem com o mesmo valor.

A resposta, `LibraryResult`, traz os documentos, do modificado mais recente para o mais antigo, e as **contagens** de cada filtro: os valores existentes com o número de documentos, contados com o texto e os **outros** filtros aplicados. Um valor escolhido continua na lista mesmo com contagem zero.

O filtro roda em memória, sobre a lista já montada, que o core guarda até algo mudar. A ordenação por título ou autor depende do idioma da interface e fica no frontend.

## Capas

| Formato | Capa |
|---|---|
| EPUB | A imagem declarada no OPF: o item com `properties="cover-image"` (EPUB 3) ou o apontado por `<meta name="cover">` (EPUB 2) |
| PDF | A primeira página, renderizada com o hayro pelo mesmo caminho da conversão (spec 08) |
| JPEG, PNG | A própria imagem, com a orientação do EXIF aplicada (spec 13) |
| Outros | Sem imagem: a interface desenha o modelo do formato (`Design/v9/specs/04-previas.md`) |

- Sai em JPEG de qualidade 85, com até 480px de largura e 1440px de altura, sem ampliar: uma página ou imagem muito comprida é reduzida inteira, sem corte, e fica mais estreita que 480px.
- **Sem capa** também para documento protegido ou inválido, EPUB sem capa declarada, imagem de capa em outro formato (SVG, GIF, WebP), arquivo acima dos limites da spec 07 ou ilegível. Nada disso é erro para a interface.
- **Uma geração por vez**, fora da thread principal: a renderização de um PDF custa memória.

### Cache

Em `covers/`, dentro do estado do workspace: `.folio/covers/` no desktop e, no Android, ao lado do `folio.db` interno (spec 02, "`WorkspaceStore`"). É derivado: apagar a pasta só faz as capas serem geradas de novo.

- O nome do arquivo tem o id do documento, o tamanho e o `modified_at`; quando um deles muda, a capa é refeita e a antiga sai.
- Documento de formato sem capa, protegido ou inválido, pelo que diz o índice, é respondido antes do cache e da fila, sem gravar nada.
- O tamanho e o `modified_at` do nome são os do índice, e a capa só é lida, desenhada ou guardada quando o arquivo no disco confere com eles. Se diferem, a resposta é "sem capa", sem gravar: o índice alcança e a tela pede de novo. A conferência se repete ao chegar a vez na fila e depois do desenho, antes de guardar; assim o resultado de uma versão velha não é guardado nem apaga o da nova.
- O arquivo do documento segue a regra da listagem: arquivo comum, ou link que leva a um dentro do workspace. Um link que sai dele não tem capa.
- "Sem capa" também é guardado, com um arquivo vazio, para não reler o documento a cada abertura. Uma falha de **leitura** do documento não é guardada: a tela recebe "sem capa" e o pedido seguinte tenta de novo.
- Só um arquivo comum é lido como entrada do cache, sem seguir link: um FIFO ou link plantado em `covers/` conta como não guardado, e o Folio não o lê, não grava por cima nem apaga.
- A gravação é atômica (spec 01), e uma falha ao gravar não impede devolver a capa. Depois do JPEG, o arquivo leva o BLAKE3 dele: um arquivo truncado ou alterado não passa na conferência, não chega à tela e a capa é refeita.
- **Marca de tentativa:** um arquivo hostil pode esgotar a memória e derrubar o app no meio de uma capa, e a biblioteca pede as mesmas capas a cada abertura. Antes de desenhar, o core deixa em `covers/` uma marca daquela versão do documento, que sai quando o desenho termina, com ou sem capa ou com erro de leitura. Depois de duas tentativas interrompidas, a resposta é "sem capa", sem tentar de novo, até o documento mudar. Se a marca não puder ser gravada, a capa é desenhada assim mesmo. Se a geração nem começa (a thread não pode ser criada), a marca sai, porque nada foi interrompido. Com alguma geração abandonada ainda rodando, a capa seguinte é desenhada sem marca: a abandonada pode derrubar o app, e a nova levaria a culpa junto. Qualquer coisa que já tenha o nome de uma marca (pasta, FIFO, link, mesmo quebrado) conta como tentativa, vista sem seguir link, e não é lida nem apagada. Fechar o Folio não conta: na saída normal do app, a marca do desenho em curso sai (a de um desenho abandonado fica) e nenhum outro começa. Ser encerrado pelo sistema conta.
- **Prazo:** alguns PDFs nunca terminam de desenhar, e uma thread não pode ser morta. Cada capa é desenhada numa thread própria, e quem espera desiste depois de 20 s: a resposta é "sem capa", a marca fica (conta como tentativa interrompida), o mesmo documento não é tentado de novo enquanto aquela geração rodar, e a fila segue. Se a geração abandonada terminar depois, a capa dela é guardada e a marca sai. Com 2 abandonadas ainda rodando, a capa seguinte espera até 20 s por uma vaga e só então responde "sem capa", sem marca; as que estão em cache continuam saindo. A geração leva só o arquivo e os dados de que precisa: não segura o workspace aberto nem a conexão do banco.
- Dois pedidos da mesma capa ao mesmo tempo desenham uma vez só, e uma capa em cache não espera a que está sendo desenhada.
- Ao abrir o workspace, depois do escaneamento, saem as capas e marcas de ids que não estão mais no índice. A de um documento ausente fica, porque ele continua no índice. Arquivos da pasta que não têm a forma do nome de uma capa ou marca não são apagados.
- `covers/` como link simbólico é recusado, como `trash/` (spec 03): o core não lê, não grava nem apaga através dele, e a biblioteca funciona sem cache.

## Commands

| Command | Recebe | Devolve |
|---|---|---|
| `query_library` | `LibraryQuery` | `LibraryResult`: documentos e contagens |
| `document_cover` | `id` | Os bytes do JPEG, ou vazio quando não há capa |

Evento: `library-changed`, sem dados. Os dois commands são assíncronos. Erros: `NoWorkspaceOpen` e `DocumentNotFound`.

## Fora do escopo

- Editar autor, assunto ou idioma pelo Folio.
- Pesquisar no conteúdo dos documentos.
- Capa escolhida pelo usuário e miniatura real de DOCX, ODT, planilhas e textos.

## Critérios de aceite

- [ ] Um workspace vazio devolve uma lista vazia; documentos ausentes não aparecem.
- [ ] Um documento sem metadados, protegido, inválido ou ilegível aparece com o nome do arquivo.
- [ ] A listagem responde sem abrir nenhum arquivo, e os metadados que faltam chegam depois, por `library-changed`.
- [ ] Um arquivo corrompido não interrompe a extração dos outros.
- [ ] DOCX com `dc:language` e PDF com `/Lang` mostram o idioma.
- [ ] O progresso segue a tabela; um DOCX sem total de páginas gravado não tem progresso.
- [ ] "sistemas distribuidos" acha "Sistemas Distribuídos" no assunto; com o escopo em autor, não acha.
- [ ] Dois autores somam; autor e idioma se combinam; `pt` e `pt-BR` contam como um idioma só.
- [ ] As contagens de um filtro consideram os outros filtros, e não ele mesmo.
- [ ] Os documentos sem autor são achados pelo valor vazio.
- [ ] Filtrar 50.000 documentos já carregados responde em menos de 100 ms.
- [ ] EPUB 2 e EPUB 3 com capa declarada, PDF, JPEG e PNG têm capa; uma foto girada pelo EXIF aparece em pé.
- [ ] Mudar o arquivo refaz a capa e remove a antiga; um documento sem capa não é relido a cada pedido.
- [ ] A capa de um documento que saiu do índice é removida na abertura seguinte.
- [ ] Apagar `covers/` não perde nada.
- [ ] `just check` verde.
