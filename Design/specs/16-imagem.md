# 16 · Imagem

A exibição de JPG e PNG no palco da view de documento (`05-document-view.md`). O comportamento está em `specs/13-imagens.md`.

## Palco

- No lugar da página (5.5), a imagem fica centralizada no palco, sem papel nem borda. Fundo `--bg`; uma PNG transparente mostra esse fundo.
- **Encaixe (100%):** a imagem inteira cabendo no palco, na largura e na altura. Uma imagem menor que o palco fica no tamanho real, sem ampliar. O encaixe é recalculado quando o palco muda de tamanho (janela, rotação, fullscreen). No fullscreen (`14-fullscreen.md`), a imagem ocupa a tela.
- **Zoom:** os mesmos botões e limites dos outros formatos (50% a 300%), a partir do encaixe; `Ctrl` + roda do mouse amplia em torno do ponteiro. Pinça no Android, como no Reader (`12-android.md`).
- **Arrastar:** quando a imagem passa do palco, arrastar com o mouse (cursor `grab`/`grabbing`) ou com um dedo move a imagem. Duplo clique ou duplo toque alterna entre o encaixe e 200% no ponto tocado.
- **Qualidade:** `image-rendering: auto`; a imagem é decodificada fora da thread principal (`decoding="async"`).

## Controles

Zoom e fullscreen pelos botões flutuantes (05, 5.4), como em MD e TXT. As dimensões ("4032 × 3024") ficam discretas no cabeçalho, no lugar do campo de página, em `--text-caption` `--tx-8`.

## Estados

- **Carregando** e **Inválido**: os do palco (`specs/07-reader.md`, "Estados do palco").
- **Grande demais:** "Esta imagem é grande demais para o Folio abrir (máximo de 100 megapixels)", com "Mostrar na pasta", como o estado de arquivo grande.

## Textos (i18n)

`image.tooLarge` e o rótulo das dimensões, em pt-BR e en (`11-i18n.md`).

## Critérios de aceite

- [ ] Fotos verticais e horizontais abrem inteiras no palco, nos temas escuro e claro; uma imagem pequena fica no tamanho real.
- [ ] Zoom pelos botões, por `Ctrl` + roda e por pinça; arrastar move a imagem ampliada; duplo clique alterna 200%.
- [ ] No fullscreen, a imagem ocupa a tela inteira.
