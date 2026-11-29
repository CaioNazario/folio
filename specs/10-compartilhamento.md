# 10 · Compartilhamento

Como os documentos são arquivos reais fora de `.folio/`, o que se compartilha é sempre o próprio documento, nunca uma cópia escondida. Esta spec cobre como um documento sai do Folio para o sistema e para outros apps.

## Spikes

Resolver antes de implementar a parte que cada spike bloqueia. O resultado vai para a seção da spec que ele decide e para o "Resultado" do spike.

### S8 · "Copiar arquivo" no Wayland/Hyprland

**Bloqueia:** Copiar arquivo (abaixo).

**Pergunta:** colocar o arquivo no clipboard como `text/uri-list` funciona de forma confiável no Wayland/Hyprland, a ponto de colar no gerenciador de arquivos e em apps como o WhatsApp Web?

**Como testar:** `arboard` 3.7 com a feature `wayland-data-control` (`Set::file_list`), no Omarchy (Hyprland). Copiar um PDF pelo Folio e colar:

1. No Nautilus e no Thunar (o Nautilus pode exigir também `x-special/gnome-copied-files`; se exigir, testar `wl-clipboard-rs`, que aceita tipos MIME arbitrários)
2. No WhatsApp Web, no Chromium e no Firefox
3. No Telegram Desktop
4. Depois de trocar de janela e voltar (no Wayland, o conteúdo some se o app que copiou não estiver mais servindo o clipboard)
5. Repetir num ambiente X11, para o Linux fora do Omarchy

**Resultado (28/11/2026):** passou no Omarchy (Hyprland). O `arboard` 3.7 com `wayland-data-control` oferece `text/uri-list` (mais os tipos de texto), e o Nautilus não exigiu `x-special/gnome-copied-files`:

1. Nautilus: colar cria a cópia; colar de novo pergunta se sobrescreve, que é o comportamento dele.
2. WhatsApp Web, no Brave: colar na caixa de mensagem vira anexo, com o nome do arquivo.
3. Trocar de janela e voltar: o clipboard continua servido enquanto o processo que copiou está aberto.

Não testados: Thunar, Telegram Desktop e Firefox (não instalados no ambiente de teste) e X11.

### S9 · Arrastar para fora no WebKitGTK/Wayland

**Bloqueia:** Arrastar para fora (abaixo).

**Pergunta:** o crate `drag` 2.x (o mesmo do `tauri-plugin-drag`) inicia, a partir de um command do Rust, um arraste nativo de arquivo por cima do webview do WebKitGTK no Hyprland, e o destino recebe uma cópia?

**Como testar:** iniciar o arraste no `mousedown` + movimento de uma linha da árvore, chamando um command que roda `drag::start_drag` na thread principal com `DragItem::Files` e `DragMode::Copy`. Soltar:

1. No Nautilus e no Thunar: o arquivo é **copiado**, nunca movido, inclusive no mesmo filesystem
2. No WhatsApp Web e no Telegram Desktop: o arquivo vira anexo
3. De volta na janela do Folio: nada acontece
4. Conferir o ícone de arraste e o cancelamento com `Esc`

**Resultado (28/11/2026):** passou no Omarchy (Hyprland), com o `drag` 2.1:

1. Nautilus: o arquivo é copiado, inclusive de caminhos com espaço e acento (o crate monta o URI sem codificar, e o Nautilus aceita); o original fica no workspace.
2. WhatsApp Web, no Brave: o arquivo vira anexo. Telegram Desktop e Thunar não testados (não instalados).
3. De volta na janela do Folio: nada acontece.
4. Esc cancela.

**Achado:** durante o arraste nativo, a janela do Folio não recebe a roda do mouse, e a página não distingue Esc de soltar: os dois chegam como `drag-drop` com a posição do cursor. Por isso, dentro da janela quem segue o arraste é a própria página ("Arrastar para mover"), e o arraste nativo só começa quando o cursor sai da janela.

## Ações

| Ação | Linux (0.1.0) | Android (futuro) |
|---|---|---|
| Mostrar na pasta | Sim | Não se aplica |
| Arrastar para fora | Sim (S9 passou) | Não se aplica |
| Copiar arquivo | Sim (S8 passou) | Não se aplica |
| Compartilhar via… | Não se aplica | Share sheet nativo com `FileProvider`, especificado com a versão Android |

O build Android já compila, sem os crates só de desktop (`arboard`, `drag`, `tauri-plugin-single-instance`). Até a versão Android: "Copiar arquivo" falha com `ClipboardUnavailable`, e arrastar para fora não faz nada.

**O frontend nunca recebe caminho.** Toda ação é um command que recebe o id do documento (ou o nome, na Entrada, spec 09); o core resolve o caminho e o `src-tauri` chama o plugin do lado do Rust. Por isso as capabilities do webview não liberam as APIs JavaScript do `plugin-opener` nem do clipboard.

**Nenhuma ação altera o documento.** Todas só entregam o caminho ao sistema; o que o outro app faz com o arquivo é com ele.

### Mostrar na pasta

