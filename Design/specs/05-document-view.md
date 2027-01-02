# 05 · Visualização de documento

View padrão (`view = "doc"`). Coluna flex: cabeçalho (58px) + corpo (flex 1).

Aparência e medidas: `Design/v9/specs/telas/`, arquivos `documento`, `menu-converter`, `menu-mais` e `informacoes-*`.

## 5.1 Cabeçalho

Uma barra só, inspirada no GNOME Papers. Três áreas:

- **Esquerda:** botões de ícone "Voltar" (`arrow-left`), que volta para a Home ou, numa pré-visualização, para a Entrada, e "Mostrar/Recolher barra lateral" (`panel-left`).
- **Centro:** o nome do documento, uma linha com ellipsis. O caminho fica em Informações. Um derivado tem a etiqueta "derivado" ao lado do nome, que não o tira do centro (some no Android).
- **Direita:** os controles do formato (abaixo), "Converter" (5.2) e "Mais" (5.3).

**Página** (PDF, DOCX, ODT e EPUB paginado): campo numérico com a página atual e "de N". `Enter` ou sair do campo vai para a página; um valor inválido volta à atual; `Esc` cancela. `Enter` e `Esc` tiram o foco do campo. O que foi digitado é descartado, sem mudar a página, quando a janela perde o foco ou o clique deixa o documento ("Voltar" e a sidebar) ou cai num link dele. MD, TXT e RTF rolam e não têm o campo.

Os dois menus fecham com clique fora e com `Esc`, e abrir um fecha o outro. Numa barra estreita, "Converter" vira só o ícone e o título encolhe primeiro. A pré-visualização da Entrada põe os controles dela no lugar de Converter e Mais.

Os controles dos outros formatos no cabeçalho:

- **Tabelas:** o texto e os botões próprios da `15-tabela.md`, menos o zoom.
- **Imagens:** as dimensões ("4032 × 3024"), discretas.
- **EPUB:** `17-epub.md`, "Controles".

## 5.2 Dropdown "Converter"

