# 14 · Fullscreen

O documento ocupa a tela inteira, sem nada do sistema nem do Folio em volta, como num leitor de livros. Vale para a view de documento (`05-document-view.md`), no desktop e no Android.

## Entrar e sair

- **Entra** pelo botão flutuante "Tela cheia" (5.4) ou por `F11`.
- **Sai** pelo botão "Sair do fullscreen" do cabeçalho (com ele à mostra, ver "Cabeçalho por cima"), por `F11`, por `Esc` (sem menu aberto e com a gaveta fechada) e, no Android, pelo voltar do sistema (`12-android.md`, "Voltar do sistema").
- Trocar para uma view que não é de documento (Home, Entrada, Lixeira) também sai. Abrir outro documento, não.
- Entrar ou sair fecha os menus abertos.
- Com um diálogo aberto, o `Esc` só o fecha.
- O PDF e o DOCX mantêm a página em que a leitura estava.
- O foco do teclado não se perde: se o controle que o tinha some, ao entrar ou ao sair, ele vai para o documento.
- Não é lembrado entre aberturas do app.

## Sistema

- **Desktop:** a janela entra em fullscreen pelo `setFullscreen` do Tauri (permissão `core:window:allow-set-fullscreen` nas capabilities), e as barras do gerenciador de janelas somem. Se a janela sair do fullscreen por fora (um atalho do Hyprland), o Folio sai também.
- **Android:** modo imersivo. A `MainActivity` esconde a barra de status e a de navegação pelo `WindowInsetsControllerCompat`, com `BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE`: um deslize a partir da borda as mostra por cima do conteúdo, translúcidas e sem empurrá-lo, e elas somem sozinhas. A página liga e desliga o modo pela ponte `FolioAndroid` (`setImmersive`), a mesma do "Abrir com o Folio" (`specs/09-entrada.md`). O modo continua depois de girar a tela e de voltar ao app vindo de outro. O recorte da câmera continua respeitado pelo `safe-area`.

## Layout

- **Sidebar:** sai ao entrar e volta ao sair como estava, aberta ou recolhida. No Android, a gaveta fecha.
- **Cabeçalho:** some (no Android, a barra superior), e só volta por cima (ver "Cabeçalho por cima").
- **Botões flutuantes e campo de página:** não existem no fullscreen. O zoom, a página e o botão fullscreen saem, e nada os traz de volta enquanto ele dura.
- **Palco:** o documento vai até as bordas, sem margem nem raio. No Android, o app deixa de reservar o espaço da barra de status e da de navegação (`12-android.md`, margens seguras): o documento vai de uma borda à outra da tela. No Android, o palco já é assim fora do fullscreen (`12-android.md`).
- **Botão "Tela cheia"** (fora do fullscreen): 44×44 em todas as plataformas, como os de zoom.

## Cabeçalho por cima

- No desktop, o ponteiro na faixa de 58px do topo da tela mostra o cabeçalho **por cima** do documento, sem empurrá-lo; no Android (e com clique, no desktop), um toque nessa faixa. Desliza de cima em 200ms ease-in-out, com a sombra `--shadow-2`, e some por inteiro quando escondido, sombra incluída. No Android, ele mesmo guarda no topo o espaço do recorte da câmera (`safe-area-inset-top`).
- Some com um clique ou toque no documento, ou 4s depois de o ponteiro sair dele (ou do toque que o mostrou). Nunca some com um menu aberto nem com o ponteiro sobre ele.
- O cabeçalho por cima tem, da esquerda para a direita:
  - o botão da gaveta: ícone Lucide `menu`, title "Abrir menu", no estilo do botão "Abrir menu" do Android (`12-android.md`, "Shell"), em qualquer plataforma;
  - o título do documento;
  - Converter e Mais, como fora do fullscreen;
  - o botão "Sair do fullscreen", ícone Lucide `minimize`, no estilo do botão de ícone (44×44 no Android).
- Nada do Folio fica sobre o documento enquanto o cabeçalho está escondido.

## Gaveta

- O botão da gaveta do cabeçalho abre a gaveta (`12-android.md`, "Gaveta") por cima do documento, sem sair do fullscreen, em qualquer plataforma: a sidebar inteira, com as pastas, a busca e a Entrada.
- No desktop, `Ctrl+B` também abre e fecha a gaveta, e `Esc` a fecha.
- Abrir um documento pela gaveta a fecha e continua no fullscreen.

## Página inteira

- No fullscreen, o 100% do PDF, do DOCX e do ODT passa a ser a página inteira cabendo no palco, na largura e na altura: num tablet em pé, isso dá a largura da tela; num monitor deitado, a altura. Fora dele, o 100% continua sendo a largura do palco (`specs/07-reader.md`).
- O zoom multiplica a partir daí, e o ajuste acompanha o tamanho da tela (rotação, janela).
- No DOCX, a página inteira vem da largura e da altura que o próprio DOCX declara.
- No Android, o palco guarda no topo uma faixa fixa da altura do recorte da câmera (`safe-area-inset-top`), no fundo `--bg`, em todos os formatos (PDF, DOCX, ODT, EPUB, MD, TXT, RTF, tabelas, imagens). A faixa não rola: o texto nunca passa por baixo da câmera. O resto da leitura usa a tela inteira; em paisagem, as margens laterais do shell já tiram o recorte do caminho.
- MD, TXT e RTF rolam continuamente e continuam ajustados pela largura: é a mesma folha de 05, 5.5, que acompanha a largura do palco até o máximo dela, com o texto do mesmo tamanho de fora do fullscreen.
- EPUB: o reflowable ocupa o palco sem a moldura da página; o fixed-layout, a página inteira cabendo na tela (`17-epub.md`).

## Atalhos

Com a view de documento aberta e o foco fora de campos de texto (`specs/07-reader.md`, "Atalhos de teclado"):

| Tecla | Ação |
|---|---|
| `F11` | Liga e desliga o fullscreen |
| `Ctrl` `B` | No fullscreen, abre e fecha a gaveta |
| `Esc` | Fecha o menu aberto; sem menu, fecha a gaveta; sem gaveta, sai do fullscreen |

## Critérios de aceite

- [ ] Desktop: a janela entra em fullscreen, a sidebar, o cabeçalho e os botões flutuantes somem, nada do Folio fica sobre o documento, e PDF, DOCX e ODT mostram a página inteira na tela.
- [ ] Ao sair (botão, `F11`, `Esc` ou o atalho de fullscreen do gerenciador de janelas), tudo volta como estava, inclusive a sidebar aberta ou recolhida.
- [ ] O ponteiro (desktop) ou um toque (Android) no topo mostra só o cabeçalho por cima do documento, com o botão da gaveta e o "Sair do fullscreen"; os botões flutuantes nunca aparecem. Some com um clique no documento ou 4s depois, nunca com um menu aberto ou com o ponteiro sobre ele.
- [ ] O botão da gaveta do cabeçalho abre a sidebar como gaveta por cima do documento (no desktop, também `Ctrl+B`); abrir um documento por ela continua no fullscreen; ir para a Home, a Entrada ou a Lixeira sai.
- [ ] Android: o fullscreen esconde a barra de status e a de navegação; um deslize da borda as mostra por cima, sem mover o documento, e elas somem sozinhas. Continua depois de girar a tela e de voltar de outro app.
- [ ] Android: o voltar do sistema sai do fullscreen antes de voltar para a Home.
- [ ] `just check` verde.
