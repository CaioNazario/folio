# Segurança

Mapa dos riscos conhecidos do Folio e do que já está protegido. Não é spec: cada correção vira spec (ou atualiza a da área) antes do código, como o resto do projeto. Atualize este arquivo quando um risco for resolvido ou um novo aparecer.

Fontes: a revisão de código de 27/11/2026 (commit `5750d45`), que gerou as issues #2 a #20, e a revisão de 01/12/2026 (commit `2186811`), que conferiu o estado delas e acrescentou os itens marcados como **novo**.

## Modelo de ameaça

- **Não há elevação para root.** O Folio roda como o usuário, sem setuid, sem `sudo`, sem serviço do sistema nem subprocessos, e o `install.sh` só escreve na home. O teto de um ataque é o que o próprio usuário pode fazer.
- **O risco real é o "deputado confuso":** uma entrada maliciosa (um documento, uma pasta compartilhada, um `.folio/` plantado, script no WebView) levar o Folio a ler, escrever, apagar ou enviar algo que o usuário não pediu, com as permissões dele.
- **Entradas não confiáveis:**
  - o conteúdo dos documentos (PDF, DOCX, MD, TXT);
  - pastas compartilhadas, sincronizadas, pendrives e arquivos extraídos (links simbólicos, `.folio/` e banco de outra pessoa);
  - a pasta Downloads, que o inbox indexa sozinho;
  - no Android, os arquivos que outros apps mandam pelo "Abrir com";
  - as dependências (cadeia de suprimentos).
- **O WebView é a fronteira mais sensível:** script rodando nele pode chamar todos os commands do Tauri.

## O que já está protegido

- **Caminhos vindos da interface:** o `RelativePath` recusa caminho absoluto, vazio, `..`, `.` e o que estiver dentro de `.folio/`. Nomes digitados passam pelo `validate_name`.
- **Nomes vindos de dentro dos documentos não são usados para escrever:** as imagens extraídas para MD se chamam `imagem-N.ext`, então não há *zip slip*. O derivado herda o nome do original, que vem do disco.
- **Nada é sobrescrito:** a escrita é atômica, por temporário com nome aleatório e `rename` sem substituir (spec 01). Mesmo desviado, o Folio só cria arquivos novos, com as extensões dele, que não executam.
- **Pastas que são links simbólicos** ficam fora da árvore e do escaneamento (`workspace/listing.rs`, `indexing/disk.rs`).
- **CSP rígida** (`tauri.conf.json`):
  - `script-src 'self'`, sem `unsafe-inline` nem `unsafe-eval`;
  - `connect-src` só para o IPC;
  - `object-src`, `frame-src`, `base-uri` e `form-action` desligados.
- **MD sanitizado** pelo ammonia no core antes de virar HTML.
- **Links externos** só saem do app para `http`, `https` e `mailto` (`display/links.rs`).
- **SQL parametrizado:** os `format!` montam só nomes fixos de tabela e coluna.
- **Senhas e conteúdo decifrado** nunca vão para o disco nem para o banco (spec 04).
- **Parsers em Rust** são memory-safe. O pânico do `office-crypto` fica contido por `catch_unwind`, e por isso o projeto recusa `panic = "abort"`.

## Riscos abertos

Prioridade: **alta** = um arquivo ou pasta maliciosa causa perda ou vazamento de dados sem passo improvável do usuário; **média** = precisa de uma segunda condição (script no WebView, pasta compartilhada com escrita de terceiros); **baixa** = endurecimento, privacidade ou falha sem dano.

### Escrita e leitura fora do workspace

| Item | Risco | Prioridade | Estado em 01/12 |
|---|---|---|---|
| #2 | `.folio` que é link para outro lugar: abrir o workspace roda `remove_dir_all` em `<alvo>/tmp` e grava o banco no alvo | alta | aberto |
| #9 | Link simbólico para arquivo fora do workspace é seguido. Numa pasta sincronizada, `notas.txt -> ~/.ssh/id_ed25519` convertido gera uma cópia da chave dentro da pasta, que volta para quem plantou. "Copiar arquivo" e arrastar para fora entregam o alvo. Pede decisão (sinalizar, ignorar ou documentar) | alta | aberto, pede decisão |
| #10 | `move_from_inbox`: destino não conferido. **Já é command** (`commands/inbox.rs`). O diretório do inbox vem do backend, como a issue pedia, mas o `dest` continua sem conferência | média | metade resolvida |
| **novo** | O mesmo de #10 vale para **todo destino vindo da interface**: `move_document` (`documents/ops.rs`, o `ensure_movable` só olha o documento), `import_documents` e `move_from_inbox`. Um `dest` cuja pasta intermediária é um link para fora faz o core escrever fora do workspace. A interface não oferece essas pastas, então precisa de script no WebView. A correção é uma regra só, no core: o caminho canônico do destino tem que ficar dentro da raiz canônica | média | aberto |
| #11 | Link simbólico no inbox: no mesmo sistema de arquivos move o link; entre sistemas, copia o conteúdo do alvo | baixa | aberto |
| #16 | O escaneamento apaga, sem lixeira, qualquer arquivo do usuário que comece com `.folio-tmp-` | baixa | aberto |
| #15 | Workspace em pasta que todos podem escrever (`/tmp`) é aceito, abrindo espaço para corridas com links plantados | média | aberto |
| #17 | Rodar com `sudo` deixa arquivos do root na home e renderiza documentos como root; `/..` passa pela checagem de `/` | baixa | aberto |

