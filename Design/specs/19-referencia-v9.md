# 19 · Referência v9

O design aprovado é a página **`Design/v9/folio-v9.html`**. Abra no navegador: ela é interativa, tem as fontes embutidas, e a faixa "Telas" leva a cada estado. O CSS e o JavaScript dela são legíveis no próprio arquivo. As capturas estão em `Design/v9/telas/`: `nome.webp` no escuro, `nome-claro.webp` no claro e `nome-estreito.webp` numa janela estreita.

A implementação em React reproduz essa página **à risca**. Não é inspiração.

## Quem manda em quê

1. **Aparência** (cor, tamanho, espaço, raio, peso, alinhamento, ordem dos elementos, ícone, hover, foco): manda a referência. Se outra spec tiver um valor diferente, vale a referência, e a outra spec é corrigida no mesmo commit.
2. **Comportamento, dados, erros, acessibilidade e Android:** mandam as specs de cada área.
3. **Onde a referência não mostra** (Entrada, Lixeira, tabelas, imagens, diálogos, erros): use as peças dela, com os mesmos valores. Não invente variação.
4. **Dúvida ou impossibilidade:** quem implementa para e pergunta. Não aproxima nem "melhora".

O código da referência não é portado: o app usa Tailwind, tokens e os componentes dele. O que se copia são os valores e o resultado na tela.

## O que é só da demonstração

A faixa "Telas", a moldura em volta da janela, os documentos de exemplo, os desenhos das capas e a troca de sidebar ao clicar em "Tela cheia".

## Diferenças permitidas

| No app | Por quê |
|---|---|
| Projetos são uma árvore com pastas | A referência mostra só os projetos fechados. As linhas têm a mesma aparência; os níveis de dentro recuam 14px |
| Página e capítulo com números reais | Os da referência são exemplos |
| Pin nas linhas de Favoritos e Recentes | Função que já existe (`03-sidebar.md`) |
| Clicar num projeto abre a árvore, em vez de filtrar a biblioteca | A árvore é a navegação por pastas; filtrar por projeto fica no filtro Projeto |
| Em PDF, DOCX e ODT, a página em 100% tem a largura do palco, e não 780px | São as páginas do próprio documento (`05-document-view.md`, 5.5) |
| Pesquisa da sidebar com filtros de formato | Função que já existe (`03-sidebar.md`, "Busca") |
| Tela cheia de verdade | `14-fullscreen.md` |
| Controles nativos do WebKitGTK (rolagem, seleção de texto) | Vêm do motor |

Qualquer outra diferença precisa da aprovação do mantenedor e entra nesta tabela.

## Onde está cada coisa

Tudo foi extraído da referência por script para `Design/v9/specs/`. Comece pelo `README.md` de lá:

| Preciso de | Arquivo em `Design/v9/specs/` |
|---|---|
| A tela que vou fazer, elemento por elemento | `telas/` |
| Fontes e estilos de texto | `01-tipografia.md` |
| Cores nos dois temas | `02-cores.md` |
| Ícones, com o nome no Lucide | `03-icones.md` |
| Prévias dos documentos | `04-previas.md` |
| Raios, espaços, sombras e movimento | `05-medidas.md` |
| Mouse, foco e pressionado | `06-estados.md` |
| Janela estreita | `07-larguras.md` |
| Interações | `09-comportamento.md` |
| Textos | `10-textos.md` |

Mudou a referência, rode `node Design/v9/extrator/run.mjs` e commite o resultado junto. Os arquivos gerados não são editados à mão.

## Como conferir

Cada etapa de interface só é aceita depois desta conferência, feita por quem coordena, no app de verdade (WebKitGTK):

1. App e referência com a mesma área de janela (1410×898), a mesma tela e o mesmo tema.
2. Captura dos dois, lado a lado, no escuro e no claro, e numa janela estreita.
3. Conferência elemento por elemento com a spec da tela: posição e tamanho com até 1px de diferença, e cor, raio, fonte e peso iguais.
4. Hover, foco, menu aberto e estado vazio também entram.
5. Qualquer diferença fora de "Diferenças permitidas" volta para correção. "Parecido" não é aceito.
6. As capturas vão para o mantenedor aprovar **antes do commit**.

Quem implementa recebe no brief o arquivo da tela em `Design/v9/specs/telas/`, as capturas dela e os guias que valem para a task, e devolve a lista do que não conseguiu reproduzir.

## Critérios de aceite

- [ ] Todas as telas de `Design/v9/specs/telas/` passam na conferência, no escuro e no claro.
- [ ] A paleta do app tem os valores de `02-cores.md`, sem cor fixa em componente.
- [ ] Numa janela estreita, a disposição é a das capturas `-estreito`.
- [ ] Toda diferença que restar está na tabela "Diferenças permitidas".
