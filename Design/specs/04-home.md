# 04 · Home ("Documentos")

É a view inicial da área principal, quando nenhum documento está aberto, e o logo da sidebar volta para ela (`03-sidebar.md`). O protótipo a abria pelo "Importar documento", que agora abre o seletor de arquivos (`10-known-issues.md`, item 5). Container rolável (`flex:1; overflow-y:auto`). Conteúdo: `max-width: 880px; margin: 0 auto; padding: 72px 40px 60px`.

## Cabeçalho
- "Documentos": 26px / 600, letter-spacing -0.01em
- Subtítulo (margin-top 6, 14px, `--tx-7`): "Leia e converta localmente neste dispositivo."

## Ações rápidas
Grid de 3 colunas iguais, gap 10, margin-top 32.

**Card de ação:** o card de `06-components.md` (classe `card`, padding 14), cursor pointer. Hover: a sombra cresce.
- Linha do título: flex, gap 9, 13/500. Ícone 15px `--icon`
- Descrição: margin-top 3, 12px, `--tx-8`

| Ícone (Lucide) | Título | Descrição |
|---|---|---|
| upload | Importar arquivos | Arraste ou selecione do disco |
| file-plus | Converter arquivo | PDF, Markdown, TXT ou DOCX |
| folder-plus | Novo projeto | Agrupe documentos por contexto |

Os cards não têm ação no protótipo. No produto:

- **Importar arquivos:** abre o seletor de arquivos (`specs/09-entrada.md`, "Importação").
- **Novo projeto** (`specs/03-workspace.md`, "Criar projeto"): abre o diálogo "Novo projeto" (Dialog de `06-components.md`) com o campo do nome (rótulo acessível "Nome do projeto", com foco ao abrir) e o botão "Criar", à direita, desabilitado com o campo vazio. `Enter` também cria.
  - Um nome que o core recusa (já existe, inválido) mostra o motivo abaixo do campo, 12px `--danger`, e o diálogo continua aberto.
  - Criado, o diálogo fecha, o projeto aparece na árvore e o toast confirma "Projeto {nome} criado". Fechar o diálogo descarta o nome digitado.
- **Converter arquivo** (`specs/08-conversao.md`): abre o Dialog "Converter arquivo", que acha o documento pasta a pasta, sem abri-lo no Reader:
  - **Voltar:** dentro de uma pasta, à esquerda do caminho, um botão no estilo "Ícone pequeno" com o ícone `arrow-left` e title "Voltar para a pasta de cima", que sobe um nível. Na raiz, não aparece.
  - **Local:** o caminho desde a raiz, "Workspace › Faculdade › TCC", 12px `--tx-8`, separado por `chevron-right` 11px; cada parte é um botão que volta até ela (hover `--tx-1`).
  - **Lista:** as pastas primeiro (ícone `folder` 14px `--icon`, nome, `chevron-right` 13px `--tx-5`), depois os documentos (chip de formato e nome), nas linhas do diálogo "Importar para…" (`padding: 7px 9px`, raio 12, 13px `--tx-1`, hover `--hover-3`). Pasta abre; documento inválido aparece em `--tx-8`, sem clique. Pasta vazia: "Nenhum documento nesta pasta".
  - **Documento escolhido:** "Converter {nome} para", os formatos disponíveis para ele (como no dropdown Converter do Reader, `05-document-view.md`), a nota "O original é preservado. O novo arquivo é criado ao lado dele." e o botão "Voltar". Sem conversão disponível: "Este documento não pode ser convertido".
  - Escolhido o formato, o diálogo fecha e a conversão segue o fluxo do Reader: o aviso e a senha de um documento protegido, a fila com o toast, o derivado aberto no fim.
  - Converter um arquivo de fora do workspace fica para depois da 0.1.0.

## Onde você parou
- A seção inteira (cabeçalho e lista) tem largura máxima de 640px e fica centralizada na Home. Mais larga, a linha espalha nome, meta e tempo e fica difícil de ler de uma vez. A lista da view "Recentes" ocupa a largura do container
- Cabeçalho (margin-top 40): flex, `align-items: baseline`, `space-between`
  - Rótulo "Onde você parou" (em inglês, "Where you left off"): 11/600, uppercase, 0.04em, `--tx-9`
  - "Ver tudo": 12px `--tx-8`, cursor pointer. Abre na área principal a view "Recentes": o mesmo container da Home, o título "Recentes" (26px / 600) e a lista abaixo, com todos os recentes que o core guarda (até 100, `specs/06-busca-favoritos-recentes.md`), do mais recente para o mais antigo. Sem recentes: "Os documentos que você abrir aparecem aqui." O logo volta para a Home.
- Lista (margin-top 12): classe `card`. **Rola por dentro:** altura máxima de 248px (cerca de cinco linhas e meia; a linha cortada mostra que há mais), `overflow-y: auto` e `overscroll-behavior: contain`, para que chegar ao fim da lista não role a Home. A lista da view "Recentes" não tem altura máxima: rola com a página
- Linha: flex, gap 12, `padding: 12px 14px`, `border-bottom: 1px solid --line-3`, fundo `--surf-2`. Hover: `--hover-2`
  - Nome 13px
  - Meta 12px `--tx-8` ("Faculdade · 42 KB")
  - Tempo em Mono 11px `--tx-10`, margin-left auto
- Usa a mesma lista de Recentes (7 itens). Clique: igual ao item de Recentes da sidebar
- Documento na raiz do workspace (sem projeto): a meta mostra só o tamanho
- Sem recentes: só o cabeçalho da seção, sem a lista

## Projetos
- Rótulo "Projetos" (margin-top 36, mesmo estilo de rótulo da home)
- Grid de 4 colunas, gap 10, margin-top 12
- Card: mesmo estilo do card de ação
  - Ícone `folder` 16px `--icon`, ou o ícone escolhido para o projeto (`03-sidebar.md`, "Ícone de projeto e pasta")
  - Nome (margin-top 12): 13/500
  - Contagem (margin-top 2): Mono 11px `--tx-10`, "{n} documentos"
- Clique: abre/fecha o projeto na sidebar (não muda de view). Com a sidebar fora de vista (na gaveta do Android ou recolhida na faixa do desktop), abre o projeto e mostra a sidebar com ele aberto
- Workspace sem projetos: a seção não aparece

## Responsividade
O protótipo usa colunas fixas (3 e 4). Na implementação, usar `repeat(auto-fill, minmax(200px, 1fr))` ou breakpoints para que os cards quebrem de linha em larguras estreitas.
