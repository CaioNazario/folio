# 18 · Anotações

Aparência e medidas: `Design/v9/specs/telas/`, arquivos `anotacao-*` e `livro-anotacoes`.

Marcar trechos e escrever notas no leitor de EPUB (`17-epub.md`). Dados e regras em `specs/18-anotacoes.md`.

## Balão

Selecionar texto com o mouse ou o teclado abre um balão junto da seleção. Clicar numa marca existente abre o mesmo balão, com os valores dela.

Popover (`06-components.md`), sempre dentro da janela; no Android, folha inferior:

1. **Estilo:** botões de ícone "Marca-texto" (`highlighter`), "Sublinhado" (`underline`), "Ondulado" (`spell-check`) e "Tachado" (`strikethrough`). Depois de um divisor, "Copiar" (`copy`) e, numa anotação existente, "Excluir" (`trash-2`).
2. **Cor:** cinco bolinhas: vermelho, amarelo, verde, azul e roxo.
3. **Nota:** campo de texto com o placeholder "Escreva uma nota".

- Escolher um estilo ou uma cor, ou começar a escrever a nota, cria a anotação. Os valores iniciais são os últimos usados na sessão; no começo, marca-texto amarelo.
- O estilo e a cor atuais ficam com a aparência de pressionado e `aria-pressed`.
- **A nota salva sozinha:** 400 ms depois da última tecla e ao fechar o balão, trocar de capítulo ou sair do livro. Se falhar, um toast avisa e o texto continua no campo.
- Fecha com `Esc`, clique fora ou virada de página.
- Excluir não pede confirmação.
- Selecionar texto não vira a página, e clicar numa marca também não.

## Marcas

| Estilo | Aparência |
|---|---|
| Marca-texto | Fundo na cor, a 42% |
| Sublinhado | Linha de 2px na cor, afastada 4px |
| Ondulado | Linha ondulada de 1,5px na cor, afastada 4px |
| Tachado | Linha de 2px na cor, sobre o texto |

- Tokens (`01-tokens.md`): `--ann-red`, `--ann-yellow`, `--ann-green`, `--ann-blue` e `--ann-purple`.
- Desenhadas com a CSS Custom Highlight API, sem mexer no HTML do capítulo. Onde ela não existe, cada trecho é envolvido por um elemento próprio.
- São refeitas ao trocar de capítulo, fonte, tamanho, largura ou modo. Uma seleção pode cruzar parágrafos e formatação.
- A seleção acontece dentro da shadow root do livro: usar `getComposedRanges` ou `shadowRoot.getSelection`, conforme o motor.

## Aba Anotações

Na sidebar do livro (`17-epub.md`, "Sidebar do livro"):

- **Filtro** no topo: "Filtrar anotações", sem diferenciar acento nem maiúscula, no trecho e na nota.
- **Grupos** por capítulo, na ordem do livro, com o rótulo do sumário.
- **Cartão:** barra vertical na cor, o trecho na fonte de leitura (até 3 linhas), a nota abaixo de um divisor, a data e o botão "Excluir".
- Clicar no cartão vai ao capítulo e à página do trecho. Se o trecho não existe mais no livro, vai ao início do capítulo.
- **Vazio** e **filtro sem resultado:** "Nada por aqui. Selecione um trecho do texto para anotar."

A pré-visualização da Entrada não tem anotações.

## Textos (i18n)

`epub.annotate.*` (estilos, cores, nota, copiar, excluir, filtro e estados) e `epub.sidebar.*`, em pt-BR e en (`11-i18n.md`), mais as mensagens dos erros novos de `specs/18-anotacoes.md`.

## Critérios de aceite

- [ ] No WebKitGTK, selecionar um trecho abre o balão, e os quatro estilos e as cinco cores aparecem no lugar certo, nos dois temas.
- [ ] Uma seleção que cruza parágrafos e itálico vira uma anotação só.
- [ ] A nota sobrevive a fechar o balão, trocar de capítulo e fechar o app logo depois de digitar.
- [ ] As marcas continuam no lugar depois de mudar fonte, tamanho, largura e modo.
- [ ] Clicar num cartão leva à página do trecho; o filtro acha pelo trecho e pela nota.
- [ ] Uma anotação cujo trecho sumiu do livro continua na lista.
- [ ] O balão funciona só com o teclado.
- [ ] Validado no WebView do Android.
