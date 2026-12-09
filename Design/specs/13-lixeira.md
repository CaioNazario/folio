# 13 · Lixeira do Folio

A view da Lixeira (`specs/11-lixeira.md`): os itens que o Folio guarda por 30 dias antes de apagar de vez. Não existe no protótipo. Segue a linguagem da Entrada (`specs/09-entrada.md`): cabeçalho, lista em card, textos em `--tx-8`.

## Linha na sidebar

Logo abaixo da linha da Entrada (ou do divisor, quando a Entrada some), antes de Projetos. É uma [linha de navegação](06-components.md) com `margin-top: 4px`: ícone Lucide `trash-2` 13px `--tx-5`, rótulo "Lixeira" 13px `--tx-1` e, à direita, a quantidade de itens em Mono 11px `--tx-1`, como a da Entrada. Sem contagem enquanto a primeira listagem não chegou, e também sem contagem (o número some) quando a lixeira está vazia.

- Com a Lixeira aberta na área principal, a linha fica selecionada: fundo `--surf-4` e `aria-current="page"`.
- Clique: abre a Lixeira na área principal; no Android, fecha também a gaveta.
- A linha aparece sempre que há workspace aberto: a Lixeira vive dentro dele.

## Área principal

Mesmo molde da Entrada: coluna centrada de 880px (`padding: 72px 40px 60px`; na gaveta, `24px 16px 40px`), sem barra própria no desktop. No Android, a barra do layout de gaveta (`12-android.md`, "Shell") mostra o título "Lixeira".

- **Cabeçalho:** "Lixeira" em 26px / 600, letter-spacing -0.01em, e à direita o botão "Esvaziar lixeira" na variante Perigo (`06-components.md`), 12.5px `--danger`. O botão só existe com a lixeira cheia.
- **Subtítulo** (`margin-top: 6px`, 12px `--tx-8`): "Os itens ficam aqui por 30 dias e depois são apagados de vez."
- **Lista** (`margin-top: 32px`): card de 2px `--line-8`, raio 18, fundo `--surf-2`, uma linha por item, o mais recente em cima. Cada linha, com `padding: 8px 8px 8px 14px` e uma linha de separação de 1px `--line-3`:
  - à esquerda, o chip de formato (`06-components.md`) de um documento, ou o ícone Lucide `folder` 15px `--icon` de uma pasta ou projeto;
  - o nome, 13px `--tx-2`, truncado;
  - "de {caminho}" em 12px `--tx-8`, o caminho da pasta onde estava ("de Faculdade/TCC"); na raiz, "da raiz do workspace"; um arquivo da Entrada, "da Entrada";
  - "apagado de vez em N dias" em Mono 11px `--tx-10`, com N a partir de `purgeAt` (arredondado para cima, no mínimo 1);
  - o botão "Restaurar" (variante texto), que restaura o item e mostra o toast "{nome} foi restaurado".
- **Vazia:** "A lixeira está vazia." em 13px `--tx-8`, `margin-top: 40px`, e sem o botão "Esvaziar lixeira".

## Esvaziar lixeira

Abre o Dialog (`06-components.md`) "Esvaziar a lixeira" com o texto "Tudo o que está na lixeira será apagado de vez. Isso não pode ser desfeito." e o botão "Esvaziar lixeira" na variante Perigo. Confirmado, a lista esvazia e o toast confirma "Lixeira esvaziada". É a única exclusão permanente do app (`specs/01-integridade.md`, garantia 4).

## Mover para lixeira

Os menus de "Mover para lixeira" (`03-sidebar.md`, `05-document-view.md`) passam a mandar o item para esta lixeira, e valem também no Android (`12-android.md`). O toast "{nome} foi para a lixeira" continua. Na Entrada, "Mover para lixeira" de um arquivo vai para a Lixeira do Folio e a linha da Entrada perde o arquivo.
