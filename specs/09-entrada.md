# 09 · Entrada e importação

Duas maneiras de um documento entrar no workspace:

- **Entrada:** a visão dos documentos da pasta Downloads, com atualização ao vivo, de onde o usuário **move** o que quer guardar.
- **Importação:** trazer documentos de qualquer lugar do disco, pelo seletor de arquivos ou arrastando para a janela, **copiando** para o workspace.

Nenhuma das duas está desenhada no protótipo, exceto os botões de importar (`Design/specs/10-known-issues.md`, item 5). A interface segue a regra do que as specs não cobrem: tokens, componentes e ícones existentes, nenhuma linguagem visual nova.

## Entrada

A Entrada mostra os documentos da pasta Downloads sem transformá-la em workspace: o Folio não cria `.folio/` lá e não guarda nada dela no banco do workspace.

### Pasta da Entrada

- **Padrão:** `XDG_DOWNLOAD_DIR` (lido de `~/.config/user-dirs.dirs` pelo `download_dir` do Tauri, como a pasta de documentos da spec 03), com fallback `~/Downloads`.
- Guardada no banco global, na preferência `inbox.location` (spec 02): é o único caminho absoluto fora da lista de workspaces, porque pertence à máquina, não ao workspace.
- O usuário pode trocar a pasta pelo cabeçalho da Entrada ("Trocar pasta"). O seletor de pasta abre no Rust (`pick_inbox_dir`, que concede o caminho escolhido), como o de workspace (spec 03): o backend só guarda como pasta da Entrada o diretório padrão, o que o usuário acabou de escolher no seletor ou o que já está guardado no banco global. Qualquer outro caminho, como um que o WebView inventasse, é recusado com `PathNotChosen`. A concessão vale até a próxima escolha, para permitir tentar de novo. No Android não há seletor, e a pasta continua sendo a padrão.
- **Pasta que não existe:** a Entrada mostra "Pasta não encontrada: `<caminho>`", com "Escolher pasta".
- **Pasta dentro do workspace aberto** (ou a própria raiz dele, comparando o caminho por componentes): a Entrada some da sidebar. Aqueles documentos já estão no workspace, e mostrá-los duas vezes confundiria.

### O que aparece

- **Só o primeiro nível** da pasta, sem entrar em subpastas: Downloads costuma ter pastas extraídas de ZIPs, com centenas de arquivos que não foram baixados como documento.
- **Só documentos**, com as regras da spec 04: os quatro formatos, documentos inválidos com aviso, protegidos por senha; ocultos e locks não aparecem. **Links simbólicos não aparecem:** a Entrada fica fora do workspace, então todo link é link para fora (spec 04), e mover um link daria um resultado diferente conforme o disco (mover o link no mesmo disco, copiar o conteúdo do alvo entre discos). Uma ação sobre um link que chegasse por um pedido direto falha como arquivo que sumiu (`InboxDocumentNotFound`).
- **Downloads em andamento não aparecem.** Os navegadores baixam para um nome temporário e renomeiam no fim; o Folio esconde:
  - arquivos com extensão de download em andamento: `.part` (Firefox), `.crdownload` (Chrome, Chromium, Brave, Edge), `.download` (Safari), `.partial`, `.opdownload` (Opera);
  - o arquivo `X` enquanto existir ao lado um `X.part` ou `X.crdownload`: o Firefox cria o arquivo final vazio antes de terminar, e ele apareceria como documento inválido.
- **A listagem não lê arquivo grande inteiro:** ela confere a assinatura de cada arquivo (spec 04), e um PDF acima do limite (`MAX_DOCUMENT_BYTES`) não faz o teste de criptografia, que o leria inteiro: aparece como não protegido, e a pré-visualização mostra o `TooLarge` (spec 07). Nada do arquivo vai para o índice.
- **Arquivo que some durante a listagem** (o navegador o renomeia entre a leitura da pasta e a do arquivo) é pulado, sem falhar a listagem: o rename dispara o watcher, e o próximo lote mostra o nome novo.
- **Ordem:** o mais recente primeiro (`modified_at`), porque o que acabou de baixar é o que o usuário procura.

### Atualização ao vivo

