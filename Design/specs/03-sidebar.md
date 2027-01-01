# 03 · Sidebar

Aparência e medidas: `Design/v9/specs/telas/biblioteca.md`. Esta spec diz o que cada peça é e faz.

Ordem, de cima para baixo: logo, Importar, busca, Todos os documentos, Entrada, Lixeira, Favoritos, Projetos, Recentes e rodapé. O logo, o Importar, a busca e o rodapé ficam fixos; o resto rola.

## 3.1 Header (logo)

- **Logo:** o símbolo e o nome, na cor `--tx-2` ([09-assets](09-assets.md)). Clique: vai para a **Home** (`04-home.md`). Rótulo acessível "Ir para Documentos".
- **Recolher:** botão de ícone à direita (`02-layout.md`, "Recolher a sidebar").

## 3.2 Ações

### Botão "Importar documento"

Botão cheio, na largura toda, com o ícone Lucide `plus`. Clique: abre o seletor de arquivos da importação (`specs/09-entrada.md`).

### Campo de busca

Campo com o ícone Lucide `search` e o placeholder "Pesquisar documentos". Com texto, um botão `x` (title "Limpar busca") no fim do campo; o botão nativo do `type="search"` fica escondido. Ver "Busca".

## 3.3 Área rolável
As linhas são a [linha de navegação](06-components.md) e os títulos, o [rótulo de seção](06-components.md).

### Todos os documentos

Primeira linha de navegação, acima da Entrada: ícone `library`, "Todos os documentos" e o total. Abre a Home sem pesquisa nem filtros e fica selecionada enquanto a Home está assim.

### Entrada

Linha de navegação (`specs/09-entrada.md`, "Interface") com o ícone Lucide `inbox`, "Entrada" e a contagem de documentos. Sem contagem até a primeira listagem.

- Clique: abre a Entrada na área principal, e a linha fica selecionada (`aria-current="page"`).
- Some quando a pasta da Entrada está dentro do workspace aberto.

### Lixeira

Linha de navegação logo abaixo da Entrada, com o ícone `trash-2` e a contagem de itens. Abre a Lixeira na área principal e fica selecionada enquanto ela está aberta. Comportamento em `specs/11-lixeira.md`; a view, em `13-lixeira.md`.

### Favoritos

