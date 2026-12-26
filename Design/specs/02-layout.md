# 02 · Shell / layout

Janela inteira: `display:flex; height:100vh; width:100%; overflow:hidden`. Fundo `--bg`, cor `--tx-2`, fonte da interface (`01-tokens.md`). Preview de referência: 1440×900.

```
┌──────────────┬──────────────────────────────────────────────┐
│ Sidebar      │ Área principal                               │
│ 300px        │  ├─ Home (view = "home")                     │
│              │  ├─ Documento (view = "doc")                 │
│              │  └─ Entrada, Lixeira                         │
│              │                                              │
│         Aviso (absoluto, centro inferior da janela)         │
└──────────────┴──────────────────────────────────────────────┘
```

## Sidebar

- 300px de largura, fundo `--bg-rail`, um tom diferente da área principal, e borda direita `--line-3`.
- Ordem: logo e recolher → ações → área rolável → rodapé (`03-sidebar.md`).
- Com um EPUB aberto, dá lugar à **sidebar do livro** (`17-epub.md`), com a mesma largura, o mesmo fundo e o mesmo recolher.

## Recolher a sidebar

Deixa o documento, ou a view aberta, com a largura da janela toda.

- **Recolher:** botão de ícone no topo da sidebar, ícone Lucide `panel-left`, title "Recolher barra lateral".
- **Recolhida:** a sidebar some por inteiro. O botão "Mostrar barra lateral", com o mesmo ícone, fica no começo do cabeçalho da view: no do documento está sempre lá (com a sidebar aberta, com o nome "Mostrar ou ocultar barra lateral"; no fullscreen, o botão da gaveta toma o lugar dele, `14-fullscreen.md`); na Home, na Entrada e na Lixeira, só com a sidebar recolhida.
- **Atalho:** `Ctrl+B` alterna, fora de campos de texto e de texto editável, e não faz nada com um diálogo ou um menu aberto.
- **Foco:** recolher pelo botão leva o foco a "Mostrar barra lateral"; mostrar, a "Recolher barra lateral". Pelo `Ctrl+B`, o foco só se move se estava dentro da sidebar ou num botão que some (salvo na janela estreita, em que ela o recebe ao abrir). Alargar ou estreitar a janela não tira o foco de uma sidebar que continua aberta. Ao trocar de view, o foco que estava no botão passa para o botão da view nova.
- **Movimento:** a largura anima em 320ms (`01-tokens.md`, "Motion").
- A sidebar recolhida guarda o que tinha (pastas abertas, rolagem) e volta igual.
- **Não é lembrada:** toda abertura do app mostra a sidebar, menos numa janela estreita.
- **Janela estreita:** até 860px de largura, a sidebar começa recolhida e, aberta, fica **por cima** do conteúdo, com a sombra dos menus; escolher um documento ou uma view a fecha (também um documento que abre por fora dela: importação, "abrir com", conversão), assim como um clique fora dela ou `Esc` (com texto na busca, o primeiro `Esc` só a limpa, e a repetição da tecla segurada não fecha), e o foco volta ao botão, o da view que estiver na tela. Aberta, a área principal não recebe foco nem leitura de tela (o aviso continua acessível), e um `Esc` durante o arraste de um documento só cancela o arraste (soltar o botão depois não abre o documento). Os atalhos de leitura e das abas de planilha não agem enquanto ela está por cima (`F11` e `Ctrl+B` continuam). Com um EPUB aberto, `Espaço` vira a página mesmo com o foco no botão que a mostra. Voltando a mais de 860px, ela aparece de novo ao lado. Não vale no Android, que usa a gaveta (`12-android.md`).
- **Fullscreen:** a sidebar sai e fica na gaveta; ao sair, volta como estava (`14-fullscreen.md`).

## Área principal
- `flex: 1; min-width: 0`, coluna flex, `position: relative`
- Renderiza **uma** view por vez: Home ou Documento
- O toast fica sobreposto às duas
- **Coluna de conteúdo** das views de página inteira (Home, Entrada, Lixeira): componente `Page`, centralizada, com largura máxima de 1180px e margens de 26px em cima, 34px dos lados e 50px embaixo (`.lib` em `Design/v9/specs/08-css.md`). Com a área principal até 680px, 18px, 16px e 40px. No Android, as de `12-android.md`

## Tema
Atributo `data-theme` no elemento raiz. No light, o `html`/`body` também recebe fundo #ffffff para não aparecer preto no overscroll.

## Critérios de aceite

- [ ] Recolhida, a sidebar some por inteiro, sem deixar faixa, e a view ocupa a largura toda; aberta de novo, volta com as mesmas pastas abertas e a mesma rolagem.
- [ ] Com a sidebar recolhida, "Mostrar barra lateral" aparece na Home, na Entrada, na Lixeira e no documento.
- [ ] `Ctrl+B` alterna a sidebar e não faz nada com o foco num campo de texto.
- [ ] Até 860px de janela, a sidebar começa recolhida, abre por cima do conteúdo sem mudar a largura dele, e escolher um documento ou uma view a fecha.
- [ ] Passar dos 860px nos dois sentidos, com a sidebar aberta ou recolhida, não deixa a janela sem como abri-la.
- [ ] Com um EPUB aberto, recolher e abrir funcionam igual com a sidebar do livro.
- [ ] A Home, a Entrada e a Lixeira têm a mesma largura máxima e as mesmas margens.