- Um watcher do filesystem (crate `notify`, com o debouncer `notify-debouncer-full`) observa **só a pasta da Entrada**, sem recursão, enquanto o app está aberto.
- A cada lote de eventos (debounce de 500 ms), o core relista a pasta e avisa a interface por evento se a lista mudou em relação à última enviada; o evento leva a lista nova. Relistar um diretório é barato e evita interpretar evento por evento. Um erro ao relistar vai para o log, e a interface fica com a última lista.
- O download que termina aparece sozinho: o rename final do navegador dispara o watcher.
- Ao abrir o app, a Entrada é listada do zero; não há estado guardado entre execuções.

Dentro do workspace não há watcher (spec 05): a Entrada é a única pasta observada em tempo real.

### Identidade

Documentos da Entrada não estão em nenhum índice e não têm id estável. A interface se refere a eles pelo nome do arquivo, que é único dentro da pasta. Antes de qualquer ação, o core confere que o nome é um nome de arquivo simples (sem `/`, sem ser `.` ou `..`, o que tiraria a ação da pasta; senão, `InvalidName`) e que o arquivo ainda existe e não é link simbólico; se não existe, devolve `InboxDocumentNotFound` e relista.

### Ações

| Ação | Comportamento |
|---|---|
| Abrir | Abre no Reader (spec 07), como pré-visualização: não entra nos recentes, não guarda posição, não tem favorito nem conversão. O Reader recebe a origem do documento: um documento do workspace, pelo id, ou um arquivo da Entrada, pelo nome |
| **Mover para…** | Escolhe um projeto ou pasta do workspace e **move** o arquivo (nunca copia, para não existir duas versões do mesmo documento). Usa a operação de mover da spec 04: sem sobrescrita, sufixo em colisão; entre filesystems diferentes, cópia conferida por hash antes de remover a origem (spec 01). O documento entra no índice com id novo, e o toast confirma "Movido para Faculdade/TCC" |
| Mostrar na pasta | Spec 10 |
| Mover para lixeira | Vai para a Lixeira do Folio (spec 11), com `origin = inbox`; se a mudança falhar, o arquivo fica onde está. Exige workspace aberto: sem ele, a ação não aparece |

**Pré-visualização:** o core lê o arquivo direto da pasta da Entrada, com as regras de exibição da spec 07 (texto, HTML do Markdown e do RTF, bytes de PDF, DOCX e imagens, PDF em memória para ODT conforme a spec 16, senha de DOCX protegido). Tabelas, planilhas e EPUB não são pré-visualizados: o palco mostra "O Folio ainda não exibe este formato", com "Mostrar na pasta" (specs 12 e 14). O arquivo está fora do workspace, então um Markdown da Entrada não embute imagem local: ela vira o espaço reservado de imagem de fora do workspace, e uma imagem remota mantém o link. Os erros do leitor (`InvalidDocument`, `ReadFailed`, `PasswordRequired`, `WrongPassword`, `UnsupportedProtection`) levam o nome do arquivo no lugar do id. O limite de 128 MiB de leitura (`TooLarge`, spec 07) vale aqui também: a pré-visualização de um arquivo maior mostra o erro, sem ler o arquivo.

Na pré-visualização, "Voltar" leva à Entrada, e "Mover para…" e o menu Mais da Entrada tomam o lugar de Converter e Mais. Os links do documento não fazem nada: o core só os resolve para documentos do workspace. Mover o arquivo pré-visualizado abre o documento já no workspace; mandá-lo para a lixeira volta para a lista.

O Folio não altera, renomeia nem converte arquivos na Entrada: para converter, o documento precisa estar no workspace.

### Interface

- **Sidebar:** linha de navegação "Entrada" (`Design/specs/06-components.md`) no topo da área rolável, acima da Lixeira e dos Favoritos, com o ícone Lucide `inbox` e a contagem de documentos em texto discreto. Clique abre a Entrada na área principal.
- **Área principal:** uma view nova, com cabeçalho ("Entrada", o caminho da pasta em texto discreto e "Trocar pasta") e a lista num card (`Design/specs/06-components.md`): nome, marca do formato, tamanho e tempo relativo. Cada linha tem "Mover para…" e o menu Mais com as outras ações. "Trocar pasta" é um botão cheio. A linha inteira abre o arquivo, menos "Mover para…" e Mais: com o mouse em cima dessa área, ou ao apertá-la, o fundo é `--surf-2`, e o foco por teclado é o contorno de 2px `--accent`. Numa coluna de conteúdo abaixo de 600px, "inválido", o tamanho e o tempo vão para baixo do nome.
- **Vazia:** "Nenhum documento novo em Downloads."
- **Mover para…:** um dropdown com os projetos e as pastas do workspace, com o último destino usado no topo. A lista vem do core em profundidade, por nome, cada pasta antes das subpastas, e deixa de fora `.folio/`, pastas ocultas e links simbólicos, como a árvore.
- **Último destino:** guardado no banco do workspace, na tabela `last_destination` (uma linha só: o `RelativePath` da pasta), e atualizado a cada "Mover para…" e a cada importação que traz ao menos um documento (uma seleção só de arquivos ignorados ou já no workspace não o troca). Segue a pasta quando o Folio a renomeia ou move; um destino que não existe mais não aparece no topo.