### Documentos maliciosos (negação de serviço)

| Item | Risco | Prioridade | Estado em 01/12 |
|---|---|---|---|
| #3 | ZIP-bomba em DOCX: `read_to_end` sem limite derruba o app. O JSZip do docx-preview tem o mesmo problema no WebView | alta | aberto |
| #4 | PDF e DOCX são lidos inteiros, sem limite de tamanho, e copiados de novo no WebView. Ver também `notes/memoria.md` | média | aberto |
| #5 | XML aninhado demais em DOCX estoura a pilha. Isso aborta o processo e não dá para conter | alta | aberto |
| **novo** | O inbox indexa a pasta Downloads sozinho: qualquer download é lido e interpretado sem o usuário abrir nada, o que torna #3, #4 e #5 alcançáveis só de baixar um arquivo | agrava os acima | aberto |

### WebView e commands

| Item | Risco | Prioridade | Estado em 01/12 |
|---|---|---|---|
| #8 | O DOCX vira HTML pelo docx-preview sem sanitizador: a CSP é a única barreira, e nada falha se alguém afrouxá-la. Falta guarda de navegação no Rust e teste que trave a CSP. O `style-src 'unsafe-inline'` permite injetar CSS (sem rede para vazar) | média | aberto |
| #7 | `follow_link` abre qualquer URL `http`, `https` ou `mailto` sem confirmar e com qualquer id de documento: é o canal de vazamento de um script no WebView (`https://atacante/?d=<conteúdo>`) e serve a phishing | média | aberto |
| #6 | `open_workspace` e `create_workspace` aceitam qualquer caminho vindo do WebView; o `create` ainda roda `create_dir_all` | média | aberto |

### Estado do workspace

| Item | Risco | Prioridade | Estado em 01/12 |
|---|---|---|---|
| #12 | O `folio.db` de um workspace compartilhado é confiado: triggers e views dele rodam. Falta `trusted_schema = OFF` e `SQLITE_DBCONFIG_DEFENSIVE` | baixa | aberto |
| #14 | `.folio/` e `folio.db` nascem com a umask padrão: outros usuários da máquina leem nomes, recentes e favoritos | baixa | aberto |
| #13 | Derivados e arquivos movidos por cópia nascem `0600` e perdem o mtime. É mais restrito, não vaza, mas quebra pasta compartilhada (também em `notes/derivados-permissao-0600.md`, onde o mantenedor decidiu não tratar em 29/11) | baixa | aberto |

### Release e dependências

| Item | Risco | Prioridade | Estado em 01/12 |
|---|---|---|---|
| #20 | A CI não audita dependências (`cargo deny`/`cargo audit`, `npm audit`, Dependabot) | média | aberto |
| #18 | O workflow de release tem `contents: write` no job inteiro, inclusive no `npm ci`, e actions fixadas por tag mutável | média | aberto, **revisar o texto**: a release mudou depois (`ci(release): keep only the build on main`) |
| #19 | A release sai sem checksum nem assinatura | média | aberto, **revisar o texto**: a issue fala em AppImage, `.deb` e `.rpm`; hoje se instala também pelo binário da `main` com o `install.sh` |

### Android (novo)

| Risco | Prioridade |
|---|---|
| A activity do "Abrir com" é exportada: qualquer app pode mandar arquivos para o inbox. No máximo enche o inbox e alimenta os riscos de documento malicioso acima | baixa |
| O build de debug é `debuggable` e deixa ler os dados do app via `run-as`. Normal no debug; a release precisa sair sem isso (é o padrão, conferir quando houver release Android) | baixa |
| A lixeira não existe no Android, então excluir falha em vez de apagar de vez (`integrity/trash.rs`). Seguro, mas registrado para não virar exclusão definitiva por engano | — |

### Privacidade

| Risco | Prioridade |
|---|---|
| Os logs do debug guardam caminhos e URIs de documentos (Linux: arquivo do `tauri-plugin-log`; Android: `logs/Folio.log` e logcat) | baixa |

## Ordem sugerida

1. #2, #3, #5: o arquivo ou a pasta maliciosa causa dano sozinho.
2. Validação de destino no core (o item novo, que fecha #10 junto) e a decisão de #9.
3. #20: barato, e pega o que ninguém está olhando.
4. #7 e #8: fecham o caminho de um script no WebView até a rede.
5. O resto, junto com a área que cada um toca.
