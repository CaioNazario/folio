<!-- Gerado por Design/v9/extrator/run.mjs. Não edite à mão: mude a referência ou o extrator e rode de novo. -->

# Larguras

A referência responde à largura da área principal, não à da tela. A coluna diz a largura da janela do Folio; "some" quer dizer que o elemento não aparece. 

- **Até 860 px de janela:** a sidebar começa oculta e, aberta, fica por cima do conteúdo, com a sombra dos menus.
- **Até 1000 px de área principal:** "Converter" no cabeçalho do documento vira só o ícone, e "Capítulo N de T" some.
- **Até 680 px de área principal:** o título do cabeçalho e "de N" somem, as margens diminuem, e a lista fica só com a miniatura, o título e o autor.
- **Até 640 px de janela:** Informações fica em uma coluna, com a prévia em cima (190 px de altura numa faixa de 220).

As regras `@container` estão em `08-css.md`. Capturas a 530 px: arquivos com `-estreito` no nome, em `../telas/`.

### Biblioteca em grade

| Elemento | 1410 px | 1070 px | 870 px | 670 px | 530 px | 360 px |
|---|---|---|---|---|---|---|
| `#side` | 300×898 | 300×898 | 300×898 | some | some | some |
| `.lib` | 1110×1462,6 | 770×2000 | 570×2501,4 | 670×2608,4 | 530×2401,3 | 360×3448,6 |
| `.lt h1` | 846,6×39,2 | 506,6×39,2 | 342,6×39,2 | 394,6×39,2 | 254,6×39,2 | 184,8×39,2 |
| `.lt .pill` | 137,4×38 | 137,4×38 | 137,4×38 | 137,4×38 | 137,4×38 | 137,4×38 |
| `.sline .search` | 1042×48 | 702×48 | 538×48 | 638×48 | 498×48 | 328×48 |
| `.filters` | 1042×36 | 702×80 | 538×80 | 638×80 | 498×80 | 328×124 |
| `.cont` | 1042×129<br>3 col. | 702×272<br>2 col. | 538×415<br>1 col. | 638×272<br>2 col. | 498×415<br>1 col. | 328×415<br>1 col. |
| `.cc` | 338×129 | 344×129 | 538×129 | 312×129 | 498×129 | 328×129 |
| `.grid` | 1042×957,1<br>6 col. | 702×1307,5<br>4 col. | 538×1683,9<br>3 col. | 638×1933,9<br>3 col. | 498×1583,8<br>3 col. | 328×2571<br>2 col. |
| `.card` | 155,3×300,4 | 159×305,9 | 164,7×314,4 | 198×364,4 | 151,3×294,4 | 153×296,9 |

### Biblioteca em lista

| Elemento | 1410 px | 1070 px | 870 px | 670 px | 530 px | 360 px |
|---|---|---|---|---|---|---|
| `.list .card` | 1042×71 | 702×71 | 538×71 | 638×71 | 498×71 | 328×71 |
| `.list .card .clip` | 446,8×21 | 281×21 | 440×21 | 540×21 | 400×21 | 230×21 |
| `.list .fmt` | 36,8×17 | 36,8×17 | some | some | some | some |

### Informações de um livro

| Elemento | 1410 px | 1070 px | 870 px | 670 px | 530 px | 360 px |
|---|---|---|---|---|---|---|
| `.info` | 880×590 | 880×590 | 830×590 | 630×590 | 490×818,1 | 320×858 |
| `.info .art` | 396,5×590 | 396,5×590 | 374×590 | 283,8×590 | 490×220 | 320×220 |
| `.info .tx` | 483,5×590 | 483,5×590 | 456×590 | 346,2×590 | 490×598,1 | 320×717,3 |
| `.info dl` | 423,5×162,6<br>3 col. | 423,5×162,6<br>3 col. | 396×162,6<br>3 col. | 286,2×183,6<br>3 col. | 430×282,9<br>2 col. | 260×282,9<br>2 col. |

### Livro com o sumário

| Elemento | 1410 px | 1070 px | 870 px | 670 px | 530 px | 360 px |
|---|---|---|---|---|---|---|
| `#side` | 300×898 | 300×898 | 300×898 | some | some | some |
| `.hb` | 1110×58 | 770×58 | 570×58 | 670×58 | 530×58 | 360×58 |
| `.hb .ti` | 119,4×21 | 119,4×21 | some | some | some | some |
| `.cap` | 108,7×18,2 | some | some | some | some | some |
| `.pn` | 88,4×36 | 88,4×36 | 50×36 | 50×36 | 50×36 | 50×36 |
| `.hb .conv` | 137,4×38 | 50×38 | 50×38 | 50×38 | 50×38 | 50×38 |
| `.book` | 1082×812 | 742×812 | 542×812 | 642×812 | 502×812 | 332×812 |
| `.flow` | 680×714 | 622×714 | 422×714 | 522×714 | 382×714 | 212×714 |
| `.fab` | 44×44 | 44×44 | 44×44 | 44×44 | 44×44 | 44×44 |

### Documento

| Elemento | 1410 px | 1070 px | 870 px | 670 px | 530 px | 360 px |
|---|---|---|---|---|---|---|
| `.sheet` | 780×940 | 718×940 | 546×940 | 646×940 | 506×940 | 336×1293,4 |
| `.sheet h1` | 632×70,1 | 570×70,1 | 494×70,1 | 594×70,1 | 454×70,1 | 284×140,2 |
