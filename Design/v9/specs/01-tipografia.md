<!-- Gerado por Design/v9/extrator/run.mjs. Não edite à mão: mude a referência ou o extrator e rode de novo. -->

# Tipografia

Duas famílias, embutidas na referência e empacotadas no app pelo Fontsource (licença OFL):

| Família | Onde | Pacote | Pesos |
|---|---|---|---|
| **Cantarell** | Toda a interface | `@fontsource/cantarell` | 400 e 700 |
| **Literata** (variável) | Leitura, título dentro das prévias, trecho das anotações e o nome "Folio" | `@fontsource-variable/literata` | 200 a 900, normal e itálica |

- Só existem dois pesos de Cantarell. O que a referência pede como 500 sai em 400, e 600 sai em 700.
- **Algarismos tabulares** (`tabular-nums`) em contagens, datas, tamanhos, porcentagens e páginas.
- Não há fonte mono na interface, nem rótulo em maiúsculas.
- Alternativas: Cantarell cai em Adwaita Sans e depois na fonte sem serifa do sistema; Literata, na serifada do sistema.
- As duas são o padrão e o usuário pode trocá-las (`telas/menu-fontes.md`).

## Fonte usada de fato

| Elemento | Fonte desenhada pelo navegador |
|---|---|
| `.lt h1` | Cantarell (embutida) |
| `.row .grow` | Cantarell (embutida) |
| `#side .sh b` | Literata (embutida) |
| `.flow p` | Literata (embutida) |
| `.sheet h1` | Literata (embutida) |

## Todos os estilos de texto (27)

