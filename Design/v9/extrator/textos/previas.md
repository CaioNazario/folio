# Prévias dos documentos

A prévia é o que identifica um documento na interface: não há ícone genérico de arquivo. A mesma imagem aparece em todos os lugares, só muda o tamanho da caixa.

## O que cada formato mostra

| Formato | Prévia | Proporção | De onde vem no app |
|---|---|---|---|
| EPUB | A capa do livro | 2:3, preenche e corta no centro | Capa declarada no livro |
| PDF | A primeira página | A da página | Página desenhada pelo core |
| PNG e JPEG | A própria imagem, inteira, sem corte | A da imagem | O arquivo reduzido |
| DOCX, RTF | Página com o título em Literata e linhas de texto | 200×283 (A4) | Modelo desenhado com o título real |
| ODT | Página com faixa azul no topo, título branco dentro dela, e linhas | 200×283 | Modelo desenhado com o título real |
| MD | Página com `# título`, linhas, `## seção`, marcadores roxos e linhas | 200×283 | Modelo desenhado com o título e a primeira seção (`##`) reais; sem seção, linhas no lugar dela |
| TXT | Página só com linhas, sem título | 200×283 | Modelo desenhado |
| XLSX | Grade com faixa verde no topo, primeira linha escura e 4 colunas | 200×283 | Modelo desenhado |

Um EPUB, PDF ou imagem sem capa que se possa ler usa o modelo de DOCX, com o título real.

**Não estão na referência:** CSV, TSV e ODS. Usam o modelo de XLSX, com a faixa `#33b3a5` em CSV e TSV e `#6fa83a` em ODS. É uma extensão do desenho, não uma cópia dele.

## Os modelos, com medidas

Todos em SVG com `viewBox="0 0 200 283"`, iguais nos dois temas:

- **Papel:** retângulo inteiro `#f5f2eb`.
- **Título:** Literata 700, 12,5, `#22242a`, em x=24; primeira linha com a base em y=36 e as outras a cada 15. Até 3 linhas; o que passar termina em reticências.
- **Linha de texto:** retângulo de 3,4 de altura, raio 1,7, `#c9c5bb`, em x=24, uma a cada 10. Largura 152; a quinta de cada grupo tem 90, como fim de parágrafo.
- **DOCX e RTF:** título, linhas a partir de y=66 (uma linha de título a menos, 10 a menos), título de seção como barra 80×6, raio 3, `#6c6960`, em y=166, e linhas a partir de y=184.
- **ODT:** faixa 200×98 `#33415c`; título Literata 700, 18, branco, base em y=58; linhas a partir de y=122.
- **MD:** `# título` como título; 4 linhas a partir de y=52; `## seção` com a base em y=112; 4 marcadores (círculo de raio 2,4 `#957bf5` em x=28, a partir de y=130, a cada 15) com barras de 4 de altura e largura 120, 108, 96 e 84 em x=38; 6 linhas a partir de y=204.
- **TXT:** 22 linhas a partir de y=30.
- **XLSX:** faixa 200×24 `#2c8f57`; linhas horizontais `#d3cfc4` em y=44 e a cada 20; verticais em x=50, 98 e 146, a partir de y=24; em cada célula, uma barra de 4 de altura, raio 2, com 32 de largura na primeira coluna e 24 nas outras, em x=10 mais 48 por coluna e y=32 mais 20 por linha. A primeira linha é `#22242a` e as outras, `#b4b0a6`.

Os arquivos em `previas/` são os desenhos exatos da referência. As capas dos seis livros são ilustrações de exemplo: no app, a capa é a do arquivo.

## Como a prévia se encaixa na caixa

- **Largura cheia, alinhada pela base.** A caixa tem proporção fixa e a imagem encosta embaixo. Por isso uma página A4 fica um pouco mais baixa que a capa de um livro ao lado, e uma imagem deitada fica bem mais baixa. O espaço que sobra em cima é vazio, sem fundo nem borda.
- **O raio e a sombra são da imagem,** não da caixa: acompanham a altura real dela.
- **Capa de livro** com outra proporção é cortada no centro para 2:3 (`preserveAspectRatio="xMidYMid slice"`).
- **Mouse em cima, só na grade:** a imagem sobe 4 px em 160 ms. O texto não se move.
- **Janela Informações:** a capa de um livro enche a coluna inteira; a prévia de outro documento ocupa 72% da largura, centralizada sobre `--surf-3`, com raio 6 e a sombra dos menus.
- **Acessibilidade:** a prévia é decorativa (`aria-hidden`); o nome do documento já está no texto do botão.
- **Enquanto carrega:** a caixa mantém o tamanho e fica vazia. Nada se move quando a imagem chega.

## A marca do formato

Fora da prévia, o formato aparece como texto, na cor do formato: Cantarell 700, 12, seguido de " · " e do progresso ou do ano (`02-cores.md`, "Formatos").