- Linha: a miniatura do documento ("Miniaturas") ou, para uma pasta, o ícone `folder`; o nome, uma linha com ellipsis; e o [botão de pin](06-components.md#botão-de-pin) à direita.
- Vazio: "Fixe uma pasta ou documento com o pin para vê-lo aqui.", em texto discreto.
- Clique: documento abre; pasta expande ou recolhe o projeto na árvore.
- Ordem: a de inserção dos favoritos.

### Busca

Comportamento e ordem dos resultados em `specs/06-busca-favoritos-recentes.md`. A apresentação:

- **Ao digitar:** 150 ms depois da última tecla, a área rolável mostra só os resultados. Apagar o texto, `Esc` no campo ou o `x` voltam às seções.
- **Filtros de formato:** botões PDF, DOCX, MD, TXT, CSV, JPEG, PNG, XLSX, ODS, EPUB e RTF logo acima dos resultados, com as cores e os estados do filtro da Home (`04-home.md`) num tamanho menor (texto de 12px, 23px de altura; na gaveta e no Android a área de toque continua com 44px, `12-android.md`), que quebram em mais de uma linha quando não cabem. Combinam entre si; nenhum ligado é todos. Os filtros de projeto e pasta do core ficam sem tela.
- **Resultados:** rótulo de seção "Resultados", e cada documento numa linha de navegação: miniatura, o nome e, abaixo, em texto discreto, onde ele está ("Faculdade/TCC"; nada na raiz). O documento aberto fica selecionado. Clique abre; os resultados continuam até a busca ser limpa.
- **Sem resultado:** "Nenhum documento encontrado", em texto discreto.
- `Enter` no campo abre o primeiro resultado.
- As linhas têm o menu de contexto e o arraste das linhas de documento da árvore (`specs/10-compartilhamento.md`).

### Projetos

Uma árvore. As linhas têm a aparência da linha de projeto da referência, que mostra só projetos fechados.

**Projeto ou pasta:** ícone, nome, botão de pin e a quantidade de documentos. Clique abre e fecha (`aria-expanded`). O ícone é `folder` fechado e `folder-open` aberto, em crossfade (`01-tokens.md`, "Motion"), ou o ícone escolhido ("Ícone de projeto e pasta").

**Documento:** nome com ellipsis e botão de pin, recuado 14px por nível. O documento aberto fica selecionado. Clique abre o documento.

**Subpastas e documentos sem projeto:** a raiz lista os projetos e, depois deles, os documentos fora de qualquer projeto, como linhas de arquivo. Uma pasta aberta mostra suas subpastas (mesma linha de projeto) e depois seus documentos, cada nível recuado 14px. O conteúdo de cada pasta é carregado ao abri-la (`specs/03-workspace.md`).

**Outro workspace dentro deste:** a pasta aparece na árvore e, aberta, mostra "Esta pasta é outro workspace", em texto discreto, no lugar do conteúdo.

**Mudança por fora:** a árvore se atualiza ao voltar à janela e ao expandir uma pasta (`specs/05-indexacao.md`, "Quando a indexação roda"), sem fechar as pastas abertas. Durante um arraste ou com um diálogo de nome aberto, a atualização espera. Falhas seguidas mostram um aviso só: o próximo vem depois de um pedido que dê certo.

**Abrir e fechar pastas:** o conteúdo da pasta cresce e encolhe em altura, do zero até o tamanho dele e de volta, em 320ms com a curva do Folio (`cubic-bezier(.32,.72,.34,1)`: começa rápida e desacelera no fim), com um fade de opacidade no mesmo tempo. Ao abrir, o conteúdo entra montado e fechado e se expande no quadro seguinte; ao fechar, encolhe e só sai da árvore quando a animação termina. Enquanto encolhe, não recebe foco nem clique (`inert`). Com "reduzir movimento" ligado no sistema, abre e fecha na hora. A altura anima por `grid-template-rows` (`0fr` ↔ `1fr`), não por `height` fixa: a pasta pode ter qualquer número de linhas.

Estado inicial: todas as pastas fechadas.

Vazio: workspace sem projetos e sem documentos na raiz mostra "Este workspace ainda não tem documentos.", no estilo do vazio de Favoritos. O texto só aparece depois que a raiz foi listada, para não piscar durante o carregamento.

### Menu de pasta

Clique direito numa linha de projeto ou pasta, da árvore ou dos Favoritos (`specs/10-compartilhamento.md`, "Onde as ações aparecem"), no dropdown de `06-components.md`:

1. **Renomear** (`specs/03-workspace.md`, "Operações em projetos e pastas"): o [diálogo de nome](06-components.md#diálogo-de-nome) "Renomear pasta", com o nome inteiro no campo. Renomeada, a árvore lista de novo e o toast confirma "Renomeado para {nome}".
2. **Mostrar na pasta:** o gerenciador de arquivos abre o próprio diretório.
3. **Ícone:** ver "Ícone de projeto e pasta".
4. **Mover para lixeira**: pede confirmação, porque leva tudo o que está dentro. O Dialog "Mover para a lixeira" diz "{nome} e tudo o que está dentro vão para a Lixeira do Folio, de onde podem ser restaurados. Depois de 30 dias, são apagados de vez." e tem o botão "Mover para lixeira" na variante Perigo. Confirmado, a pasta sai da árvore e o toast confirma "{nome} foi para a lixeira".

Depois de renomear ou mandar para a lixeira, o documento aberto é lido de novo: o caminho dele pode ter mudado, ou ele pode ter ido junto para a lixeira (o palco mostra então "não está mais no disco", `specs/07-reader.md`).

### Arrastar para mover

Comportamento em `specs/10-compartilhamento.md`, "Arrastar para mover". Aparência, que a referência não mostra:

- **Pasta de destino** (a linha sob o cursor): fundo `--surf-3` e contorno 1px `--accent`, no raio da linha.
- **Documento arrastado:** um rótulo ao lado do cursor (+14 px, +10 px), com o ícone `file-text` e o nome, truncado em 240 px, com a superfície do menu (`06-components.md`). Some ao soltar, ao cancelar ou quando o cursor sai da janela (o arraste do sistema mostra o próprio ícone).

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
- **Onde aparece:** na linha da árvore, no lugar do ícone de pasta, com as mesmas cores (aberto `--nav-accent`, fechado a cor do texto da linha) e sem o crossfade. Um nome fora da lista aparece como a pasta padrão.

### Recentes

- Linha: miniatura, nome com ellipsis e botão de pin.
- Vazio: "Os documentos que você abrir aparecem aqui.", em texto discreto, só depois da primeira resposta.

## 3.4 Rodapé

- **Primeira linha:** avatar com a inicial, a pasta do workspace e o resumo ("15 arquivos · 38 MB").
- **Segunda linha:** três botões de mesma largura: Fontes (`a-large-small`), Idioma (`languages`, [11-i18n](11-i18n.md)) e Tema (`sun-moon`).
- **Tema:** abre um menu com "Claro", "Escuro" e "Sistema", com o atual marcado (`07-state-interactions.md`, "Tema").

### Seletor de fontes

Popover (folha inferior no layout de gaveta) com duas partes, **Interface** e **Leitura**. Cada uma mostra a fonte atual e abre a lista:

- "Padrão (Cantarell)" ou "Padrão (Literata)" primeiro e, depois, as famílias instaladas no sistema, em ordem alfabética, cada nome escrito na própria fonte.
- Busca no topo, sem diferenciar acento nem maiúscula. Setas, `Enter` e `Esc` funcionam. Sem nenhuma família encontrada, "Nenhuma fonte encontrada" aparece no lugar da lista, com a aparência da frase da busca de documentos, e é anunciada ao leitor de tela.
- Só as linhas visíveis são renderizadas: um sistema pode ter centenas de famílias.
- A parte Leitura mostra uma frase de exemplo.
- A escolha vale na hora e fica salva (`specs/02-persistencia.md`). No EPUB, o livro é repaginado sem perder o lugar.
- No Android, sem a lista do sistema, só o padrão aparece.

### Miniaturas

Favoritos (documentos), Recentes e os resultados da busca mostram a capa do documento (`04-home.md`, "Capa") no lugar do ícone, numa caixa de 24×34. Uma pasta fixada mantém o ícone.

- A caixa fica vazia, no tamanho dela, enquanto o documento não está na lista da biblioteca. Se a biblioteca falhou, entra o modelo do formato, com o nome do arquivo.
- Com a sidebar escondida (coluna recolhida ou gaveta fechada), as capas não são pedidas; as já recebidas continuam.

### Critérios de aceite do seletor e das miniaturas

- [ ] Trocar cada fonte muda a tela na hora e continua depois de reabrir o app, sem piscar a fonte padrão.
- [ ] "Padrão" devolve Cantarell e Literata.
- [ ] Uma fonte desinstalada cai no padrão sem erro.
- [ ] A lista rola sem travar com centenas de famílias, e a busca acha pelo nome sem acento.
- [ ] O rodapé não estoura na sidebar nem na gaveta.
