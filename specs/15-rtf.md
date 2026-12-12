# 15 · RTF

Documentos em **RTF** (Rich Text Format), o formato de texto com formatação do WordPad, do TextEdit e do "Salvar como RTF" do Word e do LibreOffice. Esta spec cobre o reconhecimento, o leitor (RTF → modelo de documento), a exibição, os metadados e os limites. A exibição reaproveita a do MD (`Design/specs/05-document-view.md`).

Só leitura: a conversão de RTF fica para depois; o menu Converter não aparece para este formato.

## Formato

| Formato | Extensão (sem diferenciar maiúsculas) | Assinatura exigida |
|---|---|---|
| RTF | `.rtf` | Começa com `{\rtf` |

No índice, o formato `rtf`; MIME `application/rtf`. RTF não tem senha.

## Leitor próprio

**Avaliação do `rtf-parser`** (0.5.0, MIT, avaliado em 11/12/2026 lendo o código, sem adicioná-lo): não serve.

- Não trata imagens (`\pict`), metadados (`\info`), tabelas, listas, cabeçalho e rodapé, e descarta todo grupo `\*`, o que perde o endereço dos hiperlinks (`\*\fldinst`). Destinos sem `\*` (`\pict`, `\info`, `\header`) caem no texto do corpo, inclusive o hexadecimal das imagens.
- Não decodifica: guarda o `\ansicpg` sem usá-lo, lê `\'hh` como Latin-1 (erra o 0x80–0x9F do Windows-1252 e qualquer codepage não latina), ignora o `\fcharset` e recebe `&str`, então um RTF com bytes de 8 bits crus precisa ser convertido antes.
- Não é robusto contra entrada maliciosa: `\ucN` com N enorme aloca gigabytes, `\uc-1` estoura uma soma, a profundidade de grupos não tem limite, e um arquivo que não termina em `}` falha inteiro.
- Monta um vetor com todos os tokens do arquivo antes de interpretar.

Corrigir isso num fork daria o mesmo trabalho que escrever o leitor. O `rtf-grimoire` (0.2.1, sem release desde 2023) não foi adiante. **Decisão:** um leitor próprio no `folio-core`, sem crate de RTF: um tokenizador de bytes (grupos, palavras de controle com parâmetro, símbolos de controle, `\'hh`, `\binN`, texto), uma pilha de estado por grupo com limite de profundidade, e a decodificação pelo `encoding_rs`, que o core já usa.

## Leitura

### Tokens e grupos

- **Palavra de controle:** `\` + letras (até 32) + parâmetro opcional com sinal (até 10 algarismos; fora do intervalo de `i32`, satura) + um espaço opcional, que é consumido. Símbolo de controle: `\` + um caractere que não é letra (`\~`, `\-`, `\_`, `\{`, `\}`, `\\`, `\*`, `\'`).
- **Grupos:** `{` empilha o estado atual (formatação, destino, codepage da fonte, `\uc`), `}` desempilha. **Limite de 256 níveis**, como o aninhamento do XML (spec 07): passou, `ReadFailed`. Um `}` sem par é ignorado; um arquivo que termina com grupos abertos é lido até o fim, sem erro.
- **`\binN`:** os N bytes seguintes são dados binários do destino atual (só faz sentido em `\pict`). N negativo ou além do fim do arquivo: `ReadFailed`.
- **Quebras de linha e `\r`** no meio do RTF não são texto; texto é só o que vem fora das palavras de controle.

### Codificação

- **Codepage do documento:** `\ansicpgN`; sem ele, `\ansi` é Windows-1252, `\mac` é Mac Roman, e `\pc` e `\pca` caem no Windows-1252 (o `encoding_rs` não tem as codepages 437 e 850 do DOS). Uma codepage que o `encoding_rs` não conhece também cai no Windows-1252.
- **Codepage da fonte:** cada fonte da `\fonttbl` pode trazer `\fcharsetN` (ou `\cpgN`), que vale para o texto escrito com ela (`\fN`): 0 é a do documento; 77 Mac Roman; 128 Shift_JIS; 129 EUC-KR; 134 GBK; 136 Big5; 161 Windows-1253; 162 1254; 163 1258; 177 1255; 178 1256; 186 1257; 204 1251; 222 874; 238 1250. O charset 2 (Symbol) é lido como Windows-1252.
- **`\'hh`** e bytes de 8 bits crus no texto: juntados em sequência e decodificados pela codepage da fonte atual, para que um caractere de dois bytes (Shift_JIS, GBK, Big5) não se parta. Byte inválido vira `�`.
- **`\uN`:** o caractere Unicode N (negativo soma 65536; dois `\u` seguidos que formam um par substituto viram um caractere), seguido do descarte dos N caracteres de substituição definidos por `\ucN` (padrão 1; um `\'hh` conta como um). O descarte não atravessa o fim do grupo. `\ucN` fora de 0 a 10 vale como 1. O `\upr` usa a versão Unicode (`\*\ud`).
- **Símbolos com nome:** `\~` espaço não separável; `\_` hífen não separável; `\-` (hífen opcional) some; `\emdash`, `\endash`, `\lquote`, `\rquote`, `\ldblquote`, `\rdblquote`, `\bullet`, `\emspace`, `\enspace` viram os caracteres correspondentes.

