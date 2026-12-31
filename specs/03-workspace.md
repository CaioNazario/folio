# 03 · Workspace

O workspace é um diretório no modelo de vault, marcado por uma pasta oculta `.folio/`. Esta spec cobre a estrutura de diretórios (workspace, projetos, pastas), a abertura e as operações sobre diretórios. Quais arquivos são documentos e como eles aparecem é da spec 04; o escaneamento e as mudanças externas, da spec 05.

## Modelo

```plain
~/Documents/Folio/              ← WORKSPACE
├── .folio/                     ← reservado ao Folio
│   ├── folio.db                   banco do workspace (spec 02)
│   ├── tmp/                       temporários (spec 01)
│   └── lock                       lock da janela (spec 01)
├── Faculdade/                  ← PROJETO
│   ├── TCC/                    ← pasta
│   │   ├── Trabalho.pdf
│   │   └── Trabalho.docx
│   └── Disciplinas/            ← pasta
├── Trabalho/                   ← PROJETO
│   └── Contrato.docx
└── leia-me.pdf                 ← documento sem projeto
```

| Termo | Definição |
|---|---|
| Workspace | O diretório raiz, com `.folio/` |
| Projeto | Diretório de primeiro nível do workspace. Não há cadastro: se o diretório existe na raiz, é um projeto, mesmo vazio |
| Pasta | Qualquer diretório dentro de um projeto, mesmo vazio |
| Sem projeto | Os documentos soltos na raiz do workspace. O Folio nunca esconde um documento |

O banco guarda só o extra (ícone aqui, favorito na spec 06). A hierarquia vem sempre do disco.

## O que não aparece

| Item | Por quê |
|---|---|
| `.folio/` | Reservado ao Folio |
| Diretórios ocultos (nome começando com `.`: `.git`, `.obsidian`...) | Convenção do sistema; o gerenciador de arquivos também os esconde por padrão |
| Link simbólico para diretório | Não é seguido: pode sair do workspace ou formar ciclo. Fica intacto no disco |
| Outro workspace dentro deste (um subdiretório com `.folio/`) | Ver "Workspace dentro de workspace" |

Os critérios para arquivos estão na spec 04 (lá, links simbólicos para arquivo aparecem só se o alvo está dentro do workspace).

## Abertura

### Primeira execução

Sem nenhum workspace no banco global, o app abre o diálogo de escolha da raiz:

- **Diretório default pré-selecionado:** `Folio/` dentro da pasta de documentos do sistema, que segue o idioma do sistema. No Linux, `XDG_DOCUMENTS_DIR` (lido de `~/.config/user-dirs.dirs`): `~/Documentos/Folio` num sistema em português, `~/Documents/Folio` num em inglês. Sem a variável, o fallback é `~/Documents/Folio`. No Android, ver "Workspace no Android"; o Windows é especificado com a versão Windows.
- O diálogo segue o idioma do sistema, como o resto do app (`Design/specs/11-i18n.md`).
- O usuário pode escolher outro diretório pelo seletor do sistema.
- **Só abre o que o usuário escolheu:** `open_workspace` e `create_workspace` não aceitam qualquer caminho vindo do WebView. O Rust confere cada um antes de criar ou abrir qualquer coisa (`PathNotChosen` se não passar) e só aceita:
  1. o diretório padrão, que o próprio Rust calcula (`get_default_workspace_dir`);
  2. a raiz de um workspace já registrado no banco global;
  3. a pasta que o usuário escolheu no seletor do sistema, aberto pelo Rust pelo command `pick_workspace_dir` (o WebView não abre o seletor da raiz e só recebe o caminho de volta, para mostrar);
  4. o ancestral que o próprio core ofereceu num `NestedWorkspace`, concedido quando o erro é devolvido.

  A escolha do seletor vale até o próximo seletor: um erro ("sem permissão") deixa tentar de novo sem escolher outra vez. Um script no WebView ainda pode chamar `pick_workspace_dir`, mas o usuário tem que escolher a pasta no diálogo do sistema, que o script não controla. No Android não há seletor: o fluxo usa só o diretório padrão.