### Android

A Entrada fica na pasta `Download` privada do app (o caminho que o Tauri dá como pasta de downloads). Ler a `Download/` pública passa por MediaStore/SAF e fica para depois.

### Abrir com o Folio (Android)

O Folio aparece em "Abrir com" do Android para todos os formatos que ele reconhece (spec 04: PDF, DOCX, MD, TXT, CSV, TSV, JPEG, PNG, XLSX, ODS, EPUB, RTF e ODT), e pode ser marcado como app padrão ("Sempre"), como qualquer visualizador.

- **Manifesto:** um `intent-filter` de `ACTION_VIEW` (categorias `DEFAULT` e `BROWSABLE`), nos esquemas `content` e `file`, com os tipos:
  - PDF e DOCX: `application/pdf`, `application/vnd.openxmlformats-officedocument.wordprocessingml.document`;
  - MD e TXT: `text/markdown`, `text/x-markdown`, `text/plain`;
  - CSV e TSV: `text/csv`, `text/comma-separated-values`, `application/csv`, `text/tab-separated-values`;
  - imagens: `image/jpeg`, `image/png`;
  - planilhas: `application/vnd.openxmlformats-officedocument.spreadsheetml.sheet`, `application/vnd.oasis.opendocument.spreadsheet`;
  - EPUB e RTF: `application/epub+zip`, `application/rtf`, `text/rtf`.
  - ODT: `application/vnd.oasis.opendocument.text`.

  `application/octet-stream` fica de fora: com ele o Folio apareceria para qualquer arquivo. Um documento que o app de origem manda com um tipo de outro formato (um CSV como `text/plain`) chega mesmo assim, porque o formato vem da extensão. A `MainActivity` é `singleTask`: com o Folio aberto, o arquivo chega à mesma janela.
- **Ponte:** a `MainActivity` guarda a URI do intent (na abertura e em `onNewIntent`) e a entrega à interface por uma interface JavaScript própria (`FolioAndroid.takeOpened()`, que devolve a URI e a esquece). Com o app já aberto, ela também dispara o evento `folio-open` na página. A interface só pega a URI com o shell montado, então um arquivo aberto antes de existir workspace espera a escolha dele.
- **Recebimento:** a URI vai ao command `receive_opened`, que a copia como na importação (`content://` para um temporário, com o nome do arquivo) e o core a publica **na raiz do workspace** (os documentos sem projeto, spec 03), com a cópia segura da garantia 2 (sufixo em colisão), e a indexa com id novo. O arquivo fica no workspace depois que o app fecha; a URI do Android não. A raiz não vira o último destino da importação: ninguém a escolheu.
- **Arquivo que já está no workspace** (um `file://` para um caminho dentro dele): não é copiado; o Folio abre o documento que já existe.
- **Abertura:** o documento abre no Reader, como uma importação de um arquivo só, e a árvore se atualiza. A gaveta fecha, se estiver aberta.
- **Arquivo que não é documento** (sem extensão de um formato reconhecido): não é copiado; o toast de erro diz "O Folio não abre esse formato". Um arquivo que o app de origem não deixa ler (sem permissão, um arquivo só na nuvem) dá o erro de acesso (`Unreadable`), não o de formato.
- **Fora daqui:** o desktop ("Abrir pelo sistema" no Linux, com o `.desktop` e o argumento de linha de comando) fica para depois.

## Importação

Para documentos que estão em qualquer lugar do disco: um pendrive, outra pasta, o anexo salvo por outro app.