No [dropdown](06-components.md#dropdown), com o título "Converter para". Cada formato é um item com o ícone `file-text`:

| Formato | Rótulo |
|---|---|
| PDF | PDF |
| DOCX | Documento do Word |
| MD | Markdown |
| TXT | Texto simples |
| EPUB | Livro EPUB |

- PNG, JPG e EPUB entram como destinos pelos pares da spec 08.
- No fim, em texto discreto: "O original não muda."
- Só aparecem os formatos para os quais o documento aberto pode ser convertido (`specs/08-conversao.md`); sem nenhum, o botão Converter fica desabilitado.
- Clique num item: ver [fluxo de conversão](07-state-interactions.md#conversão).

## 5.3 Menu "Mais"
No [dropdown](06-components.md#dropdown), cada item com o seu ícone (`menu-mais`):

1. Renomear
2. Mostrar na pasta (`specs/10-compartilhamento.md`)
3. Copiar arquivo (`specs/10-compartilhamento.md`)
4. Informações (5.6; `specs/07-reader.md`)
5. Mover para lixeira

- **Renomear** (`specs/04-documentos.md`, "Operações"): abre o [diálogo de nome](06-components.md#diálogo-de-nome) "Renomear", com o nome sem a extensão no campo e a extensão como sufixo, que não muda. Renomeado, o documento continua aberto com o nome novo, a sidebar mostra o nome novo e o toast confirma "Renomeado para {nome}".
- **Mover para lixeira** (`specs/01-integridade.md`): sem confirmação, porque a Lixeira do Folio restaura o arquivo (`specs/11-lixeira.md`, `13-lixeira.md`). O documento sai da sidebar, a área principal volta para a Home e o toast confirma "{nome} foi para a lixeira". Se a mudança falhar, o toast de erro avisa e o arquivo fica onde está.
- **Mostrar na pasta** e **Copiar arquivo:** `specs/10-compartilhamento.md`.

## 5.4 Palco (stage)
Ocupa tudo abaixo do cabeçalho, sem margem, borda nem fundo próprio: o documento fica direto sobre `--bg`.

### Botões flutuantes

No canto inferior direito do palco, empilhados: "Mais zoom" (`zoom-in`), "Menos zoom" (`zoom-out`) e "Tela cheia" (`maximize`).

- O zoom atual aparece ao lado por um instante quando muda, e fica no title: "Mais zoom · 100%".
- Não cobrem a barra de abas das planilhas nem a barra de rolagem.
- O que já passa do palco ganha no fim uma folga da altura dos botões; o que cabe não rola. A folga não conta na posição de leitura: o fim do texto é 100%, e dali Page Down vai ao capítulo seguinte; ir a 100% mostra as últimas linhas acima dos botões.
- Somem no fullscreen (`14-fullscreen.md`).

### Área de leitura

O documento ocupa a área toda e rola nela. Cada formato diz como: a página (5.5), a tabela (`15-tabela.md`), a imagem (`16-imagem.md`) e o livro (`17-epub.md`).

### Fullscreen
O documento ocupa a tela inteira: janela, sidebar, cabeçalho e botões flutuantes saem da frente. Especificado em [14-fullscreen](14-fullscreen.md).

## 5.5 Página do documento

**MD, TXT e RTF** numa folha, como na tela `documento`:

- Folha `--paper` centralizada, com até 780px de largura, raio 10, sem borda nem sombra, e a altura do conteúdo. A altura mínima é a menor entre a da tela `documento` e a do palco menos as margens: uma nota curta não rola. O espaço abaixo de uma folha que passa do palco não conta na posição de leitura: o fim da folha no fundo do palco é 100%. Quem rola é a área de leitura, não a folha, e a barra de rolagem fica na borda do palco. Num palco estreito, as margens são as menores da tela `documento-estreito`.
- Texto em `--font-serif` (Literata), 17px, linha 1,65, na cor `--paper-tx`. Os títulos, as margens e a régua seguem `Design/v9/specs/telas/documento.md`; os níveis de título abaixo do segundo usam o estilo do segundo.
- O zoom multiplica a folha inteira: largura máxima, texto, margens e altura mínima. A margem lateral só cresce enquanto a folha cresce: no máximo 74/780 da largura do palco. O recuo de cada nível de lista e de citação também tem um teto proporcional ao palco. O espaço em volta da folha não muda. Acima da largura do palco, a folha ocupa o que há e o texto continua quebrando nela; uma tabela ou um bloco de código largo rola dentro de si.
- Código em `--font-mono`, sobre `--paper-alt`, em bloco e em linha. Tabelas, citações e listas usam `--paper-rule` e `--paper-mut`.

**PDF, DOCX e ODT** mostram as páginas do próprio documento, com a tipografia, as margens e o papel dele, direto sobre `--bg`. Em 100%, a página tem a largura do palco (`specs/07-reader.md`). O ODT usa as páginas e os controles do PDF (spec 16).

## 5.6 Janela Informações

Aberta por "Informações" no menu Mais, no menu de contexto e na sidebar do livro, para qualquer documento. Dados em `specs/07-reader.md`, "Informações". Em duas colunas:

- **Esquerda:** a capa (`04-home.md`, "Capa") ocupa a coluna inteira. Numa janela estreita, ela vai para cima, menor.
- **Direita,** com rolagem própria:
  1. Título, subtítulo quando existe, e autor, como etiqueta com o ícone `user-round`
  2. Descrição, quando existe
  3. Grade de rótulo e valor em 3 colunas (2 e depois 1 quando falta largura), com os campos da tabela abaixo
  4. Assuntos, em etiquetas com o ícone `tag`
  5. Conversões: origem e derivados; clicar abre o documento
  6. Botão principal "Abrir" (`book-open`), quando a janela foi aberta da biblioteca

- **Abertura:** a janela só aparece quando os dados chegam. Se o command falhar, nada abre e um toast diz "Não foi possível carregar as informações"
- **Autor e assunto são botões:** fecham a janela, limpam a pesquisa e os filtros e abrem a biblioteca filtrada por aquele valor
- **Datas:** completas, com ano: "18 de mar. de 2026, 21:30". A data de uma foto (`specs/13-imagens.md`) é mostrada sem conversão de fuso: a hora do relógio da câmera
- Campo sem valor não aparece

| Bloco | Conteúdo |
|---|---|
| Arquivo | Nome, Local (projeto / pasta / pasta; "Raiz do workspace" fora de pastas), Formato (nome do formato, como no dropdown Converter), Tamanho, Criado (some se o filesystem não tem a data), Modificado |
| Documento | Título, Autor, Assunto, Palavras-chave (separadas por vírgula), Criado e Modificado internos, Páginas, e os campos de `extra`. Nomes conhecidos ganham rótulo: `creator` "Criado com", `producer` "Produtor", `version` "Versão do PDF", `comments` "Comentários", `revision` "Revisão"; os outros (front matter do MD) aparecem com o próprio nome, e listas viram texto separado por vírgula |
| Conversão | "Convertido de" com o original e "Derivados" com a lista. Cada item: o nome como link (estilo de link do app), e abaixo, em texto discreto, "PDF → MD · {data}". Os avisos de desatualizado vêm embaixo do item, em texto discreto, com o ícone Lucide `triangle-alert`. Clicar no nome fecha o diálogo e abre o documento |

Mensagens em texto discreto, no lugar das linhas:

| Situação | Mensagem |
|---|---|
| Documento protegido | "Protegido por senha: metadados não extraídos"; num EPUB, que não tem senha, "Protegido por DRM: metadados não extraídos" (`specs/14-epub.md`) |
| Documento inválido | "Este arquivo não é um {formato} válido" (a mesma do palco) |
| Válido, sem proteção, sem metadados (conteúdo ilegível) | "Não foi possível ler os metadados" |
| Metadados extraídos, mas vazios (TXT, MD sem front matter) | "Nenhum metadado no arquivo" |
| Sem nenhuma conversão | "Nenhuma conversão" |

Avisos de desatualizado (`specs/04-documentos.md`): "O original mudou depois da conversão" e "O derivado foi modificado depois da conversão".

No Android, a janela fica em uma coluna, com a capa em cima.

## Critérios de aceite da barra e da janela Informações

- [ ] PDF, DOCX e ODT vão para a página digitada; um valor inválido volta à atual.
- [ ] Zoom e tela cheia funcionam pelos botões flutuantes, em todos os formatos.
- [ ] Em 360px, com um nome longo, nada estoura e o título encolhe primeiro.
- [ ] Senha, inválido, falha, truncado e pré-visualização da Entrada continuam funcionando.
- [ ] A janela Informações mostra arquivo, metadados e conversões, em todos os formatos.
- [ ] Clicar no autor ou num assunto abre a biblioteca filtrada só por ele.
