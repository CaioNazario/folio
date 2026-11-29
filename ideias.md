# Ideias para depois da 0.1.0

Comportamentos que apareceram durante o desenvolvimento e ficaram fora da 0.1.0. **Nada aqui é spec:** não implemente a partir deste arquivo. Ao fechar a 0.1.0, cada ideia é analisada e vira spec, ou é descartada.

Cada ideia diz de onde veio, o que já existe e o que falta decidir.

## Arrastar para mover, dentro do app

**De onde veio:** aceite da spec 09 (28/11/2026). Ao testar a importação, a expectativa foi arrastar dentro do próprio Folio.

**Ideia:**
- Arrastar uma linha da Entrada até um projeto ou pasta da árvore faz o mesmo que "Mover para…" (spec 09).
- Arrastar um documento da árvore, dos Favoritos ou dos Recentes até uma pasta move o documento (`move_document`, spec 04).
- Arrastar um projeto ou pasta até outra pasta move o diretório (`move_dir`, spec 03).

**O que já existe:** as três operações de mover no core e os alvos de soltura nas linhas da árvore (`data-drop-path`, usados pela importação).

**A decidir:**
- Convivência com a spec 10, que diz o contrário: "arraste que começa e termina no Folio é ignorado". O arraste para fora (S9) parte das mesmas linhas.
- Se soltar sobre a raiz do workspace tira o documento do projeto.
- Feedback visual durante o arraste (linha destacada), que o protótipo não tem.

## Destacar a pasta sob o arraste vindo de fora

**De onde veio:** aceite da spec 09 (28/11/2026). Ao arrastar arquivos do Nautilus para uma pasta da árvore, nada indica onde eles vão cair antes de soltar.

**Ideia:** enquanto arquivos de fora passam sobre um projeto ou pasta da árvore, a linha ganha um destaque de seleção (fundo ou sombra), que some ao sair dela ou ao soltar. Fora de uma pasta, nenhuma linha fica destacada e soltar abre o diálogo "Importar para…".

**O que já existe:**
- O Tauri emite `tauri://drag-over` com a posição do cursor, além do `tauri://drag-drop` que a importação já usa.
- `folderAt` (`src/features/inbox/dropTarget.ts`) já acha a linha sob um ponto.

**A decidir:** o token do destaque (o protótipo não tem estado de arraste) e se ele vale também para o arraste dentro do app (ver "Arrastar para mover, dentro do app").

## Converter um arquivo do disco pela Home

**De onde veio:** o card "Converter arquivo" da Home, sem ação (`Design/specs/04-home.md`). Adiado em 28/11/2026, até aparecer numa spec.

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
