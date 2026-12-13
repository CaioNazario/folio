# 03 · Sidebar

## 3.1 Header (logo)
- Altura 46px fixa, `padding: 0 14px`, flex com `align-items:center; gap:9px`
- `border-bottom: 1px solid --line-1`
- Logo: SVG inline com height 22px, viewBox 164×58, `color: --tx-1` (ver [09-assets](09-assets.md))
- Clique no logo: vai para a **Home** (`04-home.md`). Rótulo acessível "Ir para Documentos"

## 3.2 Ações
Container: `padding: 12px 12px 8px`, coluna, gap 8px.

### Botão "Importar documento"
- Largura 100%, `padding: 8px 10px`, gap 9px, alinhado à esquerda
- Borda 1px `--line-6`, raio 14, fundo `--surf-2`, texto `--tx-1` 13/500
- Hover: fundo `--line-3`, borda `--line-9`
- Ícone: Lucide `plus` 15px, stroke 3, cor `--plus`
- Clique: abre o seletor de arquivos da importação (`specs/09-entrada.md`). No protótipo ia para a Home, que agora abre pelo logo (3.1)

### Campo de busca
- `padding: 7px 10px`, gap 8px, raio 14, fundo `--surf-1`, borda 1px `--surf-4`
- Ícone Lucide `search` 13px, `--tx-1`
- Input sem borda nem outline, fundo transparente, 13px `--tx-1`, `flex:1; min-width:0`
- Placeholder: "Pesquisar documentos"
- Sem comportamento no protótipo (ver [10-known-issues](10-known-issues.md)). No produto, ver "Busca"
- Com texto, um botão `x` 13px `--tx-5` (hover `--tx-1`, title "Limpar busca") no fim do campo; o botão nativo do `type="search"` fica escondido

## 3.3 Área rolável
`flex:1; min-height:0; overflow-y:auto; padding: 6px 8px 12px`

### Rótulo de seção
11px / 600, uppercase, letter-spacing 0.04em, `--tx-5`. Padding `10px 8px 6px`. "Recentes" usa `16px 8px 6px`.