- Abre o gerenciador de arquivos com o documento selecionado: `reveal_item_in_dir` do `tauri-plugin-opener`, que no Linux usa a interface D-Bus `org.freedesktop.FileManager1` (Nautilus, Thunar, Dolphin).
- Sem essa interface, abre a pasta do documento, sem seleção: o plugin recorre ao portal `org.freedesktop.portal.OpenURI` (`OpenDirectory`).
- Na Entrada (spec 09), o arquivo é indicado pelo nome, como nas outras ações dela.
- Num link simbólico (spec 04), mostra o link, no workspace, não o arquivo real.
- Para projeto ou pasta, abre o próprio diretório.
- É o item "Abrir pasta no sistema" do menu Mais (`Design/specs/05-document-view.md`), com o texto trocado para "Mostrar na pasta", que diz melhor o que acontece.

### Arrastar para fora

- Arrastar um documento de uma linha da árvore, dos Favoritos, dos Recentes, dos resultados da busca ou da Entrada, ou o título do documento aberto, para outro app. Na 0.1.0, parte das linhas de documento da sidebar (árvore, Favoritos, Recentes); da Entrada, da busca e do título, ainda não.
- Enquanto o cursor está dentro da janela, o arraste é o de mover ("Arrastar para mover"). Quando sai da janela, vira o arraste do sistema (`drag::start_drag`, chamado por um command com o id do documento).
- **Sempre cópia:** o arraste anuncia só a operação de copiar. Soltar no gerenciador de arquivos nunca tira o documento do workspace.
- O arraste do sistema que volta e termina na janela do Folio é ignorado: não move nem importa (spec 09).
- Um documento protegido sai como está, cifrado; quem recebe precisa da senha.

### Arrastar para mover

- Arrastar um documento da árvore, dos Favoritos ou dos Recentes e soltar sobre um projeto ou pasta da árvore move o documento para lá, pela operação de mover da spec 04 (sufixo em colisão). O toast confirma "Movido para {pasta}". Mover o documento aberto o mantém aberto, no lugar novo.
- O arraste começa depois de 4 px com o botão pressionado; antes disso, é um clique, que abre o documento.
- A pasta sob o cursor fica destacada. Parar 1 s sobre uma pasta fechada a abre, para soltar numa subpasta dela.
- Perto da borda de cima ou de baixo da lista (36 px), a lista rola sozinha, mais rápido quanto mais perto da borda. A roda do mouse também rola durante o arraste.
- `Esc` cancela. Soltar fora de uma pasta não faz nada; soltar na pasta em que o documento já está também não.
- Arrastar um projeto ou pasta, e arrastar da Entrada para uma pasta, ficam fora da 0.1.0 (`ideias.md`).

### Copiar arquivo

- Coloca o documento no clipboard como `text/uri-list` (`file:///…`), pelo `arboard`, para colar no gerenciador de arquivos ou num app de mensagens.
- **No Wayland, o Folio precisa continuar servindo o clipboard:** o objeto do `arboard` vive no estado do app enquanto ele estiver aberto. Fechar o Folio esvazia o clipboard; o toast diz "Arquivo copiado".
- Item do menu Mais, do menu de contexto dos documentos, e atalho `Ctrl+C` com um documento selecionado na árvore: o documento aberto, ou o que a importação destacou (fora de campos de texto e sem texto selecionado no palco, onde `Ctrl+C` copia o texto).
- Sem clipboard para servir (compositor sem data-control), o toast de erro diz `ClipboardUnavailable`.

## Onde as ações aparecem

- **Menu Mais** do documento aberto, na ordem: Renomear, Mostrar na pasta, Copiar arquivo, Propriedades, Mover para lixeira. ("Adicionar tag", do protótipo, fica fora da 0.1.0.)
- **Menu de contexto** (clique com o botão direito) nas linhas de documento da árvore, dos Favoritos, dos Recentes, dos resultados da busca e da Entrada, com os mesmos itens do menu Mais que fazem sentido ali. Usa o dropdown de `Design/specs/06-components.md`, aberto na posição do clique. Em linhas de projeto e pasta: Renomear, Mostrar na pasta, Ícone, Mover para lixeira.
  - Documento do workspace: Renomear, Mostrar na pasta, Copiar arquivo, Propriedades, Mover para lixeira, sobre o documento da linha, aberto ou não. Renomear o documento aberto o mantém aberto com o nome novo; mandá-lo para a lixeira volta para a Home.
  - Arquivo da Entrada: Mostrar na pasta e Mover para lixeira, como o menu Mais dela.

## Erros

| Erro | Quando |
|---|---|
| `ClipboardUnavailable` | Não foi possível servir o clipboard (compositor sem data-control) |

Mais `DocumentNotFound` (spec 04), quando o arquivo sumiu antes da ação.

## Critérios de aceite

- [x] "Mostrar na pasta" abre o gerenciador de arquivos com o documento selecionado; sem `FileManager1`, abre a pasta.
- [x] Arrastar um documento para o Nautilus cria uma cópia; o original continua no workspace.
- [x] Arrastar um documento para o WhatsApp Web anexa o arquivo.
- [x] "Copiar arquivo" e colar no Nautilus cria uma cópia (se o S8 passar).
- [x] O frontend não recebe caminho absoluto em nenhuma ação, e as capabilities do webview não liberam o `plugin-opener` nem o clipboard.
- [x] O menu de contexto aparece nas linhas de documento e de diretório, com os itens de cada uma.