### Destinos ignorados

O texto destes grupos não entra no documento: `\fonttbl` (lida para as codepages), `\colortbl`, `\stylesheet` (lida para os nomes de estilo), `\info` (lida para os metadados), `\header*`, `\footer*` (cabeçalho e rodapé de página ficam fora do modelo, spec 07), `\footnote` (notas de rodapé, idem), `\annotation`, `\nonshppict`, `\objdata` e qualquer grupo `\*` que o leitor não conhece. **Objetos OLE** (`\object`) nunca são interpretados: entra só a representação já pronta (`\result`), quando existe.

### Do RTF ao modelo de documento

| RTF | Modelo (spec 07) |
|---|---|
| Texto entre `\par` | Parágrafo. `\pard` volta às propriedades padrão do parágrafo. Parágrafo vazio é descartado |
| `\outlinelevelN` (0 a 5) no parágrafo, ou um estilo (`\sN`) cujo nome na `\stylesheet` é `heading 1` a `heading 6` (sem diferenciar maiúsculas) | Título de nível N + 1 (ou o do estilo) |
| `\b` e `\i` (desligados por `\b0` e `\i0`) | Negrito e itálico; runs vizinhos com a mesma ênfase se juntam |
| Parágrafo com `\lsN` e `\ilvlN` | Item de lista, aninhado pelo nível. Ordenada, a menos que o nível na `\listtable` tenha `\levelnfc23` (marcador) ou `\levelnfc255` (nenhum). O grupo `\listtext` (o marcador já desenhado) é descartado. Itens seguidos formam uma lista só, mesmo de listas ou tipos diferentes (como no DOCX); um parágrafo comum entre eles separa as listas |
| Parágrafo com `\pnlvlblt` (WordPad, RTF antigo) / `\pnlvlbody` | Item de lista não ordenada / ordenada; o grupo `\pntext` é descartado |
| `\trowd` … `\cell` … `\row` | Tabela: cada `\cell` fecha uma célula (os parágrafos dela juntados com quebra de linha), cada `\row` uma linha; linhas seguidas formam uma tabela. Tabela aninhada (`\itap` maior que 1) vira texto da célula de fora. Célula mesclada (`\clmrg`, `\clvmrg`) fica vazia |
| `\pict` com `\pngblip` ou `\jpegblip` (hexadecimal ou `\bin`) | Imagem (PNG ou JPEG, confirmados por assinatura), com o texto alternativo da propriedade `wzDescription` do `\*\picprop`, se houver. Dentro de `\*\shppict`, é a imagem usada. Outros tipos (`\emfblip`, `\wmetafile`, `\macpict`, `\dibitmap`) são ignorados, como o EMF e o WMF no DOCX |
| `\field` com `\*\fldinst` `HYPERLINK "endereço"` | Link para o endereço, com o texto do `\fldrslt`. Com `\l "marcador"` (link interno), só o texto: o modelo não tem marcadores. Qualquer outro campo (`PAGE`, `TOC`, `DATE`…) vira o texto do `\fldrslt` |
| `\page` | Quebra de página |
| `\line` | Quebra de linha |
| `\tab` | Um espaço, como no DOCX |

Cor, fonte, tamanho, sublinhado, alinhamento, recuo e espaçamento são lidos só para manter o estado da pilha e não entram no modelo (spec 07, "Fica de fora do modelo"). Um RTF sem nenhum texto é um documento vazio (estado Vazio do palco).

## Exibição

