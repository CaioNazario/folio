<!-- Gerado por Design/v9/extrator/run.mjs. Não edite à mão: mude a referência ou o extrator e rode de novo. -->

# Comportamento da referência

O que a página faz, lido do código dela. Dados, erros e casos que ela não mostra ficam nas specs do app.

## Navegação

- Abrir um documento: clique no item da grade ou da lista, no card de "Continuar lendo" ou na linha da sidebar.
- **"Todos os documentos"** limpa pesquisa e filtros e volta à biblioteca. Fica selecionada só quando a biblioteca está sem pesquisa e sem filtro.
- **Projeto:** clique mostra a biblioteca filtrada só por ele, e a linha fica selecionada enquanto ele for o único projeto do filtro.
- **EPUB** troca a sidebar pela do livro; os outros formatos mantêm a do app, com o documento aberto selecionado em Favoritos e Recentes.
- **"Voltar"** e **"Biblioteca"** voltam à biblioteca com a pesquisa e os filtros como estavam.

## Biblioteca

- A pesquisa filtra a cada tecla, sem diferenciar acento nem maiúscula, no campo escolhido: Tudo, Título, Autor, Assunto, Descrição, Editora ou Idioma. Trocar o campo mantém o texto e devolve o foco a ele.
- Com pesquisa ou filtro, "Continuar lendo" some e "Todos os documentos" vira a contagem: "1 resultado", "4 resultados". Aparece "Limpar" no fim dos filtros.
- **Filtros:** Autor, Data, Assunto, Idioma, Formato e Projeto, nessa ordem. Valores do mesmo filtro somam; filtros diferentes se combinam.
- **Texto do botão ativo:** o valor, quando é um só; "Autor · 2", quando são vários; "1880 a 1900", "1880 a …" ou "Últimos 7 dias" na Data.
- **Lista de valores:** do mais usado para o menos usado e, no empate, por nome. A contagem considera a pesquisa e os outros filtros. Um valor marcado continua na lista mesmo com zero. O menu fica aberto para marcar vários.
- **Data:** o período é escolha única. "De" e "Até" só valem com 4 algarismos. Os dois se combinam.
- **Sem valor:** "Sem autor" e "Sem idioma" são opções do filtro. Na grade, "Sem autor" ocupa o lugar do autor.
- **Ordenar:** Recentes, Título, Autor (sem autor por último) e Ano (mais novo primeiro). Escolher fecha o menu.
- **Grade ou lista:** o botão mostra o ícone do modo para o qual vai mudar.
- **Item da grade:** título, autor e "EPUB · 34%"; sem progresso, o ano no lugar da porcentagem. **Na lista:** miniatura, título e autor, assuntos separados por vírgula e "EPUB · 1899", sempre com o ano.
- **Tempo:** "hoje", "ontem", "há 2 dias", "há 1 mês", "há 3 meses", "há mais de um ano".

## Menus

- Abrem 8 px abaixo do botão, alinhados pela esquerda. Sem espaço embaixo, abrem 8 px acima. Ficam a pelo menos 10 px da borda esquerda e 12 px da direita.
- Um menu por vez. Clicar no botão de novo, clicar fora ou `Esc` fecha. O botão fica com a aparência de pressionado enquanto o menu está aberto.

## Janela Informações

- Abre com o foco em "Fechar"; `Tab` circula só dentro dela. Fecha com "Fechar", `Esc` ou clique no fundo escurecido, e o foco volta ao botão que a abriu.
- Autor e assuntos são botões: fecham a janela e abrem a biblioteca filtrada só por aquele valor.
- "Abrir" só aparece quando a janela foi aberta da biblioteca.
- **Livro:** Editora, Publicado, Idioma, Formato, Tamanho, Extensão, Projeto, Progresso e Modificado. **Outros:** Criado em, Modificado, Idioma, Formato, Tamanho, Extensão, Projeto, Progresso e Arquivo.
- Sem progresso: "Não iniciado". A referência mostra "Autor não informado" e "Não informado" quando falta o dado.

## Livro

- Uma página por vez. Vira pelas setas nas bordas da página, por `←` e `→` e pelo campo de página. As setas ficam quase transparentes e acendem com o mouse em cima.
- O campo de página aceita um número ao confirmar; fora do intervalo, vai para a primeira ou a última.
- O sumário destaca o capítulo atual e acompanha a virada.
- **Opções de leitura:** cada escolha vale na hora, e o menu continua aberto.
- **Zoom:** muda o tamanho do texto do livro. No documento, muda o tamanho da página inteira, de 60% a 160%, em passos de 10%.

## Anotações

- Selecionar texto abre o balão sem criar nada. Escolher estilo ou cor, ou escrever a nota, cria a anotação: marca-texto e amarelo quando nada foi escolhido.
- Clicar numa marca abre o balão dela, com estilo e cor atuais pressionados, a nota e "Excluir". No balão de seleção nova não há "Excluir".
- Mudar estilo, cor ou nota atualiza a marca e o cartão na hora.
- O cartão mostra o trecho em até 3 linhas, a nota, a data e "Excluir". Clicar no trecho leva à página dele. Os cartões ficam agrupados por capítulo, na ordem do livro.
- O filtro procura no trecho e na nota, sem diferenciar acento.
- "Copiar trecho" confirma com o aviso "Trecho copiado".

## Aviso

Centralizado embaixo, some sozinho depois de 2,6 segundos. Um aviso novo substitui o anterior.

## Só da demonstração

Não fazem parte do design: a faixa "Telas", a mensagem "Já existe no Folio, fora deste mockup", os números fixos "1 de 9" e "Capítulo 1 de 148", abrir só dois documentos, "Tela cheia" apenas esconder a sidebar e os controles de edição, desenho e versões que sobraram no código.