- No Android o caminho não é exibido nem há seletor: o cartão mostra só um texto dizendo que o Folio guarda cópias dos documentos importados (`Design/specs/12-android.md`, "Escolha do workspace").
- O default é criado só quando o usuário confirma.
- **Projeto padrão:** quando o usuário confirma e a raiz não tem nenhum projeto (nenhuma subpasta visível), o core cria nela o projeto "Geral" ("General" em inglês), para o workspace novo não abrir vazio. O nome vem da interface, no idioma ativo, e o core o valida como qualquer nome digitado (`validate_name`): o backend continua sem devolver texto. Uma raiz que já tem projetos não ganha nenhum, e abrir um workspace que já existe nunca cria nada. Se o nome já estiver ocupado por um arquivo, o projeto não é criado e o workspace abre normalmente.
- A escolha acontece no app, não no instalador, para funcionar igual com AppImage, AUR, .exe e Android.

### Ao iniciar o app

O Folio **não roda como root**: com `sudo`, os arquivos de `.folio/`, as conversões e os arquivos movidos ficariam com dono root na home do usuário, e o WebKit renderizaria documentos não confiáveis como root. Ao detectar `euid == 0`, o app escreve a recusa no stderr ("Folio does not run as root (sudo). Start it as your own user.") e sai com código 1, antes de abrir qualquer coisa. Vale no desktop; no Android o app já roda com o uid próprio.

Abre o último workspace aberto (`opened_at` mais novo no banco global, spec 02). No Android, abre o diretório padrão (ver "Workspace no Android").

**Workspace que não existe mais** (apagado, renomeado, disco desmontado): o app mostra "Workspace não encontrado: `<caminho>`", com "Tentar de novo" e "Escolher outro". O workspace **continua na lista**: um disco desmontado volta.

### Passos da abertura

1. **Confere que existe e é diretório.**
2. **Recusa raiz perigosa:** a raiz do sistema (`/`, escrita de qualquer jeito: `/..` e `/tmp/..` também, porque a comparação é pelo caminho canônico) e a própria home não podem ser workspace ("Escolha uma pasta dentro da sua home"). O escaneamento delas indexaria o sistema inteiro. Vem antes da checagem de permissão: a `/` nunca é gravável, mas o motivo de recusá-la é este.
3. **Confere que dá para ler e escrever** no diretório, e que nem todos os usuários da máquina podem escrever nele: um diretório com o bit `o+w` (como `/tmp`, com ou sem sticky) é recusado com `WorldWritableRoot`, porque outro usuário poderia plantar links e arquivos que o Folio varre, abre e converte ao lado.
4. **Recusa workspace aninhado:** procura `.folio/` nos ancestrais (ver abaixo). Só conta um `.folio/` que seja diretório de verdade: um link com esse nome, que o passo 5 recusaria, não faz do ancestral um workspace.
5. **Cria `.folio/`** se não existir. Vem antes do lock, que mora dentro dele. Se `.folio` já existe, tem que ser um diretório de verdade: um link simbólico (absoluto ou relativo) é recusado com `UnsafeStateDir`, sem criar nem apagar nada no alvo, porque a abertura esvazia `.folio/tmp/` e grava o banco ali. O mesmo vale para `tmp`, `lock` e `folio.db` dentro dela: um deles ser link também é recusado, antes do lock.
6. **Pega o lock** de `.folio/lock` (spec 01; no Android, o lock fica no armazenamento interno do app, spec 02). Se outra instância já estiver com ele, não abre. Abrir de novo o workspace que este processo já tem aberto (recarregar o webview, o StrictMode em dev) não pega o lock outra vez: reaproveita o aberto, sem reescanear, e nunca dá `WorkspaceInUse`. Só depois do lock o Folio cria ou **esvazia `.folio/tmp/`** (spec 01).
7. **Abre o banco** (spec 02) e lê ou cria a identidade do workspace (tabela `meta`).
8. **Registra no banco global:** insere o workspace ou atualiza `opened_at`.
9. **Escaneia** (spec 05).

### Workspace dentro de workspace

É proibido, nos dois sentidos:

