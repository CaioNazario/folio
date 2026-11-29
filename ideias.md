# Ideias para depois da 0.1.0

Comportamentos que apareceram durante o desenvolvimento e ficaram fora da 0.1.0. **Nada aqui é spec:** não implemente a partir deste arquivo. Ao fechar a 0.1.0, cada ideia é analisada e vira spec, ou é descartada.

Cada ideia diz de onde veio, o que já existe e o que falta decidir.

## Arrastar para mover, dentro do app

**De onde veio:** aceite da spec 09 (28/11/2026). Ao testar a importação, a expectativa foi arrastar dentro do próprio Folio.

**Em parte, já é spec:** arrastar um documento da sidebar para uma pasta virou "Arrastar para mover" na spec 10 (28/11/2026). O que segue aqui é o resto.

**Ideia:**
- Arrastar uma linha da Entrada até um projeto ou pasta da árvore faz o mesmo que "Mover para…" (spec 09).
- Arrastar um projeto ou pasta até outra pasta move o diretório (`move_dir`, spec 03).

**O que já existe:** as operações de mover no core e o arraste dos documentos da sidebar (`useDocumentDrag`), que pode servir às duas linhas.

**A decidir:** se soltar sobre a raiz do workspace (fora de qualquer pasta) tira o documento do projeto.

## Destacar a pasta sob o arraste vindo de fora

**De onde veio:** aceite da spec 09 (28/11/2026). Ao arrastar arquivos do Nautilus para uma pasta da árvore, nada indica onde eles vão cair antes de soltar.

**Ideia:** enquanto arquivos de fora passam sobre um projeto ou pasta da árvore, a linha ganha um destaque de seleção (fundo ou sombra), que some ao sair dela ou ao soltar. Fora de uma pasta, nenhuma linha fica destacada e soltar abre o diálogo "Importar para…".

**O que já existe:**
- O Tauri emite `tauri://drag-over` com a posição do cursor, além do `tauri://drag-drop` que a importação já usa.
- `folderAt` (`src/features/inbox/dropTarget.ts`) já acha a linha sob um ponto.

**A decidir:** o token do destaque (o protótipo não tem estado de arraste) e se ele vale também para o arraste dentro do app (ver "Arrastar para mover, dentro do app").

## Converter um arquivo do disco pela Home

**De onde veio:** o card "Converter arquivo" da Home (`Design/specs/04-home.md`). Adiado em 28/11/2026. Em 29/11/2026 o card passou a converter documentos do workspace, achados pasta a pasta; o que segue aqui é converter um arquivo de **fora** do workspace.

**Ideia:**
1. O card abre o seletor de arquivos do sistema, filtrado pelos quatro formatos. Documentos que já estão no workspace continuam selecionáveis.
2. Um diálogo pergunta o formato de destino e a pasta onde salvar (a lista de destinos do "Mover para…", com o último destino no topo).
3. A conversão entra na fila de sempre (toast, cancelar, o derivado abre no fim).

**Regras:**
- O original nunca sai do lugar: não é movido nem copiado, nem quando está em Downloads. Só o derivado entra no workspace.
- Original do workspace: a relação `converted_to` é registrada. Original de fora: sem relação.

**A decidir:** imagens locais de um Markdown de fora do workspace (o mais simples é a regra da Entrada: viram o texto alternativo).

**Impacto conhecido:**
- A spec 08 diz "não há escolha de outro diretório", e isso mudaria.
- Os erros de conversão hoje levam só o id do documento e precisariam aceitar um caminho, como os erros do leitor já fazem (`DocumentRef`).

## O mesmo documento em mais de um lugar

**De onde veio:** importar de Downloads move o arquivo (spec 09), então não há como ter o mesmo documento em duas pastas.

**Opções:**
- **Tags** (preferida): o documento continua num lugar só e aparece em vários contextos. "Adicionar tag" está fora da 0.1.0.
- **"Copiar para…"** no menu Mais: cópia explícita para outro destino. O risco é ter duas versões que divergem sem aviso.

## Abrir pelo sistema ("preview")

**De onde veio:** o mantenedor, em 29/11/2026. Com o Folio definido como app padrão para documentos, abrir um arquivo pelo sistema (gerenciador de arquivos, navegador) o mostra direto no leitor. Hoje o app não recebe o arquivo dessa forma, e o `tauri-plugin-single-instance` que a spec 03 cita não está instalado.

**Ideia:**
- Aberto por um arquivo, o Folio mostra o documento no leitor com a **sidebar recolhida**, com o botão para mostrá-la de volta (o mesmo do layout, `Design/specs/02-layout.md`). Aberto pelo menu de apps, mostra a sidebar, como sempre.

**Recomendações para a spec:**

| Situação | Recomendação |
|---|---|
| Arquivo dentro do workspace | Abre como documento normal: entra nos recentes, guarda a posição, aparece selecionado na árvore |
| Arquivo fora do workspace (Downloads, pendrive, anexo) | Abre como a pré-visualização da Entrada: só leitura, sem recentes, com "Importar para…" |
| Folio já aberto | Foca a janela e abre o arquivo nela, sem segunda janela (`tauri-plugin-single-instance`) |
| Sem workspace ainda (primeira execução) | Mostra o arquivo mesmo assim; a escolha do workspace fica para quando a sidebar abrir |
| Virar app padrão | O `install.sh` registra o Folio para PDF, DOCX, MD e TXT (`MimeType` no `.desktop`); o usuário escolhe no sistema se ele é o padrão |
| Sidebar recolhida pelo botão, fora do preview | Não é lembrada: toda abertura normal mostra a sidebar |

