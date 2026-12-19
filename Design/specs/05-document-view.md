# 05 · Visualização de documento

View padrão (`view = "doc"`). Coluna flex: cabeçalho (56px) + corpo (flex 1).

## 5.1 Cabeçalho
`height: 56px; padding: 0 18px; gap: 14px; border-bottom: 1px solid --line-3`

**Esquerda** (`min-width:0`)
- Breadcrumb: Mono 10.5px `--tx-6`, gap 7. Projeto e pastas do documento, do mais externo para dentro, e "{nome do doc}" no fim (o último em `--tx-4`). Documento na raiz do workspace: só o nome. O protótipo fixava "Faculdade"
- Linha do título (margin-top 2, gap 9):
  - Nome do documento: 15/600, letter-spacing -0.005em
  - Badge de versão: Mono 10px, `padding: 2px 5px`, raio 8, fundo `--surf-4`, `--tx-1`. Texto "v1", "v2", "v3"… ou "derivado" para conversões

**Direita** (margin-left auto, gap 6, `position:relative`, âncora dos menus)
- **Botão "Converter"**: flex, gap 6, `padding: 6px 12px`, borda 1px `--line-6`, raio 12, fundo `--surf-2`, `--tx-2` 12.5px. Ícone `chevron-down` 13px `--tx-7` depois do texto. Hover: fundo `--line-3`. Clique: abre/fecha o dropdown Converter e fecha o outro menu
- **Botão "Mais"** (title "Mais"): 30×29, borda 1px `--line-6`, raio 12, fundo `--surf-2`, ícone `ellipsis-vertical` 15px `--tx-3`. Hover `--line-3`. Clique: abre/fecha o menu Mais e fecha o Converter
- Os dois menus fecham com clique fora e com Esc (o protótipo não fechava)

