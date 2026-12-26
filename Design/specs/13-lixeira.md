# 13 · Lixeira do Folio

A view da Lixeira (`specs/11-lixeira.md`): os itens que o Folio guarda por 30 dias antes de apagar de vez. A referência v9 não mostra esta tela: ela usa as peças de lá (título da view, botão, card, marca do formato), como a Entrada (`specs/09-entrada.md`).

## Linha na sidebar

Logo abaixo da linha da Entrada, uma [linha de navegação](06-components.md) com o ícone Lucide `trash-2`, "Lixeira" e a quantidade de itens. Sem contagem enquanto a primeira listagem não chegou e quando a lixeira está vazia.

- Com a Lixeira aberta na área principal, a linha fica selecionada, com `aria-current="page"`.
- Clique: abre a Lixeira na área principal; no Android, fecha também a gaveta.
- A linha aparece sempre que há workspace aberto: a Lixeira vive dentro dele.

## Área principal

Mesmo molde da Entrada: a coluna de conteúdo (`02-layout.md`, "Área principal"), sem barra própria no desktop. No Android, a barra do layout de gaveta (`12-android.md`, "Shell") mostra o título "Lixeira".

- **Cabeçalho:** "Lixeira" em `--text-display`, e à direita o botão "Esvaziar lixeira" na variante Perigo (`06-components.md`). O botão só existe com a lixeira cheia.
- **Subtítulo**, em texto discreto: "Os itens ficam aqui por 30 dias e depois são apagados de vez."
- **Lista:** um card (`06-components.md`), uma linha por item, o mais recente em cima:
  - à esquerda, a marca do formato (`06-components.md`) de um documento, ou o ícone Lucide `folder` de uma pasta ou projeto, na mesma coluna de 40px, para os nomes se alinharem;
  - o nome, truncado;
  - "de {caminho}" em texto discreto, o caminho da pasta onde estava ("de Faculdade/TCC"); na raiz, "da raiz do workspace"; um arquivo da Entrada, "da Entrada";
  - "apagado de vez em N dias" em texto discreto, com N a partir de `purgeAt` (arredondado para cima, no mínimo 1);
  - o botão "Restaurar" (variante texto), que restaura o item e mostra o toast "{nome} foi restaurado".
  - numa coluna de conteúdo abaixo de 600px, a origem e o prazo vão para baixo do nome, e o prazo passa para outra linha quando não cabe ao lado da origem.
- **Vazia:** "A lixeira está vazia." em texto discreto, e sem o botão "Esvaziar lixeira".

## Esvaziar lixeira

Abre o Dialog (`06-components.md`) "Esvaziar a lixeira" com o texto "Tudo o que está na lixeira será apagado de vez. Isso não pode ser desfeito." e o botão "Esvaziar lixeira" na variante Perigo. Confirmado, a lista esvazia e o toast confirma "Lixeira esvaziada". É a única exclusão permanente do app (`specs/01-integridade.md`, garantia 4).

## Mover para lixeira

Os menus de "Mover para lixeira" (`03-sidebar.md`, `05-document-view.md`) passam a mandar o item para esta lixeira, e valem também no Android (`12-android.md`). O toast "{nome} foi para a lixeira" continua. Na Entrada, "Mover para lixeira" de um arquivo vai para a Lixeira do Folio e a linha da Entrada perde o arquivo.