### Favoritos
- Rótulo: "Favoritos"
- Vazio: "Fixe uma pasta ou documento com o pin para vê-lo aqui." (`padding: 2px 8px 4px`, 12px, `--tx-10`, line-height 1.45)
- Linha: `padding: 5px 8px`, raio 12, gap 8, cursor pointer, hover fundo `--hover`
  - Ícone 13px `--tx-5`: `folder` para pasta; para arquivo, `sheet` se é CSV, XLSX ou ODS, `image` se é JPG ou PNG, `book-open` se é EPUB, senão `file`
  - Nome 13px `--tx-1`, uma linha com ellipsis
  - [Botão de pin](06-components.md#botão-de-pin) à direita
- Clique: arquivo abre o documento; pasta expande/recolhe o projeto na árvore
- Ordem: ordem de inserção dos favoritos

### Busca

Comportamento e ordem dos resultados em `specs/06-busca-favoritos-recentes.md`. A apresentação, que o protótipo não tem:

- **Ao digitar:** 150 ms depois da última tecla, a área rolável troca Favoritos, Entrada, Projetos e Recentes pelos resultados. Apagar o texto, `Esc` no campo ou o `x` voltam às seções.
- **Filtros de formato:** botões PDF, DOCX, MD, TXT, CSV, JPEG, PNG, XLSX, ODS, EPUB e RTF logo acima dos resultados, que quebram em mais de uma linha quando não cabem na largura da sidebar (gap 4px) (Mono 10px, maiúsculas, `padding: 2px 8px`, raio 10, borda 1px `--line-6`, `--tx-8`; ligado: borda `--nav-accent`, `--tx-1`). Combinam entre si; nenhum ligado é todos. Os filtros de projeto e pasta do core ficam sem tela na 0.1.0.
- **Resultados:** rótulo de seção "Resultados", e cada documento numa linha de navegação: chip de formato, o nome (13px `--tx-1`) e, abaixo, onde ele está ("Faculdade/TCC", Mono 10px `--tx-8`; nada na raiz). O documento aberto tem fundo `--surf-4`. Clique abre; os resultados continuam até a busca ser limpa.
- **Sem resultado:** "Nenhum documento encontrado", 12px `--tx-8`.
- `Enter` no campo abre o primeiro resultado.
- As linhas têm o menu de contexto e o arraste das linhas de documento da árvore (`specs/10-compartilhamento.md`).

### Divisor
1px, `margin: 12px 8px 2px`, `--line-2`

### Entrada
Não existe no protótipo (`specs/09-entrada.md`, "Interface"). Logo abaixo do divisor, antes de Projetos:
- [Linha de navegação](06-components.md) com `margin-top: 4px`: ícone Lucide `inbox` 13px `--tx-5`, rótulo "Entrada" 13px `--tx-1` e, à direita, a contagem de documentos num badge em tint, como os chips de formato: Mono 11px / 500, o número em `--inbox-badge` sobre a mesma cor a 15%, raio total (pílula), padding horizontal 6px, altura de linha 18px. Sem contagem até a primeira listagem
- Com a Entrada aberta na área principal, a linha fica selecionada: fundo `--surf-4` e `aria-current="page"`
- Clique: abre a Entrada na área principal
- Some quando a pasta da Entrada está dentro do workspace aberto

### Lixeira
Comportamento em `specs/11-lixeira.md`; aparência em `13-lixeira.md`. Linha de navegação logo abaixo da Entrada (ícone `trash-2`, contagem de itens em Mono), que abre a Lixeira na área principal e fica selecionada enquanto ela está aberta.

### Projetos
Cabeçalho: flex `space-between`, `padding: 10px 8px 6px`. Rótulo "Projetos" + contagem em Mono 11px `--tx-1` ("4").

**Linha de projeto (pasta)**
- `padding: 6px 8px`, raio 12, gap 8, `--tx-1`, hover fundo `--hover`, `margin-bottom: 1px`
- Chevron Lucide `chevron-right` 12px, em caixa de 12px. Aberto: `rotate(90deg)`, sem transição
- Ícone de pasta 14×14 com dois ícones sobrepostos (`folder` e `folder-open`) em crossfade:
  - Fechado: `folder` com opacidade 1 e scale 1; `folder-open` com opacidade 0 e scale .9
  - Aberto: o inverso
  - Opacidade 200ms ease; transform 260ms cubic-bezier(.32,.72,.34,1)
  - Cor: aberto `--nav-accent`, fechado `--icon` (180ms ease)
- Nome 13px
- Botão de pin (margin-left auto)
- Contagem Mono 10px `--tx-1`
- Clique na linha: abre/fecha

**Linha de arquivo (filho)**
- `padding: 5px 8px 5px 25px`, `margin-left: 7px`, `border-left: 1px solid --line-3` (guia vertical), gap 8
- Hover: fundo `--hover`
- **Selecionado:** overlay absoluto `inset: 0 0 0 -7px` (cobre a guia), raio 12, fundo `--surf-4`, `border-left: 2px solid --nav-accent`. O conteúdo fica acima (`position:relative`)
- Nome 13px `--tx-1`, ellipsis
- Botão de pin
- Clique: abre o documento (view "doc")

**Subpastas e documentos sem projeto** (não estão no protótipo): a raiz lista os projetos e, depois deles, os documentos fora de qualquer projeto, como linhas de arquivo. Uma pasta aberta mostra suas subpastas (mesma linha de projeto) e depois seus documentos, cada nível com a guia vertical e o mesmo recuo. O conteúdo de cada pasta é carregado ao abri-la (`specs/03-workspace.md`).

**Outro workspace dentro deste:** a pasta aparece na árvore e, aberta, mostra "Esta pasta é outro workspace" (12px `--tx-8`) no lugar do conteúdo.

**Abrir e fechar pastas:** o conteúdo da pasta cresce e encolhe em altura, do zero até o tamanho dele e de volta, em 320ms com a curva do Folio (`cubic-bezier(.32,.72,.34,1)`: começa rápida e desacelera no fim), com um fade de opacidade no mesmo tempo. Ao abrir, o conteúdo entra montado e fechado e se expande no quadro seguinte; ao fechar, encolhe e só sai da árvore quando a animação termina. Enquanto encolhe, não recebe foco nem clique (`inert`). Com "reduzir movimento" ligado no sistema, abre e fecha na hora. A altura anima por `grid-template-rows` (`0fr` ↔ `1fr`), não por `height` fixa: a pasta pode ter qualquer número de linhas.

Estado inicial: todas as pastas fechadas. A contagem ao lado de "Projetos" é o número de projetos na raiz.

Vazio (não está no protótipo): workspace sem projetos e sem documentos na raiz mostra "Este workspace ainda não tem documentos.", no estilo do vazio de Favoritos. O texto só aparece depois que a raiz foi listada, para não piscar durante o carregamento.

### Menu de pasta

Clique direito numa linha de projeto ou pasta, da árvore ou dos Favoritos (`specs/10-compartilhamento.md`, "Onde as ações aparecem"), no dropdown de `06-components.md`:

1. **Renomear** (`specs/03-workspace.md`, "Operações em projetos e pastas"): o [diálogo de nome](06-components.md#diálogo-de-nome) "Renomear pasta", com o nome inteiro no campo. Renomeada, a árvore lista de novo e o toast confirma "Renomeado para {nome}".
2. **Mostrar na pasta:** o gerenciador de arquivos abre o próprio diretório.
3. **Ícone:** ver "Ícone de projeto e pasta".
4. **Mover para lixeira** (cor `--danger`): pede confirmação, porque leva tudo o que está dentro. O Dialog "Mover para a lixeira" diz "{nome} e tudo o que está dentro vão para a Lixeira do Folio, de onde podem ser restaurados. Depois de 30 dias, são apagados de vez." e tem o botão "Mover para lixeira" na variante Perigo. Confirmado, a pasta sai da árvore e o toast confirma "{nome} foi para a lixeira".

Depois de renomear ou mandar para a lixeira, o documento aberto é lido de novo: o caminho dele pode ter mudado, ou ele pode ter ido junto para a lixeira (o palco mostra então "não está mais no disco", `specs/07-reader.md`).

### Arrastar para mover

Comportamento em `specs/10-compartilhamento.md`, "Arrastar para mover". Aparência, que o protótipo não tem:

- **Pasta de destino** (a linha sob o cursor): fundo `--hover-3` e contorno 1px `--nav-accent`, no raio da linha.
- **Documento arrastado:** um rótulo ao lado do cursor (+14 px, +10 px), com o ícone `file` 12px `--tx-5` e o nome em 12px `--tx-1`, truncado em 240 px; fundo `--pop`, borda 1px `--bar`, raio 12, sombra `--shadow-2`, `padding: 5px 9px`. Some ao soltar, ao cancelar ou quando o cursor sai da janela (o arraste do sistema mostra o próprio ícone).

### Ícone de projeto e pasta

Lista fechada do `specs/03-workspace.md` ("Ícones"): o core guarda o nome Lucide, e esta é a lista.

| Nome Lucide | Rótulo |
|---|---|
| (nenhum) `folder` | Pasta (o padrão) |
| `book-open` | Livro |
| `graduation-cap` | Estudos |
| `briefcase` | Trabalho |
| `file-text` | Documento |
| `scale` | Jurídico |
| `receipt` | Recibos |
| `heart-pulse` | Saúde |
| `house` | Casa |
| `plane` | Viagem |
| `camera` | Fotos |
| `music` | Música |
| `code` | Código |
| `star` | Importante |
| `users` | Pessoas |
| `wallet` | Finanças |

- **Escolha:** o item "Ícone" do menu de pasta abre um submenu ao lado (chevron `chevron-right` 13px `--tx-5` no item), com a grade 4×4: células 30×30, raio 12, ícone 15px `--icon`, hover e foco `--hover-3`, rótulo como `title` e nome acessível. O ícone atual tem borda 1px `--nav-accent`. A escolha vale na hora e fecha o menu; "Pasta" volta ao padrão.
- **Onde aparece:** na linha da árvore, no lugar do ícone de pasta, com as mesmas cores (aberto `--nav-accent`, fechado `--icon`) e sem o crossfade; e no card do projeto na Home (`04-home.md`). Um nome fora da lista aparece como a pasta padrão.

### Recentes
- Rótulo "Recentes"
- Linha: `padding: 5px 8px`, raio 12, gap 8, hover `--hover`
  - Nome 13px `--tx-1`, ellipsis
  - Botão de pin (margin-left auto)
  - Tempo relativo em Mono 10px `--tx-1` ("há 2 d")
- Sem ícone
- Vazio (não está no protótipo): "Os documentos que você abrir aparecem aqui.", no estilo do vazio de Favoritos, só depois da primeira resposta

## 3.4 Rodapé
`padding: 10px 14px`, `border-top: 1px solid --line-1`, flex, gap 9.

- **Avatar:** 22×22, raio 10, fundo `--line-5`, letra "C" 11/600 #a9b0b8, centralizada
- **Bloco de texto** (line-height 1.25):
  - "~/Documentos" 12px `--tx-1`
  - "1.284 arquivos · 3,2 GB" Mono 10px `--tx-1`
- **Seletor de idioma** (margin-left auto): botão com dropdown, à esquerda do seletor de tema (ver [11-i18n](11-i18n.md))
- **Seletor de tema**:
  - Grupo: flex, gap 2, padding 2, raio 14, fundo `--surf-2`, borda 1px `--line-6`
  - 3 segmentos de 24×20, raio 10, ícone 13px:
    - Lucide `sun`, title "Tema claro"
    - Lucide `moon`, title "Tema escuro"
    - Lucide `monitor`, title "Seguir o sistema"
  - Ativo: fundo `--surf-4`, ícone `--nav-accent`. Inativo: transparente, `--tx-10`
  - Transição: background e color 150ms ease