- **Escolhido dentro de um workspace** (um ancestral tem `.folio/`): bloqueia com "Esta pasta está dentro do workspace `<ancestral>`", e oferece abrir o ancestral.
- **Escolhido contendo um workspace** (um descendente tem `.folio/`): o escaneamento encontra o `.folio/` do descendente e **não entra** naquele diretório. Ele aparece na árvore como pasta bloqueada, com "Esta pasta é outro workspace" e a ação "Abrir este workspace". Nada é escondido em silêncio, e o `.folio/` do outro workspace nunca é tocado.

O segundo caso não bloqueia a abertura: o descendente pode surgir depois (um workspace copiado para dentro de um projeto), e bloquear o workspace inteiro por isso seria pior.

### Trocar de workspace

- Um workspace por janela, e a 0.1.0 tem uma janela só. Uma segunda execução do app foca a janela que já está aberta (`tauri-plugin-single-instance`).
- "Abrir/trocar workspace" lista os recentes do banco global e oferece escolher outro diretório. Trocar fecha o banco e solta o lock do workspace atual antes de abrir o novo. Voltar a um workspace que o próprio app ainda usa (uma leitura em segundo plano não terminou) reaproveita o que já está aberto, sem `WorkspaceInUse`, e o escaneia de novo sem apagar temporários, que podem estar em uso; o retorno recusa os mesmos links que a abertura. Se o banco do workspace não é mais o mesmo arquivo que foi aberto, o workspace é aberto do zero, mesmo que seja o atual.
- "Esquecer" tira um workspace da lista de recentes. Não toca no disco nem em `.folio/`.

### Workspace no Android

No Android o workspace fica, sempre que possível, em `Documents/Folio`, na pasta pública: sobrevive à desinstalação do app e aparece no gerenciador de arquivos, no computador e no `adb`. Não há seletor de pasta: o workspace é sempre o diretório padrão.

**Diretório padrão:**

| Situação | Diretório padrão |
|---|---|
| Android 11 ou mais novo, com "Acesso a todos os arquivos" | `Folio/` na pasta Documentos pública, pelo caminho que o sistema informa (`Environment.getExternalStoragePublicDirectory(DIRECTORY_DOCUMENTS)`), nunca fixo no código |
| Android 11 ou mais novo, sem a permissão | `Folio/` na pasta de documentos privada do app (o `document_dir` do Tauri, `Android/data/app.folio.document/files/Documents/Folio`), que o sistema apaga ao desinstalar |
| Android 7 a 10 | A privada, sempre. O caminho antigo (`WRITE_EXTERNAL_STORAGE`, `requestLegacyExternalStorage`) não entra: não há aparelho para testar |

O estado do workspace (banco e lock) fica no armazenamento interno do app, nos dois casos (spec 02, `AppStorageStore`). A Entrada continua na `Download` privada do app.

**A permissão:** `MANAGE_EXTERNAL_STORAGE` ("Acesso a todos os arquivos"), declarada no `AndroidManifest.xml`. Ela mantém o core com caminhos; o SAF devolveria URIs `content://`. Custos aceitos:

- A Play Store restringe essa permissão. O Folio é distribuído por APK; se for para a loja, provavelmente passa para o SAF.
- Uma falha explorada no Folio alcança todo o armazenamento compartilhado, não só a pasta dele. Os limites de entrada das specs 01, 02, 04, 07 e 08 (banco não confiável, tamanhos, aninhamento, links simbólicos recusados) valem igual.
- A tela do sistema assusta; por isso o Folio explica o motivo antes (`Design/specs/12-android.md`, "Acesso aos arquivos").

**Como o Rust sabe da permissão:** a checagem (`Environment.isExternalStorageManager()`) e a tela do sistema vivem no Kotlin. Um plugin Tauri do próprio app (classe `FolioPlugin` em `gen/android`, registrada pelo `src-tauri` com `register_android_plugin`) responde ao Rust pelo `run_mobile_plugin`:

- `storageAccess`: o estado (`granted`, `denied` ou `unsupported`, este abaixo do Android 11) e, só com `granted`, o caminho da pasta Documentos pública.
- `requestStorageAccess`: abre `Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION` com `package:app.folio.document` e responde quando o usuário volta, com o estado novo.

O WebView nunca informa a permissão nem o caminho: ele chama os commands abaixo, e o Rust pergunta ao sistema em cada um.