## 5.2 Dropdown "Converter"
Posição: absoluta, `top: 38px; right: 66px`, largura 196, z-index 40. Estilo base em [06-components](06-components.md#dropdown).
- Cabeçalho: "Converter para" (`padding: 7px 9px 6px`, 11px `--tx-8`)
- Itens (`padding: 7px 9px`, raio 12, gap 9, hover `--hover-3`):
  - Chip de extensão: Mono 9px/500, `padding: 2px 4px`, raio 7, fundo `--surf-4`, `--tx-1`
  - Rótulo 13px

| Chip | Rótulo |
|---|---|
| PDF | PDF |
| DOCX | Documento do Word |
| MD | Markdown |
| TXT | Texto simples |

PNG e JPG, do protótipo, ficam fora da 0.1.0: a spec 08 só converte entre PDF, DOCX, MD e TXT.

- Nota de rodapé: `margin: 5px 9px 4px; padding-top: 7px; border-top: 1px solid --bar`, 11px `--tx-9`, line-height 1.45. Texto: "O original é preservado. O novo arquivo é criado ao lado dele." (a menção à timeline do protótipo sai: versionamento está fora da 0.1.0)
- Só aparecem os formatos para os quais o documento aberto pode ser convertido (`specs/08-conversao.md`); sem nenhum, o botão Converter fica desabilitado
- Clique num item: ver [fluxo de conversão](07-state-interactions.md#conversão)

## 5.3 Menu "Mais"
Posição: absoluta, `top: 38px; right: 0`, largura 186, z-index 40. Itens `padding: 7px 9px`, raio 12, 13px, hover `--hover-3`:
1. Renomear
2. Mostrar na pasta (no protótipo, "Abrir pasta no sistema"; `specs/10-compartilhamento.md`)
3. Copiar arquivo (não está no protótipo; `specs/10-compartilhamento.md`)
4. Propriedades (não está no protótipo; `specs/07-reader.md`)
5. Mover para lixeira (cor `--danger`)

"Adicionar tag", do protótipo, fica fora da 0.1.0. Nenhum item tem ação no protótipo. No produto:

- **Renomear** (`specs/04-documentos.md`, "Operações"): abre o [diálogo de nome](06-components.md#diálogo-de-nome) "Renomear", com o nome sem a extensão no campo e a extensão como sufixo, que não muda. Renomeado, o documento continua aberto com o nome novo, a sidebar mostra o nome novo e o toast confirma "Renomeado para {nome}".
- **Mover para lixeira** (`specs/01-integridade.md`): sem confirmação, porque a Lixeira do Folio restaura o arquivo (`specs/11-lixeira.md`, `13-lixeira.md`). O documento sai da sidebar, a área principal volta para a Home e o toast confirma "{nome} foi para a lixeira". Se a mudança falhar, o toast de erro avisa e o arquivo fica onde está.
- **Mostrar na pasta** e **Copiar arquivo:** `specs/10-compartilhamento.md`.

## 5.4 Palco (stage)
Wrapper: `flex:1; min-width:0; padding: 20px` (0 no fullscreen), coluna, `overflow:hidden`.

Palco: `flex:1`, coluna, borda 1px `--line-4` (nenhuma no fullscreen), raio 16 (0 no fullscreen, transição 200ms), fundo `--surf-1`, `overflow:hidden`.

### Toolbar
`padding: 8px 12px; gap: 10px; border-bottom: 1px solid --line-3`, fundo `--surf-2`.
- Texto em Mono 10px `--tx-5`: "Preview · página 1 de 4 · 100%". PDF, DOCX e ODT mostram página atual e total. MD, TXT e RTF rolam continuamente e não têm páginas: "Preview · 100%". Tabelas, planilhas, imagens e EPUB têm o texto e os botões da spec de cada um (`15-tabela.md`, `16-imagem.md`, `17-epub.md`). A toolbar não existe no fullscreen (`14-fullscreen.md`)
- Botões de zoom (não estão no protótipo): "Menos zoom" e "Mais zoom", à esquerda do fullscreen, com o mesmo estilo dele e ícones Lucide `minus` e `plus` 13px. Desabilitados nos limites (50% e 300%)
- Botão fullscreen: 26×24, borda 1px `--line-6`, raio 10, fundo `--pop`, `--tx-3`, hover `--hover-3`
  - Ícones `maximize` e `minimize` (13px) sobrepostos em crossfade de 160ms
  - title: "Fullscreen" ou "Sair do fullscreen"

### Área de leitura
`flex:1`, centraliza a página, `padding: 8px` (0 no fullscreen, transição 200ms), `overflow:hidden`.

### Fullscreen
O documento ocupa a tela inteira: janela, sidebar, cabeçalho e toolbar saem da frente. Especificado em [14-fullscreen](14-fullscreen.md).

## 5.5 Página do documento

O ODT usa as mesmas páginas e controles do visualizador PDF. As margens e a tipografia vêm do documento composto (spec 16). O palco não acrescenta o padding e a fonte do texto corrido às páginas. O nome, o chip de formato e as ações continuam sendo os do ODT.

A página se ajusta ao palco e toda a tipografia escala com a largura (container queries).

- `container-type: inline-size`, largura 97%, altura 97%, coluna flex
- Fundo `--paper`, texto `--paper-tx`, raio 7, sombra `--shadow-1`, borda 1px `--paper-edge`
- `padding: 3.6cqw 4.6cqw`, Georgia, `overflow:hidden`

| Elemento | Estilo |
|---|---|
| Kicker | Mono 2.1cqw, letter-spacing .1em, uppercase, `--paper-mut`. "Universidade Federal · Sistemas de Informação" |
| Título (h1) | 3.9cqw / 600, line-height 1.25, `margin: 2cqw 0 .8cqw`, text-wrap pretty |
| Autoria | 2.25cqw itálico `--paper-mut2`. "Caio Nazareno · Trabalho final · {data do doc}" |
| Régua | 1px `--paper-rule`, `margin: 2.3cqw 0` |
| Parágrafo | 2.55cqw, line-height 1.62, `margin: 0 0 1.8cqw` |
| Subtítulo de seção | 2.75cqw / 600, line-height 1.4, `margin: 2.6cqw 0 1.1cqw` |

### Encaixe na página (fitPage)
O fluxo de texto (`flex:1; min-height:0; overflow:hidden`) **nunca corta um bloco no meio**: depois de cada render e de cada resize, qualquer bloco cuja base passe da altura do container é escondido (`display:none`). Recalcular em resize da janela, troca de documento, troca de tema e entrada/saída do fullscreen. Na implementação, um ResizeObserver no container é melhor que o resize da janela.

## 5.6 Diálogo Propriedades
Aberto pelo item Propriedades do menu Mais (`specs/07-reader.md`, "Propriedades"), no componente Diálogo (`06-components.md`). Título "Propriedades".

- **Abertura:** o diálogo só aparece quando os dados chegam. Se o command falhar, nada abre e um toast diz "Não foi possível carregar as propriedades"
- **Blocos:** Arquivo, Documento e Conversão, nessa ordem, cada um com o rótulo de seção (tom da home, `--tx-9`) e 18px entre eles
- **Linhas:** grid com o rótulo à esquerda (coluna de 112px, 12px `--tx-8`) e o valor à direita (13px `--tx-1`, quebra de linha em palavras longas), gap vertical 6px. Datas, tamanho e páginas em Mono 11. Uma linha sem valor não aparece
- **Datas:** completas, com ano: "18 de mar. de 2026, 21:30". A data de uma foto (Criado de JPG, `specs/13-imagens.md`) é mostrada sem conversão de fuso: a hora do relógio da câmera

| Bloco | Conteúdo |
|---|---|
| Arquivo | Nome, Local (projeto / pasta / pasta; "Raiz do workspace" fora de pastas), Formato (nome do formato, como no dropdown Converter), Tamanho, Criado (some se o filesystem não tem a data), Modificado |
| Documento | Título, Autor, Assunto, Palavras-chave (separadas por vírgula), Criado e Modificado internos, Páginas, e os campos de `extra`. Nomes conhecidos ganham rótulo: `creator` "Criado com", `producer` "Produtor", `version` "Versão do PDF", `comments` "Comentários", `revision` "Revisão"; os outros (front matter do MD) aparecem com o próprio nome, e listas viram texto separado por vírgula |
| Conversão | "Convertido de" com o original e "Derivados" com a lista. Cada item: o nome como link (estilo de link do app), e abaixo, em 12px `--tx-8`, "PDF → MD · {data}". Os avisos de desatualizado vêm embaixo do item, em 12px `--tx-7` com o ícone Lucide `triangle-alert` 12px. Clicar no nome fecha o diálogo e abre o documento |

Mensagens em 12px `--tx-8`, no lugar das linhas:

| Situação | Mensagem |
|---|---|
| Documento protegido | "Protegido por senha: metadados não extraídos"; num EPUB, que não tem senha, "Protegido por DRM: metadados não extraídos" (`specs/14-epub.md`) |
| Documento inválido | "Este arquivo não é um {formato} válido" (a mesma do palco) |
| Válido, sem proteção, sem metadados (conteúdo ilegível) | "Não foi possível ler os metadados" |
| Metadados extraídos, mas vazios (TXT, MD sem front matter) | "Nenhum metadado no arquivo" |
| Sem nenhuma conversão | "Nenhuma conversão" |

Avisos de desatualizado (`specs/04-documentos.md`): "O original mudou depois da conversão" e "O derivado foi modificado depois da conversão".
