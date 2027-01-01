# 04 · Home (biblioteca)

Aparência e medidas: `Design/v9/specs/telas/`, arquivos `biblioteca*` e `menu-*`.

A Home é a biblioteca: todos os documentos do workspace, com capa, pesquisa e filtros. Dados e regras em `specs/17-biblioteca.md`.

A área rola na vertical, com o conteúdo centralizado.

## Cabeçalho

Quebra de linha quando não cabe:

- **"Documentos"**, sem subtítulo.
- **Converter:** botão secundário com o ícone Lucide `arrow-left-right`. Abre a escolha do documento e do formato (`specs/08-conversao.md`).
- **Novo projeto:** botão de ícone, Lucide `folder-plus`, title "Novo projeto". Abre o [diálogo de nome](06-components.md#diálogo-de-nome).

Importar fica só na sidebar (`03-sidebar.md`).

## Pesquisa

- Ícone `search` e campo com o placeholder "Pesquisar na biblioteca" e, com texto, um botão `x` "Limpar pesquisa".
- À direita, o botão de **escopo** com `chevron-down`: "Tudo", "Título", "Autor", "Assunto", "Descrição", "Editora" ou "Idioma".
- Filtra 150 ms depois da última tecla. `Esc` limpa o texto.
- Trocar o escopo com texto filtra na hora, e a escolha devolve o foco ao campo. Só espaços é como sem pesquisa.
- Com pesquisa, o título da seção é "{n} resultados", mesmo com zero (se ela falha, "Resultados", com o aviso e o botão de tentar de novo), e a ordenação e a troca de grade e lista valem para os resultados. Até a primeira resposta, fica o que estava na tela. Uma pesquisa nova começa do topo. "Limpar filtros" limpa o texto e os filtros, mantendo o escopo.

## Filtros

Linha que quebra quando não cabe: Autor (`user-round`), Data (`calendar`), Assunto (`tag`), Idioma (`languages`), Formato (`file`) e Projeto (`folder`).

- **Botão:** ícone antes e `chevron-down` depois; um valor longo termina em reticências.
- **Ativo:** destacado (`biblioteca-filtrada`). Com um valor, o botão mostra o valor ("Machado de Assis"); com vários, o nome e a quantidade ("Autor · 2").
- **Menu:** popover com rolagem própria. Uma linha por valor, com checkbox, nome e contagem; os mais frequentes primeiro. Acima de 8 valores, um campo de busca no topo. Fica aberto ao marcar. Uma lista longa aparece em blocos de 100, e o bloco seguinte entra quando a rolagem ou o foco chega perto do fim; a busca procura em todos os valores, e reabrir ou mudar o texto volta ao primeiro bloco.
- **Data:** popover com duas partes: "Modificado" ("Qualquer data", "Últimos 7 dias", "Últimos 30 dias", "Este ano", "Anos anteriores") e "Ano de publicação ou criação", com os campos "De" e "Até". As duas se combinam.
  - "Modificado" é escolha única e vale na hora. Um ano vale 150 ms depois da última tecla, como o texto; um campo esvaziado vale na hora.
  - Um campo vazio deixa aquela ponta aberta. Só quatro dígitos, o primeiro de 1 a 9, são um ano: um ano incompleto, começado por zero ou que não é número é ignorado (não vai ao core nem deixa o botão ativo), e o que foi digitado fica no campo. Colar substitui o campo pelos quatro primeiros caracteres do texto, sem os espaços das pontas.
  - "De" maior que "Até" não tem resultado; os campos não são trocados nem corrigidos.
  - O botão ativo mostra o período ("Últimos 7 dias") ou os anos ("2010–2020", "Desde 2010", "Até 2020" ou, com as duas pontas iguais, "2015"); com período e anos, "Data · 2".
  - Com o teclado, `↑` e `↓` andam entre o período marcado e os dois campos; dentro do período, as setas trocam a escolha, como em qualquer grupo de radio, e `↓` no último período vai para "De". Uma seta segurada não troca o período: para antes dos radios e, dentro deles, não anda. `Tab` dá a volta pelo menu passando só pelo período marcado.
  - Com um período escolhido, a virada do dia com o app aberto repete a pesquisa, sem voltar ao topo.
- **Idioma:** o nome da língua no idioma da interface (`Intl.DisplayNames`).
- **Sem valor:** "Sem autor", "Sem assunto", "Sem idioma" e "Sem projeto", quando existem documentos assim.
- **Limpar:** com qualquer filtro ou texto, um botão sem borda com o ícone `x`, no fim da linha. Limpa tudo, menos o escopo.

Pesquisa, filtros e ordenação ficam como estavam ao abrir um documento e voltar. Não são lembrados entre aberturas do app.

## Continuar lendo

Os **3** documentos abertos por último. Some quando não há nenhum, e enquanto houver pesquisa ou filtro.

- **Card:** capa à esquerda. À direita: título, autor, barra de progresso e "34% · hoje".
- **Sem progresso,** a barra não aparece e a linha tem só o tempo.
- **Tempo:** dias de calendário desde a última abertura, no idioma da interface: "hoje", "ontem", "há 2 dias" (até 30), depois meses (de 30 dias) e, a partir de 365 dias, anos. Uma data no futuro conta como hoje. O dia muda à meia-noite local, também com a janela aberta.
- **Progresso:** abaixo do fim do documento, no máximo "99%", no card e na grade.
- **Menu:** botão direito ou toque longo no card abrem o menu do documento. O card não tem botão de três pontos.

## Todos os documentos

- **Cabeçalho:** "Todos os documentos" ou, com pesquisa ou filtro, "{n} resultados". À direita, a ordenação ("Recentes", "Título", "Autor", "Ano") e o botão que alterna entre grade (`layout-grid`) e lista (`list`). A escolha de grade ou lista é lembrada neste dispositivo.
- **Recentes:** pelo último acesso e, sem ele, pela modificação; um documento recém-aberto passa para o começo da lista. Por autor, os sem autor ficam no fim. Título e autor seguem a ordem alfabética do idioma da interface, com os números pelo valor ("Aula 2" antes de "Aula 10"). "Ano" é o ano que o item mostra quando não há progresso, do mais novo para o mais antigo. Uma data fora do que o app representa conta como sem ano: o item mostra só o formato e, na ordem por "Ano", fica no fim. Autor e ano empatam pelo título. A ordem escolhida vale até o app ser fechado, e ele reabre em "Recentes".
- **Grade:** cada item tem a capa, o título em uma linha, o autor ou "Sem autor" e a linha "EPUB · 34%", com o formato na cor dele. Sem progresso, o ano no lugar da porcentagem.
- **Lista:** capa, título e autor, assuntos, formato e ano (numa janela estreita, os assuntos, o formato e o ano somem, como na referência).
- **Ações:** clicar abre o documento. O botão `ellipsis-vertical` e o botão direito abrem o menu de contexto do documento (`specs/10-compartilhamento.md`).
- Só as linhas perto da área visível ficam no DOM, para a biblioteca continuar fluida com milhares de documentos.
- **Rolagem rápida:** de mais de 1.700 px em 100 ms, somados nos dois sentidos, ou de mais de 1.500 px num passo só (arrasto da barra; a roda rápida fica abaixo), em que os itens completos não são desenhados a tempo, a grade e a lista mostram itens simples: o contorno da capa e das linhas de texto, parados, sem menu, capa nem texto, também uma tela à frente no sentido da rolagem. Um salto único desse tamanho (`Home`, `End`) também conta; voltar a uma posição guardada não conta. Os itens completos voltam quando a rolagem cai para menos da metade disso ou para por 150 ms. O item com o foco e os vizinhos continuam completos. Os itens simples são ignorados pelo leitor de tela, e um item que só passou por eles não pede capa.
- **Atualização durante a rolagem:** com a lista na tela, uma atualização dela (escaneamento, metadados, importação) espera a rolagem parar por 250 ms, e no máximo 10 s, contados do pedido mais antigo ainda não atendido; uma resposta que ficou esperando enquanto chegava outro pedido é descartada, e a lista é pedida de novo. A primeira lista e as respostas de uma pesquisa ou filtro não esperam.
- Quando a largura muda (janela, sidebar), o primeiro documento visível continua visível.

## Capa

A prévia do documento, igual na Home, na sidebar, no leitor de livros e na janela Informações. **Cada formato tem o seu desenho:** capa para EPUB, primeira página para PDF, a própria imagem para PNG e JPEG, e um modelo por formato para os outros (página com título, página do Markdown, faixa azul do ODT, grade da planilha). As regras, as medidas e os SVG estão em `Design/v9/specs/04-previas.md`.

- Os modelos são desenhados pela interface, com o título real do documento (`title`). O do MD usa também a primeira seção (`section`, `specs/17-biblioteca.md`).
- A imagem só é pedida quando a capa chega perto da área visível, no máximo 4 por vez. Enquanto não chega, a caixa fica vazia, com o tamanho reservado. Se não houver imagem, entra o modelo.
- É decorativa para o leitor de tela: o nome do documento já está ao lado.
- Um pedido e uma imagem para cada versão do documento (id, tamanho e data), divididos por quem a mostra. As 200 últimas que saíram da tela ficam guardadas, das quais a mais antiga sai primeiro; fechar o workspace solta todas. Uma resposta sem imagem (vazia ou falha) só vale enquanto alguém a mostra: quem chega pede de novo, com o modelo ainda na tela, e a resposta vai para todos.

Regras do Folio para o que a referência não mostra:

1. O título do modelo ocupa até 160 de largura.
2. RTF é como `ata.svg` (sem barra, linhas contínuas); DOCX, como `trab.svg`. EPUB, PDF e imagem sem capa usam o de DOCX.
3. No ODT, o passo do título é 20, com a primeira base em 58; com 3 linhas, em 38.
4. No MD, cada linha extra do título desce o resto em 15, e o que passa da página é cortado. A seção fica em uma linha, com reticências.
5. MD sem seção: linhas contínuas a cada 10, a partir de y=52 (21 linhas).
6. Imagem ou página mais alta que a caixa encolhe até a altura dela, inteira e centralizada, com raio e sombra na imagem. A capa de EPUB continua cortada em 2:3.

## Estados

- **Carregando:** "Carregando documentos…", só depois de 300 ms.
- **Workspace vazio:** "Nenhum documento ainda. Importe um para começar." Só com o escaneamento terminado: enquanto ele roda, os documentos aparecem conforme são achados (a lista é pedida de novo no máximo uma vez por segundo) e a lista ainda vazia mostra "Carregando documentos…".
- **Nada encontrado:** "Nenhum documento combina com esta pesquisa." e o botão "Limpar filtros".
- **Falha:** "Não foi possível listar os documentos." e o botão "Tentar de novo".

## Critérios de aceite

- [ ] Todos os documentos do workspace aparecem, com capa quando há imagem e com a capa desenhada quando não há.
- [ ] A biblioteca aparece antes de os metadados serem lidos e se completa sozinha.
- [ ] Pesquisa, escopo e filtros funcionam sozinhos e combinados; "Limpar" volta ao começo.
- [ ] Abrir um documento e voltar mantém pesquisa, filtros e ordenação.
- [ ] "Continuar lendo" mostra os últimos 3 com o progresso certo e some durante uma pesquisa.
- [ ] Grade e lista alternam, e a escolha continua depois de reabrir o app.
- [ ] Importar, renomear, excluir, restaurar e converter atualizam a biblioteca.
- [ ] Os menus de filtro funcionam por teclado; no Android, abrem como folha inferior.
- [ ] Numa janela de 360px, nada passa da largura.
- [ ] Com 5.000 documentos, a rolagem continua fluida no WebKitGTK.
