# 06 · Componentes compartilhados

Medidas em `Design/v9/specs/` (`05-medidas.md` e a tela de cada peça); mouse, foco e pressionado em `06-estados.md`. Aqui fica o que cada componente é e onde se usa.

## Botões

| Variante | Aparência | Onde |
|---|---|---|
| **Cheio** | Fundo `--surf-3`, sem borda, 38px de altura, 15/700, raio 10 | Importar, Converter, ordenação, "Biblioteca", "Trocar pasta" |
| **Principal** | O cheio com fundo `--accent` e texto `--accent-tx` | "Abrir" em Informações, confirmação de diálogo, a ação principal da primeira execução e do acesso aos arquivos |
| **Ícone** | 38×38, sem fundo até o mouse passar, raio 9, ícone de 18px | Mais, recolher, novo projeto |
| **Flutuante** | 44×44, fundo `--surf-2`, borda `--bar`, raio 12, sombra `--shadow-1` | Zoom e tela cheia |
| **Perigo** | O cheio com o texto `--danger` | Esvaziar lixeira, confirmar exclusão de pasta |
| **Texto** | Só o texto, com o mouse da linha de menu | "Restaurar", ações em listas |

## Campo de texto

Fundo `--surf-2`, borda 1px `--line-3`, raio 12, 15px `--tx-1`, placeholder `--tx-8`. Foco: contorno de 2px `--accent`. Com erro: borda `--danger` e a mensagem abaixo do campo, em `--text-caption` `--danger`.

## Linha de navegação (sidebar)

38px de altura mínima, raio 8, ícone ou miniatura, nome com ellipsis e, à direita, pin e contagem em texto discreto com algarismos tabulares. Mouse em cima: `--surf-2`. Selecionada: `--surf-3` e texto `--tx-1`.

## Botão de pin
Aparece em favoritos, pastas, arquivos da árvore e recentes.
- Margin-left auto, `padding: 2px`, raio 8, ícone Lucide `pin` 12px
- Cor: fixado `--nav-accent`, não fixado `--tx-8`
- Opacidade: fixado 1; não fixado e linha em hover 0.85; caso contrário 0
- Hover no próprio botão: opacidade 1, cor `--accent`
- Transição: opacidade e cor 150ms ease
- title: "Adicionar aos favoritos" ou "Remover dos favoritos"
- Clique: `stopPropagation` (não abre a linha) e alterna o favorito
- O hover é rastreado **por linha e por contexto**: o mesmo arquivo em Recentes e na árvore são linhas diferentes

## Card

Fundo `--surf-1`, borda 1px `--line-3`, raio 14, padding 14, sem sombra. Quando é clicável, o mouse em cima muda o fundo para `--surf-2`. As listas da Entrada e da Lixeira são um card, com um divisor `--line-3` entre as linhas.

## Rótulo de seção

Na sidebar, nos menus e nos diálogos: `--text-caption` / 700 `--tx-8`. Na Home: `--text-heading` / 700 `--tx-1`. Nunca em maiúsculas.

## Dropdown

Fundo `--surf-2`, borda 1px `--bar`, raio 14, padding 9, sombra `--shadow-2`. Itens de 38px, raio 8, ícone de 18px à esquerda, mouse em cima `--surf-3`. Abre 8px abaixo do botão, alinhado à esquerda dele; sem espaço embaixo, abre 8px acima. Fica a pelo menos 10px da borda esquerda da janela e 12px da direita. Um por vez; clique fora e `Esc` fecham, e o botão fica com a aparência de pressionado enquanto está aberto. Sem animação. O item ativo de uma escolha única é um rádio.

## Diálogo
- Painel com fundo `--surf-2`, raio 17 e sombra `--shadow-2`
- Largura 440 (no máximo a janela menos 32), `padding: 18px`, altura máxima 80% da janela com rolagem interna, centralizado pelo layout (grid no fundo escurecido), nunca por `translate(-50%)`, que borra o texto numa altura ímpar (`hurdle.md`), z-index 50 (acima do dropdown, abaixo do toast)
- Fundo escurecido: `--bg` com 60% de opacidade
- Título em `--text-heading` / 700 `--tx-1`; à direita, o botão de ícone Fechar, com o ícone Lucide `x` e title "Fechar"
- Fecha com `Esc`, clique fora ou o botão Fechar; o foco volta para quem abriu
- Sem animação de entrada ou saída

## Diálogo de link externo
- Não é um componente do app: é o diálogo nativo do sistema, aberto pelo Rust (`specs/07-reader.md`, "Diálogo Abrir link externo?"). Um diálogo no WebView poderia ser respondido por um script. Os textos vêm do i18n (`document.externalLink`); o host e o endereço completo, do Rust

## Diálogo de nome
- Dialog (acima) com um formulário: o campo do nome, com rótulo acessível, foco e texto selecionado ao abrir, e o botão primário à direita, desabilitado com o campo vazio. `Enter` envia.
- Sufixo opcional logo depois do campo, em texto discreto, que não se edita (a extensão de um documento ao renomear).
- Quem valida o nome é o core: um nome recusado mostra o motivo abaixo do campo e o diálogo continua aberto. Fechar descarta o que foi digitado.

## Toast
- Absoluto: `bottom: 26px`, centralizado pela margem (`left: 0; right: 0; margin: 0 auto; width: fit-content`), não por `translateX(-50%)`, que borra o texto numa largura ímpar (`hurdle.md`). z-index 60
- Fundo `--accent`, texto `--accent-tx` 15/700, raio 12, `padding: 11px 20px`, sombra `--shadow-2`
- **Tom:** um ponto de 7px antes do texto, só quando há tom a dizer: `--success` no toast de sucesso, `--danger` no de erro (erro do backend, conversão que falhou, link que o Folio não abre, Informações que não carregam, importação que deixou arquivo de fora, seletor do sistema que não abriu). O ponto tem um anel de 2px `--accent-tx`, que o destaca do fundo do aviso
- Some sozinho após 2600ms. Um toast novo substitui o anterior e reinicia o timer
- **Fixo:** um toast fixo não some sozinho; fica até outro toast substituí-lo (a conversão em andamento, `specs/08-conversao.md`)
- **Ação:** um botão de texto opcional no fim ("Cancelar"), sublinhado, na cor do aviso
- Sem animação de entrada ou saída

## Marca do formato

O nome do formato em texto, 12/700, na cor dele (`--fmt-*`, `01-tokens.md`), sem fundo nem borda. Aparece na biblioteca, na Entrada e na Lixeira. O texto diz o formato, então a cor nunca é a única pista.

## Popover

Painel ancorado com conteúdo livre: filtros da Home, seletor de fontes, opções de leitura e balão de anotação. Radix Popover, com a aparência e a posição do dropdown. O foco volta à âncora ao fechar. No layout de gaveta, abre como folha inferior (`12-android.md`).
