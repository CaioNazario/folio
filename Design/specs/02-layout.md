# 02 · Shell / layout

Janela inteira: `display:flex; height:100vh; width:100%; overflow:hidden`. Fundo `--bg`, cor `--tx-2`, Plex Sans 14px. Preview de referência: 1440×900.

```
┌──────────────┬──────────────────────────────────────────────┐
│ Sidebar      │ Área principal                               │
│ min(272px,   │  ├─ Home (view = "home")                     │
│ 24vw)        │  └─ Documento (view = "doc")                 │
│ min 196px    │                                              │
│              │  Toast (absoluto, centro inferior)           │
└──────────────┴──────────────────────────────────────────────┘
```

## Sidebar
- `width: min(272px, 24vw)`, `flex: 0 0 min(272px, 24vw)`, `min-width: 196px`
- Coluna flex, fundo `--bg`, `border-right: 1px solid --surf-4`
- Ordem: header (46px fixo) → ações (auto) → área rolável (flex 1, overflow-y auto) → rodapé (auto)

## Recolher a sidebar
Não está no protótipo: deixa o documento, ou a view aberta, com a largura da janela quase toda.

- **Recolher:** botão no header da sidebar, à direita do logo, no estilo "Ícone pequeno" do botão secundário, com o ícone Lucide `panel-left-close` e title "Recolher barra lateral".
- **Recolhida:** a sidebar dá lugar a uma faixa de 44px (fundo `--bg`, `border-right: 1px solid --surf-4`) com, no topo, numa área de 46px como o header, o botão "Mostrar barra lateral" (ícone `panel-left-open`, mesmo estilo).
- **Atalho:** `Ctrl+B` alterna as duas, fora de campos de texto.
- **Movimento:** a coluna estreita até a faixa de 44px e alarga de volta em 320ms, com a curva das pastas (`01-tokens.md`, "Motion"). O conteúdo da sidebar não se espreme: ela mantém a largura dela e é cortada pela coluna, que desliza sobre ela. Ao recolher, a faixa aparece por cima, e a sidebar some quando a animação termina; ao mostrar, a faixa sai e a sidebar já entra visível. A área principal acompanha a largura a cada quadro. Com "reduzir movimento", troca na hora.
- A sidebar recolhida guarda o que tinha (pastas abertas, rolagem) e volta igual.
- **Não é lembrada:** toda abertura do app mostra a sidebar, menos numa janela estreita.
- **Janela estreita:** abaixo de 720px de largura (uma janela lado a lado com outra num gerenciador de janelas, por exemplo), a sidebar recolhe sozinha para a faixa, e a área principal fica com a largura. Voltando a 720px ou mais, ela aparece de novo. No meio-tempo, o botão e o `Ctrl+B` continuam alternando. Não vale no Android, que abaixo de 840px usa a gaveta (`12-android.md`).
- **Fullscreen:** a sidebar recolhe sozinha, sem a faixa, e fica na gaveta; ao sair, volta como estava (`14-fullscreen.md`).

## Área principal
- `flex: 1; min-width: 0`, coluna flex, `position: relative` (âncora do toast)
- Renderiza **uma** view por vez: Home ou Documento
- O toast fica sobreposto às duas
- **Coluna de conteúdo** das views de página inteira (Home, Recentes, Entrada, Lixeira): componente `Page`, largura máxima de 880px, centralizada. As margens crescem com a janela em vez de pular entre dois tamanhos: laterais `clamp(16px, 5vw, 40px)`, em cima `clamp(24px, 7vh, 72px)` e embaixo `clamp(40px, 6vh, 60px)`. No layout de gaveta do Android, 16px dos lados, 24px em cima e 40px embaixo (`12-android.md`)

## Tema
Atributo `data-theme` no elemento raiz. No light, o `html`/`body` também recebe fundo #ffffff para não aparecer preto no overscroll.