**O que já existe:** a leitura de arquivo fora do workspace da pré-visualização da Entrada (`inbox_text_content` e afins, hoje presos à pasta da Entrada) e o botão de recolher a sidebar.

**A decidir:** se o core ganha uma leitura de arquivo externo genérica (por caminho) ou se reaproveita a da Entrada.

## Animação nos menus e no toast

**De onde veio:** pendência 18 de `Design/specs/10-known-issues.md`; adiada pelo mantenedor em 29/11/2026. Hoje dropdowns, menus de contexto, diálogos e o toast aparecem e somem na hora, como no protótipo.

**Ideia:** um fade curto (por volta de 120 ms) na entrada e na saída, com as durações de motion de `Design/specs/01-tokens.md`.

**A decidir:** a duração, se há também um leve deslocamento ou escala, e se vale para os diálogos.

## Sidebar em janelas estreitas

**De onde veio:** pendência 20 de `Design/specs/10-known-issues.md` ("a sidebar encolhe até 196px, mas não colapsa"); adiada pelo mantenedor em 29/11/2026, depois da 0.1.0. Hoje a sidebar pode ser recolhida à mão, pelo botão do header ou com `Ctrl+B` (`Design/specs/02-layout.md`, "Recolher a sidebar"); a janela tem largura mínima de 800px.

**Ideia:** decidir se o recolher manual basta ou se a sidebar recolhe sozinha abaixo de uma largura de janela.

**A decidir:** se recolhe sozinha; a partir de qual largura; se volta sozinha quando a janela alarga, e o que acontece se o usuário recolheu ou abriu à mão nesse meio-tempo.

## Arquivos do Android: importar, Download e abrir com o Folio

**De onde veio:** o mantenedor, em 29/11/2026, testando o build Android num Redmi 12. Importar o `boleto.pdf` falhou com "não foi possível abrir", e surgiram duas vontades: usar o workspace como pasta de download e deixar o Folio como app padrão para documentos.

**Por que não dá hoje:**
- O seletor de arquivos do Android devolve URIs `content://`, não caminhos, e o core só importa de caminho.
- O workspace padrão fica na pasta privada do app (`Android/data/com.caionazario.folio/files/Documents/Folio`), onde nenhum outro app grava desde o Android 11. O sistema também não tem "pasta padrão de download": cada app (navegador, WhatsApp, Gmail) salva onde quer, quase sempre no `Download/` público.
- A Entrada aponta para `Android/data/…/files/Download`, a pasta privada, e não para o `Download/` público.
- Abrir pelo sistema entrega o arquivo também como `content://`.

**Ideia:**
- **Importar e abrir com o Folio pelo mesmo caminho:** o `src-tauri` lê o `content://` (pelo `ContentResolver`, na `MainActivity` ou num plugin) e copia o arquivo para a Entrada ou para o destino escolhido. Daí em diante o core trabalha com caminho, como no desktop.
- **Abrir com o Folio:** `intent-filter` de `ACTION_VIEW` no `AndroidManifest.xml` para PDF, DOCX, MD e TXT, e o comportamento de "Abrir pelo sistema" (acima): fora do workspace, abre como a pré-visualização da Entrada, com "Importar para…".
- **Download no lugar da pasta padrão de download:** a Entrada observa o `Download/` público, que é o papel dela no Linux. O que o usuário baixa em qualquer app aparece na Entrada para importar.

**Em parte, já é spec:** importar pelo seletor no Android virou spec 09, "Importação" (29/11/2026): o `src-tauri` copia o `content://` para um temporário e o core importa de lá. O "abrir com o Folio" também virou spec 09, "Abrir com o Folio (Android)" (29/11/2026): o arquivo é copiado para a Entrada e abre na pré-visualização dela. Fica aqui a Entrada observar a `Download/` pública.

**O que já existe:** a importação e a pré-visualização da Entrada, que recebem caminho; o `file_paths.xml` do `FileProvider`, gerado pelo `tauri android init`.

**A decidir:**
- O acesso a pastas do usuário: "acesso a todos os arquivos" (`MANAGE_EXTERNAL_STORAGE`) com um seletor de pasta dentro do app, que mantém o core com caminhos mas é restrito na Play Store, ou SAF (`ACTION_OPEN_DOCUMENT_TREE`), que exige reescrever a camada de armazenamento. Sem um dos dois, nem o workspace sai da pasta privada nem a Entrada lê o `Download/` público.
- Se o workspace padrão no Android passa a ser `Documents/Folio` público, para sobreviver à desinstalação do app.

## A Entrada do Android em Documentos

**De onde veio:** o mantenedor, em 29/11/2026, testando o Folio no Android: a Entrada deveria ficar em Documentos, não em Downloads.

**O que existe hoje:** o padrão da Entrada é a pasta de downloads que o Tauri dá; no Android, a `Download` privada do app (`Android/data/<pacote>/files/Download`). A pasta é uma preferência do banco global (`set_inbox_dir`), então muda sem rebuild, mas o botão "Trocar pasta" fica escondido no Android, sem seletor de pasta (`Design/specs/12-android.md`).

**A decidir:**
- De onde a Entrada do Android puxa: a `Documents` privada do app (onde já fica o workspace `Folio`), uma subpasta dela, ou a `Documents`/`Download` pública, que depende do acesso a todos os arquivos (ver "Arquivos do Android").
- Se o padrão muda só no Android (`default_inbox_dir`) ou também no desktop.