| Fonte | Tamanho | Peso | Linha | Estilo | Entre letras | Tabular | Cor (escuro · claro) | Onde |
|---|---|---|---|---|---|---|---|---|
| Cantarell | 12 | 700 | 16,8 | – | – | – | `--tx-1` (#ffffff · #3c3f58)<br>`--tx-3` (#b9bfc6 · #5c5f77) | `button` Anotações |
| Cantarell | 12 | 700 | 16,8 | – | – | sim | #e8963a · #875722<br>#4a9fee · #2b5c8a<br>#3fb673 · #256a43<br>#ee5a50 · #8a342e<br>#cdb03a · #776622<br>#957bf5 · #56478e<br>#c97be0 · #754782<br>#98a0aa · #585d63<br>#7f9bd0 · #4a5a79 | `b.fmt` PNG |
| Cantarell | 13 | 400 | 18,2 | – | – | – | `--tx-8` (#8f979f · #666980)<br>`--tx-2` (#e6e8ea · #4c4f69) | `small` 4<br>`span.grow.clip` ~/Documentos/Folio<br>`span.muted` Equipe financeira<br>`span.muted.clip` Sem autor<br>`div.muted` Machado de Assis |
| Cantarell | 13 | 400 | 18,2 | – | – | sim | `--tx-8` (#8f979f · #666980)<br>`--paper-tx` (#22242a)<br>#1c1c1e<br>#e4e2dd | `small.num` 4<br>`span.muted.num` 15 arquivos · 38 MB<br>`span.meta.num` · 2026<br>`small.muted.num` 1<br>`span.muted.num.cap` Capítulo 1 de 148 |
| Cantarell | 13 | 700 | 18,2 | – | – | – | `--tx-8` (#8f979f · #666980)<br>`--tx-2` (#e6e8ea · #4c4f69)<br>`--tx-1` (#ffffff · #3c3f58) | `h3` Recentes<br>`span.av` C<br>`h4` Converter para<br>`dt` Modificado |
| Cantarell | 14 | 400 | 19,6 | – | – | – | `--tx-2` (#e6e8ea · #4c4f69) | `button.tag` Mar<br>`p` O narrador define a palavra a favor dele |
| Cantarell | 15 | 400 | 21 | – | – | – | `--tx-2` (#e6e8ea · #4c4f69)<br>`--tx-1` (#ffffff · #3c3f58)<br>`--tx-3` (#b9bfc6 · #5c5f77) | `input` Pesquisar documentos<br>`span.grow` Trabalho<br>`span.grow.clip` Proposta.odt<br>`button.fbtn` Limpar<br>`p` O capitão Ahab, que perdeu a perna para  |
| Cantarell | 15 | 400 | 21 | – | – | sim | `--tx-2` (#e6e8ea · #4c4f69)<br>`--tx-1` (#ffffff · #3c3f58)<br>`--tx-8` (#8f979f · #666980)<br>`--tx-3` (#b9bfc6 · #5c5f77) | `dd.num` há 6 dias<br>`input#pn` 1<br>`span#pt` de 2<br>`button.num` + |
| Cantarell | 15 | 700 | 21 | – | – | – | `--tx-2` (#e6e8ea · #4c4f69)<br>`--tx-1` (#ffffff · #3c3f58)<br>`--accent-tx` (#000000 · #ffffff)<br>`--tx-3` (#b9bfc6 · #5c5f77) | `button.pill` Importar documento<br>`b.clip` Diagrama NFS<br>`button.fbtn.on` Autor · 2<br>`div.toast` Trecho copiado<br>`button.pill.pri` Abrir |
| Cantarell | 16 | 400 | 22,4 | – | – | – | `--tx-2` (#e6e8ea · #4c4f69) | `input#q` Pesquisar na biblioteca |
| Cantarell | 16 | 700 | 22,4 | – | – | – | `--tx-2` (#e6e8ea · #4c4f69)<br>`--tx-1` (#ffffff · #3c3f58) | `button.pill` Tudo<br>`b.clip` Moby-Dick |
| Cantarell | 17 | 700 | 23,8 | – | – | – | `--tx-1` (#ffffff · #3c3f58) | `h2` Continuar lendo<br>`h2.grow` 0 resultados |
| Cantarell | 18 | 700 | 25,2 | – | – | – | `--tx-2` (#e6e8ea · #4c4f69) | `h3` Or, The Whale |
| Cantarell | 25 | 700 | 30 | – | – | – | `--tx-1` (#ffffff · #3c3f58) | `h2` Moby-Dick |
| Cantarell | 28 | 700 | 39,2 | – | -0,3 | – | `--tx-1` (#ffffff · #3c3f58) | `h1` Documentos |
| Literata | 14 | 400 | 21 | – | – | – | `--tx-2` (#e6e8ea · #4c4f69) | `span` A casa em que moro é própria; fi-la cons |
| Literata | 15 | 400 | 21 | – | – | – | `--tx-2` (#e6e8ea · #4c4f69) | `span.grow` Padrão (Literata) |
| Literata | 16 | 400 | 25,6 | – | – | – | `--tx-2` (#e6e8ea · #4c4f69) | `p` A noite caiu devagar sobre a cidade. |
| Literata | 17 | 400 | 28,1 | – | – | – | `--paper-tx` (#22242a) | `p` A resposta comum foi abrir mão da consis |
| Literata | 17 | 400 | 28,1 | itálico | – | – | `--paper-mut` (#6c6960) | `p.by` Caio Nazario · Trabalho final |
| Literata | 18 | 400 | 29,2 | – | – | – | `--paper-tx` (#22242a)<br>#1c1c1e<br>#e4e2dd | `p` Vivo só, com um criado.<br>`mark.hl` A viagem era curta, e os versos pode ser<br>`mark.sq` Casmurro não está aqui no sentido que el<br>`mark.ul` A casa em que moro é própria; fi-la cons<br>`mark.st` A viagem era curta, e os versos pode ser |
| Literata | 18 | 400 | 29,2 | itálico | – | – | `--paper-tx` (#22242a)<br>#1c1c1e<br>#e4e2dd | `i` Dom Casmurro |
| Literata | 20,1 | 700 | 33,1 | – | – | – | `--paper-tx` (#22242a) | `h2` 2. Consistência |
| Literata | 21 | 700 | normal | – | – | – | `--tx-2` (#e6e8ea · #4c4f69) | `b` Folio |
| Literata | 22,5 | 400 | 36,5 | – | – | – | `--paper-tx` (#22242a)<br>#1c1c1e<br>#e4e2dd | `h3` Do livro |
| Literata | 23,4 | 700 | 37,9 | – | – | – | `--paper-tx` (#22242a)<br>#1c1c1e<br>#e4e2dd | `h2#c1` I<br>`h2#c2` II |
| Literata | 28,1 | 700 | 35,1 | – | – | – | `--paper-tx` (#22242a) | `h1` A evolução dos sistemas de arquivos dist |
