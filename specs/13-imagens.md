# 13 · Imagens

Fotos e imagens: **JPG e PNG**. Esta spec cobre o reconhecimento, os metadados e o que o core entrega ao palco. A aparência está em `Design/specs/16-imagem.md`.

JPG e PNG convertem um no outro e para PDF pelos pares da spec 08.

## Formatos

| Formato | Extensões (sem diferenciar maiúsculas) | Assinatura exigida |
|---|---|---|
| JPEG | `.jpg`, `.jpeg` | `FF D8 FF` no início |
| PNG | `.png` | `89 50 4E 47 0D 0A 1A 0A` no início |

No índice (`documents.format`, spec 04): `jpeg` e `png`. Um `.png` que é JPEG (ou o contrário) é inválido, como qualquer assinatura que não confere.

## Imagens dos documentos Markdown

Uma imagem é um documento como qualquer outro: aparece na árvore onde está no disco. A convenção recomendada (na ajuda e no README, não imposta) é guardar as imagens de um `.md` numa subpasta de suporte (`img/`, `assets/`), que aparece na árvore como pasta comum, fechada, sem poluir a pasta do projeto. O Folio não cria, não move e não esconde nada: uma imagem solta ao lado do `.md` aparece ali. As referências relativas do `.md` continuam funcionando (spec 07, "Imagens do MD").

## Exibição

- O core entrega os bytes do arquivo (`get_document_bytes`, spec 07), e o palco os mostra num `<img>` por blob URL, como o resto do Reader. O limite de 128 MiB do Reader vale.
- **Pixels:** uma imagem com mais de 100 megapixels (largura × altura, lidas do cabeçalho, sem decodificar) não abre: o WebView decodificaria tudo em memória (uma PNG pequena pode declarar 50.000 × 50.000). Erro `ImageTooLarge`, com o limite (100 MP = 100.000.000 pixels; exatamente isso abre), conferido antes do limite de bytes; a mensagem é "Esta imagem é grande demais para o Folio abrir (máximo de 100 megapixels)", e o palco mostra "Mostrar na pasta", como no `TooLarge`.
- **Orientação EXIF:** o WebView já gira a imagem pela orientação EXIF (`image-orientation: from-image`, o padrão do CSS). O core informa as dimensões já giradas, para o palco calcular o encaixe antes de a imagem carregar.
- **Posição:** imagens não guardam posição de leitura. Abrir de novo mostra a imagem inteira.

## Metadados

Lidos do cabeçalho, sem decodificar a imagem, e guardados em `document_metadata` (spec 04):

| Campo | JPEG | PNG |
|---|---|---|
| `extra.width`, `extra.height` | Do cabeçalho, já com a orientação EXIF | Do `IHDR` |
| `doc_created_at` | EXIF `DateTimeOriginal` (sem fuso, lido como hora local de quem fotografou; guardado como está, sem converter: o instante UTC com os mesmos números, que Propriedades mostra sem conversão de fuso) | — |
| `extra.camera` | EXIF `Make` e `Model`, separados por espaço; só o `Model` quando ele já começa com o `Make` | — |
| `title`, `author` | — | Chunks `tEXt`/`iTXt` `Title` e `Author`, quando existem |

**Privacidade:** a localização (EXIF GPS) não é lida nem mostrada.

O EXIF só é lido de JPEG. Uma imagem com o cabeçalho corrompido tem metadados vazios, sem erro, e abre sem dimensões. Um arquivo que não abre no disco é um erro de I/O, e nada dele é guardado no cache; Propriedades mostra o resto do documento sem os metadados. Os metadados não têm os limites da exibição: as dimensões de uma imagem acima de 100 megapixels ou de 128 MiB aparecem em Propriedades.

Bibliotecas: `imagesize` (dimensões) e `kamadak-exif` (EXIF), ambas Rust puro; a licença passa pelo `cargo deny check`.

## Busca

Pelo nome do arquivo, como todo documento (spec 06).

## Commands

Nenhum novo: `get_document_bytes` entrega os bytes, e `open_document` devolve as dimensões (`width`, `height`, já giradas) junto com o resto. Erro novo: `ImageTooLarge { max_megapixels }`, tipado (ts-rs); o frontend escolhe a mensagem.

## Critérios de aceite

- [x] `.jpg`, `.jpeg` e `.png` aparecem na árvore, na busca, em Favoritos e em Recentes; um `.png` que não é PNG aparece como inválido.
- [ ] Uma foto tirada com o celular na vertical aparece em pé, e Informações mostra as dimensões giradas, a data da foto e a câmera, sem a localização.
- [x] Uma PNG que declara mais de 100 megapixels mostra a mensagem de imagem grande demais, sem decodificar.
- [ ] As imagens de um projeto de Markdown numa subpasta aparecem dentro dela, e o `.md` continua mostrando-as.
- [x] Os testes do core cobrem assinatura, dimensões, orientação, data, câmera e o limite de pixels, com imagens geradas no próprio teste.