| Command | Faz |
|---|---|
| `get_storage_access` | Devolve `StorageAccess`: `Granted`, `Denied` ou `Unsupported` (desktop e Android 7 a 10) |
| `request_storage_access` | Abre a tela do sistema e devolve o `StorageAccess` de quando o usuário volta |
| `migrate_to_public_workspace` | Com a permissão, aplica a migração (abaixo) e devolve `Moved`, `PublicNotEmpty` ou `NothingToMove`. Sem ela, falha com `StorageAccessDenied` |
| `get_default_workspace_dir` | Segue a tabela do diretório padrão |

**Ao iniciar:**

1. O app pergunta `get_storage_access`.
2. `Denied`: mostra a tela da permissão, a cada início enquanto ela faltar. "Agora não" segue com o diretório padrão privado nesta execução.
3. `Granted`, logo de cara ou ao voltar da tela do sistema: chama `migrate_to_public_workspace` e segue.
4. Abre o diretório padrão, se ele já é um workspace (tem `.folio/`); se não, mostra a escolha da primeira execução, com "Criar e abrir". O Android não usa o "último aberto": sem a permissão, negada ou retirada depois, abre a pasta privada; com ela, a pública. Os documentos de `Documents/Folio` nunca são apagados por isso, e voltam a aparecer quando a permissão volta.

**Migração** (core, com o lock do workspace privado; roda antes de qualquer workspace abrir):

- **Só migra se** existe um workspace privado (o diretório padrão privado, com `.folio/`) e a pasta pública `Documents/Folio` não existe ou está vazia. Se a pública tem qualquer coisa (sobra de uma instalação antiga, pasta do usuário), **não junta**: devolve `PublicNotEmpty`, o Folio abre a pública e o privado fica intacto. Sem workspace privado, devolve `NothingToMove`.
- **Copia e publica** (spec 01): com o lock do workspace privado, que esvazia o `.folio/tmp/`, a árvore dele (com `.folio/trash/`) é copiada para uma pasta oculta `.folio-migrate-*` ao lado de `Documents/Folio`, no mesmo sistema de arquivos do destino. Cada arquivo copiado é conferido contra a origem (tamanho e BLAKE3). Conferida a cópia, a pasta oculta vira `Documents/Folio` por rename sem substituir (uma `Documents/Folio` vazia é removida antes com `rmdir`, que falha se algo apareceu nela).
- **O estado vai junto:** o diretório `<dados do app>/workspaces/<chave>/` do privado é renomeado para a chave do público, então ids, favoritos, ícones, recentes e relações continuam. Um estado antigo na chave do público (de quando a pasta estava vazia) é descartado antes. O banco global esquece o caminho privado; o público entra nele ao abrir.
- **Só então** a origem privada é apagada.
- **Falhas:** qualquer erro antes da publicação apaga a pasta oculta e deixa o privado intacto; o erro sobe para a interface. Uma `.folio-migrate-*` que sobrou de uma tentativa interrompida é apagada na tentativa seguinte. Uma interrupção depois da publicação e antes de mover o estado deixa os documentos nos dois lugares: no próximo início a pública não está vazia, o Folio a abre com banco novo (perde favoritos e relações, nunca documentos) e o privado fica intacto.
- A migração não pede confirmação: ela é a consequência de "Permitir".

**Atualização do app:** com o mesmo identificador e a mesma chave de assinatura, a atualização não exige reinstalar, e a migração acontece no primeiro início com a permissão.

#### S10 · Armazenamento compartilhado do Android

**Bloqueia:** a implementação do workspace público no Android (store, migração e diretório padrão).

**Pergunta:** as garantias da spec 01 valem em `/storage/emulated/0/Documents`, que passa pelo FUSE do MediaProvider? E o plugin Kotlin registrado pelo próprio app funciona?

**Como testar**, no Redmi 12, com a permissão concedida:

1. Rodar os testes do módulo `integrity` do core, compilados para `aarch64-linux-android`, com o diretório temporário apontado para uma pasta em `Documents/` (`adb push` e `adb shell`). Observar se `renameat2` com `RENAME_NOREPLACE` funciona ou dá `NoAtomicSupport`, e o que `chmod` devolve.
2. Um `FolioPlugin` mínimo registrado pelo `src-tauri`, com `storageAccess`, chamado pelo Rust.

