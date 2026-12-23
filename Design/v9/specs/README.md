<!-- Gerado por Design/v9/extrator/run.mjs. Não edite à mão: mude a referência ou o extrator e rode de novo. -->

# Design v9, extraído da referência

Tudo o que está em `../folio-v9.html`, lido do que o navegador desenha. Para refazer depois de mudar a referência:

```sh
node Design/v9/extrator/run.mjs
```

| Arquivo | O que tem |
|---|---|
| [01-tipografia](01-tipografia.md) | Fontes, pesos e todos os estilos de texto |
| [02-cores](02-cores.md) | Paleta nos dois temas, cores dos formatos e das anotações, e onde cada uma aparece |
| [03-icones](03-icones.md) | Cada ícone, com o nome no Lucide, o tamanho e o lugar |
| [04-previas](04-previas.md) | Como funcionam as prévias dos documentos, formato por formato |
| [05-medidas](05-medidas.md) | Raios, espaços, sombras, alturas e movimento |
| [06-estados](06-estados.md) | Mouse em cima, foco e pressionado |
| [07-larguras](07-larguras.md) | O que muda em cada largura de janela |
| [08-css](08-css.md) | O CSS que vale e as sobras que não devem ser implementadas |
| [09-comportamento](09-comportamento.md) | O que acontece em cada interação |
| [10-textos](10-textos.md) | Todos os textos, tela por tela |

`previas/` e `icones/` têm os desenhos em SVG, e `../telas/`, as capturas no escuro, no claro e em janela estreita.

## Como usar na implementação

1. Abra a tela da task em `telas/` e a captura dela.
2. Copie os valores para os componentes do app com os tokens indicados. O CSS e o HTML da referência não são portados.
3. Confira mouse, foco e larguras nos arquivos 06 e 07.
4. O que for diferente e não estiver em "Diferenças permitidas" (`Design/specs/19-referencia-v9.md`) é defeito.

Os textos de 01, 04, 07 e 09 que explicam as regras são escritos à mão, em `../extrator/textos/`. O resto é gerado.

## Telas

- [Biblioteca em grade](telas/biblioteca.md)
- [Biblioteca em lista](telas/biblioteca-lista.md)
- [Biblioteca filtrada](telas/biblioteca-filtrada.md)
- [Filtro com dois valores](telas/biblioteca-dois-valores.md)
- [Pesquisa sem resultado](telas/biblioteca-vazia.md)
- [Projeto selecionado na sidebar](telas/biblioteca-projeto.md)
- [Biblioteca com a sidebar oculta](telas/biblioteca-sem-sidebar.md)
- [Menu do campo de pesquisa](telas/menu-campo.md)
- [Menu de filtro (Autor)](telas/menu-autor.md)
- [Menu de filtro (Data)](telas/menu-data.md)
- [Menu de ordenação](telas/menu-ordenar.md)
- [Menu do documento](telas/menu-documento.md)
- [Menu de fontes](telas/menu-fontes.md)
- [Menu de idioma](telas/menu-idioma.md)
- [Menu de tema](telas/menu-tema.md)
- [Aviso (toast)](telas/aviso.md)
- [Informações de um livro](telas/informacoes-livro.md)
- [Informações de um documento](telas/informacoes-documento.md)
- [Informações de um livro com subtítulo](telas/informacoes-subtitulo.md)
- [Livro com o sumário](telas/livro-sumario.md)
- [Livro com as anotações](telas/livro-anotacoes.md)
- [Filtro de anotações sem resultado](telas/livro-sem-anotacoes.md)
- [Livro com a página branca](telas/livro-pagina-branca.md)
- [Livro com a página escura](telas/livro-pagina-escura.md)
- [Opções de leitura](telas/livro-opcoes.md)
- [Balão de anotação nova](telas/anotacao-nova.md)
- [Balão de anotação existente](telas/anotacao-existente.md)
- [Trecho tachado e trecho sublinhado](telas/anotacao-tachada.md)
- [Documento](telas/documento.md)
- [Menu Converter](telas/menu-converter.md)
- [Menu Mais](telas/menu-mais.md)