Como o MD (spec 07, "Exibição"): o core gera o HTML a partir do modelo de documento (o mesmo HTML que o MD gera para os mesmos blocos, com o texto escapado) e o passa pelo `ammonia`, como segunda barreira; as imagens entram como `data:` depois do `ammonia`, pelo mesmo mecanismo de marcador e com os mesmos limites (10 MB por imagem, 50 MB por documento; o que passar vira o espaço reservado `too-large`).

- Rolagem contínua, zoom de 50% a 300%, posição `Scroll { fraction }` (spec 06), como o MD.
- **Links:** pelo `follow_link`, como no MD (spec 07, "Links"): `http:`, `https:` e `mailto:` perguntam; relativo para um documento do workspace abre no Folio; o resto é ignorado.
- **Aparência:** a tipografia do Folio na página, como o MD. A formatação que o modelo não guarda (fontes, cores, alinhamento) não aparece: o RTF é lido pela estrutura, não pela aparência.
- **Entrada:** a pré-visualização da Entrada (spec 09) exibe RTF como exibe o MD.
- **Commands:** os mesmos do MD. O `markdown_content` e o `inbox_markdown_content` despacham pelo formato: um RTF é lido inteiro (até `MAX_DOCUMENT_BYTES`), e o `truncated` é sempre `false`. Não há command próprio do RTF.

## Limites

- **Tamanho do arquivo:** até 128 MiB (`MAX_DOCUMENT_BYTES`), lido inteiro, como o DOCX: acima disso, `TooLarge`. Não há corte em 10 MB como no MD e no TXT: um RTF guarda as imagens em hexadecimal, e cortá-lo partiria um grupo no meio.
- **Grupos:** 256 níveis de aninhamento.
- **Memória:** o leitor percorre os bytes uma vez, sem montar a lista de tokens do arquivo inteiro; uma imagem é decodificada do hexadecimal direto para bytes, e uma imagem acima do limite de 10 MB é descartada sem ser guardada inteira.

## Metadados

Do grupo `\info`, guardados em `document_metadata` (spec 04):

| Campo | De onde |
|---|---|
| Título, autor, assunto | `\title`, `\author`, `\subject` |
| Palavras-chave | `\keywords`, separadas por vírgula ou ponto e vírgula |
| Criado, modificado | `\creatim` e `\revtim` (`\yr`, `\mo`, `\dy`, `\hr`, `\min`, `\sec`). O RTF não guarda fuso: a data é a do relógio de quem salvou, guardada como se fosse UTC e mostrada sem conversão, como a data de uma foto (spec 13) |
| `pages` | `\nofpages`, se existir; senão ausente |
| `extra` | `comments` (`\doccomm`), `company` (`\company`) |

Campo vazio é ignorado; um RTF sem `\info` não tem metadados. Os metadados não leem o documento inteiro: o leitor para no fim do grupo `\info`, que fica no cabeçalho do arquivo.

## Erros

Os da spec 04 e 07: `DocumentNotFound`, `InvalidDocument`, `ReadFailed` (grupos além do limite, `\bin` além do fim), `TooLarge`.

## Critérios de aceite

- [ ] `.rtf` aparece na árvore, na busca, em Favoritos e em Recentes; um `.rtf` que não começa com `{\rtf` aparece como inválido.
- [ ] RTF salvo pelo WordPad, pelo Word, pelo LibreOffice e pelo TextEdit abre com títulos, parágrafos, ênfase, listas, tabelas, imagens PNG e JPEG e links.
- [ ] Acentos corretos em Windows-1252 (`\'e9`), em `\uN` com `\ucN`, e em fontes com `\fcharset` (cirílico, grego, japonês).
- [ ] Cabeçalho, rodapé, notas de rodapé, tabelas de fonte, cor e estilo e o hexadecimal das imagens nunca aparecem como texto.
- [ ] Entradas malformadas (truncada, chaves desbalanceadas, `\uc` enorme, `\bin` gigante, 100.000 grupos aninhados) não travam, não entram em pânico e não estouram a memória.
- [ ] Os metadados do `\info` chegam ao cache conforme a tabela acima.
- [ ] A posição (rolagem) é salva e restaurada; a pré-visualização da Entrada exibe RTF.
- [ ] Os testes do core cobrem tokens, codificações, destinos ignorados, cada linha da tabela do modelo, limites e metadados, com RTFs escritos no próprio teste e alguns RTFs reais pequenos em `crates/folio-core/tests/fixtures/rtf/`.