**Se `RENAME_NOREPLACE` não funcionar** lá, toda publicação no workspace público falha com `NoAtomicSupport`: a decisão volta ao mantenedor antes de qualquer código.

**Resultado (06 e 07/12/2026, Redmi 12, Android 15):** resolvido.

- Passo 1, rodado pelo `adb shell` (o uid do shell, que passa pelo mesmo FUSE do app): no `Documents/` público, o rename com `RENAME_NOREPLACE` funciona e recusa destino ocupado com `AlreadyExists`; publicar, mover por cópia e mover com sufixo também. O `flock` falha com `ENOSYS` e o modo dos arquivos não se mantém, o que confirma o `lock` e o banco no armazenamento interno (spec 02, `AppStorageStore`). No armazenamento interno os mesmos testes passam todos.
- Passo 2 (07/12/2026, APK de release): o `FolioPlugin`, registrado no próprio módulo do app (sem módulo Gradle separado), responde ao Rust. Sem a permissão, o Folio abre na pasta privada; com ela (concedida por `appops`), "Criar e abrir" cria o workspace em `Documents/Folio` público, com só `tmp/` em `.folio/` (banco e lock no armazenamento interno).
- Validação no aparelho (07/12/2026): com o uid do app, a migração copia, confere e publica `Documents/Folio` por rename sem substituir, apaga o privado e não deixa `.folio-migrate-*`; os recentes vêm junto. Reabrir com a permissão vai direto ao público, e desinstalar o app deixa os documentos lá.

## Operações em projetos e pastas

Todas seguem a spec 01: operação real no disco, sem sobrescrita, disco antes do banco.

| Operação | Onde | Observações |
|---|---|---|
| Criar projeto | Raiz do workspace | Diretório novo; nome já existente é erro |
| Criar pasta | Dentro de um projeto ou pasta | Idem; o pai resolve para dentro do workspace (spec 01, garantia 8) |
| Renomear | Projeto ou pasta | Rename sem sobrescrita; o pai resolve para dentro do workspace (spec 01, garantia 8); o índice atualiza o caminho de tudo que está dentro, numa transação |
| Mover | Pasta para outro projeto ou pasta; pasta para a raiz (vira projeto); projeto para dentro de outro (vira pasta) | Mover para dentro de si mesmo ou de um descendente é erro. Entre filesystems diferentes não é suportado na 0.1.0 (erro). O destino e o pai de origem resolvem para dentro do workspace (`OutsideWorkspace`, spec 01, garantia 8) |
| Excluir | Projeto ou pasta | Vai para a lixeira inteiro (spec 01). Para o índice, é o mesmo que o diretório sumir do disco (spec 05) |
| Associar ícone | Projeto ou pasta | Ver "Ícones" |

**Validação de nome** (criar, renomear), com a mensagem que a interface mostra:

- Vazio ou só espaços: "Digite um nome". Espaços nas pontas são removidos.
- Contém `/` ou o caractere nulo: "O nome não pode conter /".
- `.` ou `..`: "Nome inválido".
- Começa com `.`: "Nomes começando com ponto ficam ocultos". O diretório sumiria da interface.
- Mais de 255 bytes em UTF-8: "Nome longo demais".
- Já existe no destino: "Já existe um item com esse nome" (spec 01, sem sufixo automático).

## Ícones

- Um projeto ou pasta pode ter um ícone, escolhido numa lista fechada de ícones Lucide definida pelo frontend (`Design/specs/03-sidebar.md`, "Ícone de projeto e pasta"). O core guarda o nome do ícone como texto e não o valida; nome desconhecido é exibido como a pasta padrão.
- Tabela `icons`: `path` (`RelativePath` do diretório, chave primária) e `icon` (texto). Migração desta spec.

**Diretórios não têm id estável.** Só documentos têm (spec 04). Tudo que o banco liga a um diretório (ícone, favorito na spec 06) usa o caminho:

