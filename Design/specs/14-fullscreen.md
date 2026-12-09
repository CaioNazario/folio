# 14 · Fullscreen

O documento ocupa a tela inteira, sem nada do sistema nem do Folio em volta, como num leitor de livros. Vale para a view de documento (`05-document-view.md`), no desktop e no Android.

Substitui o fullscreen do protótipo, que só tirava o padding, a borda e o raio do palco e deixava a sidebar e o cabeçalho na tela.

## Entrar e sair

- **Entra** pelo botão fullscreen da toolbar (5.4) ou por `F11`.
- **Sai** pelo mesmo botão (com as barras à mostra, ver "Barras do Folio"), por `F11`, por `Esc` (sem menu aberto e com a gaveta fechada) e, no Android, pelo voltar do sistema (`12-android.md`, "Voltar do sistema").
- Trocar para uma view que não é de documento (Home, Entrada, Lixeira) também sai. Abrir outro documento, não.
- Entrar ou sair fecha os menus abertos.
- Não é lembrado entre aberturas do app.

## Sistema

- **Desktop:** a janela entra em fullscreen pelo `setFullscreen` do Tauri (permissão `core:window:allow-set-fullscreen` nas capabilities), e as barras do gerenciador de janelas somem. Se a janela sair do fullscreen por fora (um atalho do Hyprland), o Folio sai também.
- **Android:** modo imersivo. A `MainActivity` esconde a barra de status e a de navegação pelo `WindowInsetsControllerCompat`, com `BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE`: um deslize a partir da borda as mostra por cima do conteúdo, translúcidas e sem empurrá-lo, e elas somem sozinhas. A página liga e desliga o modo pela ponte `FolioAndroid` (`setImmersive`), a mesma do "Abrir com o Folio" (`specs/09-entrada.md`). O modo continua depois de girar a tela e de voltar ao app vindo de outro. O recorte da câmera continua respeitado pelo `safe-area`.

## Layout

- **Sidebar:** recolhe sozinha ao entrar, sem a faixa de 44px de recolhida (`02-layout.md`), e volta ao sair como estava, aberta ou recolhida. No Android, a gaveta fecha.
- **Cabeçalho e toolbar:** somem (no Android, a barra superior e a toolbar).
- **Palco:** sem padding, borda e raio; a área de leitura também sem padding. No Android, o palco já é assim fora do fullscreen (`12-android.md`).
- **Toolbar:** o rótulo vira "Fullscreen", e o botão mostra o ícone `minimize` e o title "Sair do fullscreen" (5.4). No Android, o botão tem 44×44.

## Barras do Folio

- Um clique ou toque na faixa de 56px do topo da tela mostra o cabeçalho e a toolbar **por cima** do documento, sem empurrá-lo. Deslizam de cima em 200ms ease-in-out, com a sombra `--shadow-2`.
- Somem com um clique ou toque no documento, ou depois de 4s sem interação. Nunca somem com um menu aberto nem com o ponteiro sobre elas.
- O cabeçalho à mostra deixa à esquerda o espaço do botão da gaveta.

## Botão da gaveta

- Sempre visível no canto superior esquerdo, a 8px das bordas (mais o `safe-area` no Android), por cima do documento.
- Ícone Lucide `menu`, title "Abrir menu", fundo `--pop`, sombra `--shadow-2`, raio 12, ícone `--tx-3`, hover `--hover-3`. No desktop, 36×36 com ícone de 18px; no Android, 44×44 com ícone de 20px.
- Abre a gaveta (`12-android.md`, "Gaveta") por cima do documento, sem sair do fullscreen, em qualquer plataforma: a sidebar inteira, com as pastas, a busca e a Entrada.
- No desktop, `Ctrl+B` também abre e fecha a gaveta, e `Esc` a fecha.
- Abrir um documento pela gaveta a fecha e continua no fullscreen.

## Página inteira

- No fullscreen, o 100% do PDF e do DOCX passa a ser a página inteira cabendo no palco, na largura e na altura: num tablet em pé, isso dá a largura da tela; num monitor deitado, a altura. Fora dele, o 100% continua sendo a largura do palco (`specs/07-reader.md`).
- O zoom multiplica a partir daí, e o ajuste acompanha o tamanho da tela (rotação, janela).
- No DOCX, a página inteira vem da largura e da altura que o próprio DOCX declara.
- MD e TXT rolam continuamente e continuam ajustados pela largura.

## Atalhos

Com a view de documento aberta e o foco fora de campos de texto (`specs/07-reader.md`, "Atalhos de teclado"):

| Tecla | Ação |
|---|---|
| `F11` | Liga e desliga o fullscreen |
| `Ctrl` `B` | No fullscreen, abre e fecha a gaveta |
| `Esc` | Fecha o menu aberto; sem menu, fecha a gaveta; sem gaveta, sai do fullscreen |

## Critérios de aceite

- [ ] Desktop: a janela entra em fullscreen, a sidebar, o cabeçalho e a toolbar somem, e o PDF e o DOCX mostram a página inteira na tela.
- [ ] Ao sair (botão, `F11`, `Esc` ou o atalho de fullscreen do gerenciador de janelas), tudo volta como estava, inclusive a sidebar aberta ou recolhida.
- [ ] Um clique ou toque no topo mostra o cabeçalho e a toolbar por cima do documento; somem com um clique no documento ou depois de 4s, nunca com um menu aberto ou com o ponteiro sobre eles.
- [ ] O botão da gaveta fica sempre visível e abre a sidebar como gaveta por cima do documento (no desktop, também `Ctrl+B`); abrir um documento por ela continua no fullscreen; ir para a Home, a Entrada ou a Lixeira sai.
- [ ] Android: o fullscreen esconde a barra de status e a de navegação; um deslize da borda as mostra por cima, sem mover o documento, e elas somem sozinhas. Continua depois de girar a tela e de voltar de outro app.
- [ ] Android: o voltar do sistema sai do fullscreen antes de voltar para a Home.
- [ ] `just check` verde.