- **Pelo seletor:** "Importar documento" (sidebar) e o card "Importar arquivos" (Home) abrem o seletor de arquivos do sistema (`tauri-plugin-dialog`), com seleção múltipla e filtro por todos os formatos reconhecidos (spec 04), com as extensões de cada um.
- **Arrastando:** soltar arquivos do gerenciador de arquivos na janela do Folio importa do mesmo jeito (evento de drag-and-drop do Tauri, que entrega os caminhos).
- **Destino:** depois da seleção, a mesma lista de destinos do "Mover para…", com o último destino usado no topo, num diálogo ("Importar para…"): uma seleção ou um arraste não têm botão onde ancorar um dropdown. Soltar os arquivos sobre um projeto ou pasta da árvore já define o destino, sem o diálogo.
- **Destino dentro do workspace:** o destino tem que resolver, depois de seguir os links simbólicos, para dentro da raiz do workspace (spec 01, garantia 8). Se não resolve, a importação inteira falha com `OutsideWorkspace` antes de copiar qualquer arquivo.
- **Copia, não move:** a origem pode ser um pendrive ou a pasta de outro app, e o Folio não mexe em arquivo fora do workspace sem o usuário pedir. A cópia segue a garantia 2 da spec 01: temporário, sincronização, publicação sem sobrescrita, sufixo em colisão.
- **Arquivos que não são documento** na seleção são ignorados, e o toast avisa: "2 arquivos ignorados: o Folio não abre esse formato".
- **Arquivo que já está no workspace:** não é copiado; o toast avisa "Este documento já está no workspace" e o Folio o seleciona na árvore. Não é erro: numa seleção com vários arquivos, os outros seguem.
- **Arquivo que está na pasta da Entrada:** é movido, como no "Mover para…" da Entrada, para não existir duas versões.
- Ao terminar, os documentos importados entram no índice com ids novos; com um só, ele abre no Reader.
- **No Android:** o seletor de arquivos devolve URIs `content://`, não caminhos. O `src-tauri` abre cada uma pelo `tauri-plugin-fs` (só leitura), descobre o nome pelo arquivo aberto (o caminho para onde aponta o descritor, em `/proc/self/fd`) e copia o conteúdo para uma pasta temporária no cache do app, com esse nome. O core importa dali como de qualquer caminho, e a pasta temporária some ao fim da importação. Uma URI que não abre ou não tem nome (um arquivo virtual, como os da nuvem) conta à parte, como sem acesso, com toast próprio: "2 arquivos sem acesso: o app de origem não deixou o Folio ler". O core não muda: continua importando de caminho.
- **Resultado:** o core devolve um relatório com os documentos importados, quantos arquivos foram ignorados por não serem documento, quantos ficaram sem acesso (`unreadable`: o core deixa em 0; quem soma é o `src-tauri`, que é quem abre as URIs) e os caminhos dos que já estavam no workspace; a interface monta os toasts a partir dele. Um erro de disco num arquivo interrompe a importação, e os arquivos anteriores já importados ficam no workspace.

## Erros

| Erro | Quando |
|---|---|
| `InboxNotFound` | A pasta da Entrada não existe |
| `Unreadable` | O app de origem não deixou o Folio ler o arquivo (Android: sem permissão, arquivo só na nuvem). Sem dados: o motivo vai para o log |
| `OutsideWorkspace` | O destino de "Mover para…" ou da importação resolve para fora do workspace (spec 01, garantia 8): nada é movido nem copiado |
| `PathNotChosen` | O caminho de `set_inbox_dir` não é o padrão, nem o já guardado, nem o escolhido no seletor (nada é guardado) |
| `InboxDocumentNotFound` | O arquivo da Entrada sumiu antes da ação (carrega o nome do arquivo: ele não tem id) |

Mais os das specs 01 e 04 (`AlreadyExists`, `CopyMismatch`, `DocumentNotFound`...).

## Critérios de aceite

- [x] A Entrada lista os documentos do primeiro nível da pasta de downloads, do mais recente para o mais antigo, sem criar `.folio/` nem gravar nada lá.
- [x] Um download que termina aparece na Entrada sem ação do usuário.
- [x] Durante um download no Firefox e no Chrome, nem o arquivo temporário nem o arquivo final vazio aparecem.
- [x] "Mover para…" tira o arquivo da Downloads e o coloca no destino, inclusive entre filesystems, sem sobrescrever.
- [x] Abrir pela Entrada não cria recente nem posição.
- [x] A Entrada some quando a pasta de downloads está dentro do workspace aberto.
- [x] Importar pelo seletor e arrastando copia para o destino; a origem fica intacta.
- [x] Importar ignora arquivos que não são documento e avisa quantos.
- [x] Importar um arquivo da pasta da Entrada move, em vez de copiar.
- [ ] No Android, "Abrir com" oferece o Folio para todos os formatos reconhecidos, e o arquivo aberto vai para a raiz do workspace e abre no Reader.