- Renomear ou mover pelo Folio atualiza o caminho dessas ligações na mesma transação do índice.
- Renomear ou mover por fora do Folio perde a ligação: o diretório volta ao ícone padrão. O diretório e os documentos dentro dele ficam intactos.
- Excluir pelo Folio tira do diretório, na mesma transação do índice, o ícone e o favorito dele e dos diretórios de dentro: um diretório novo com o mesmo nome começa limpo. Enquanto o item está na lixeira (spec 11), as linhas ficam sob o caminho reservado `.folio-missing/<id do item>`, que a interface não mostra e o escaneamento não remove.
- Restaurar devolve o ícone e o favorito ao lugar onde o diretório voltou, também com outro nome ou na raiz. A restauração nunca sobrescreve uma pasta, então um ícone ou favorito que ainda esteja nesse lugar é de uma pasta que sumiu por fora, e é removido antes. Apagar o item de vez (à mão, ao esvaziar a lixeira ou depois de 30 dias) remove essas linhas.

## Erros

| Erro | Quando |
|---|---|
| `WorkspaceNotFound` | O diretório não existe ou não é diretório |
| `PermissionDenied` | Não dá para ler ou escrever no diretório |
| `PathNotChosen` | O caminho de `open_workspace` ou `create_workspace` não é o padrão, nem de um workspace registrado, nem o escolhido no seletor (nada é criado nem aberto) |
| `ForbiddenRoot` | `/` ou a home |
| `WorldWritableRoot` | O diretório tem o bit `o+w`: qualquer usuário da máquina pode escrever nele (o erro traz o caminho) |
| `NestedWorkspace` | Um ancestral tem `.folio/` (o erro traz o caminho do ancestral) |
| `UnsafeStateDir` | `.folio`, `tmp`, `lock`, `folio.db` ou `trash` do workspace é um link simbólico (o erro traz o caminho do link) |
| `InvalidName` | Falha na validação de nome (o erro traz o motivo) |
| `OutsideWorkspace` | O pai (criar, renomear) ou o destino (mover) de uma pasta resolve para fora do workspace ou para dentro de `.folio/` |
| `MoveIntoItself` | Destino é o próprio diretório ou um descendente |
| `StorageAccessDenied` | `migrate_to_public_workspace` sem a permissão "Acesso a todos os arquivos" (Android) |

Mais os da spec 01 (`AlreadyExists`, `WorkspaceInUse`...).

## Critérios de aceite

- [x] Na primeira execução, o diálogo vem com `Folio/` dentro do `XDG_DOCUMENTS_DIR` pré-selecionado (`~/Documentos/Folio` num sistema em português), e `~/Documents/Folio` sem a variável.
- [x] Abrir um diretório sem `.folio/` cria `.folio/`, `.folio/tmp/` e o banco; abrir de novo reaproveita os três.
- [x] Todo diretório de primeiro nível é um projeto, inclusive vazio; `.folio/`, ocultos e links simbólicos para diretório não aparecem.
- [x] Diretório dentro de um workspace não abre e o erro aponta o ancestral.
- [x] Workspace contido em outro aparece como pasta bloqueada e seu `.folio/` não é lido nem alterado.
- [x] `/` e a home são recusados como workspace.
- [x] Workspace que sumiu mostra o aviso e continua na lista de recentes.
- [x] Criar, renomear e mover nunca sobrescrevem; nome inválido é recusado com o motivo.
- [x] Mover um diretório para dentro de si mesmo é recusado.
- [x] Renomear ou mover pelo Folio preserva o ícone e atualiza o caminho de todos os documentos dentro, numa transação.
- [x] Excluir manda o diretório inteiro para a lixeira.
- [x] Trocar de workspace solta o lock do anterior.
- [x] S10 resolvido no aparelho antes do código do workspace público no Android.
- [x] No Android 11+ com a permissão, o diretório padrão é `Documents/Folio` público; sem ela, e sempre no 7 a 10, é a pasta privada do app.
- [x] Ao conceder a permissão, o workspace privado vai para `Documents/Folio` com ids, favoritos e lixeira, e a origem só é apagada depois da cópia conferida.
- [x] Uma `Documents/Folio` que já tem algo não é juntada: o Folio a abre e o privado fica intacto.
- [x] Uma falha na cópia deixa o workspace privado intacto.
- [x] Desinstalar o app não apaga os documentos de `Documents/Folio`.
