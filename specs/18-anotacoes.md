# 18 · Anotações

O usuário marca trechos de um livro EPUB e escreve notas sobre eles. O arquivo do livro nunca é alterado. A aparência está em `Design/specs/18-anotacoes.md`.

Só **EPUB reflowable e fixed-layout com texto**, no workspace. PDF, DOCX e os outros formatos ficam para depois: o Reader ainda não permite selecionar texto no PDF.

## A anotação

| Campo | Observações |
|---|---|
| `id` | UUID |
| `chapter` | A posição do capítulo no spine, a partir de 1 (spec 14) |
| `start`, `end` | O intervalo, em unidades UTF-16 do texto do capítulo sanitizado, como o frontend o conta; `end` não entra no intervalo |
| `quote` | O trecho marcado, até 10.000 caracteres |
| `style` | `highlight`, `underline`, `squiggly` ou `strikethrough` |
| `color` | `yellow`, `red`, `green`, `blue` ou `purple` |
| `note` | Texto livre, pode ser vazio, até 10.000 caracteres |
| `createdAt`, `updatedAt` | ms UTC, do `Clock` |

O core recusa intervalo vazio ou invertido, capítulo 0, `quote` só com espaços e textos acima do limite.

**O livro mudou:** o `quote` existe para isso. Ao exibir, o frontend confere se o texto do intervalo ainda é o `quote`; se não for, procura o `quote` no capítulo e usa a ocorrência mais próxima de `start`. Sem nenhuma, a marca não é desenhada, mas a anotação continua na lista. Nada é apagado nem corrigido sozinho.

## Onde ficam

Uma nota é escrita pelo usuário e não pode ser refeita a partir do disco. Pelo princípio da spec 00, ela não pode morar só no banco.

- **Banco do workspace**, tabela `annotations`, criada pela migração desta spec: os campos acima e `document_id`, FK para `documents` (`ON DELETE CASCADE`), com índice por `document_id`. É o que o app consulta.
- **`.folio/annotations.json`**, no workspace, em todas as plataformas: a cópia de segurança, com todas as anotações agrupadas por documento. Cada documento leva o `RelativePath`, em bytes, o tamanho e o hash do conteúdo (spec 05), para ser achado sem o id.

**Gravação:** cada mudança grava o banco e depois reescreve o arquivo inteiro, de forma atômica (spec 01). Se a escrita do arquivo falhar, a operação vale mesmo assim, o erro vai para o log e a próxima mudança, ou a próxima abertura, tenta de novo.

**Recuperação:** quando o banco do workspace é criado do zero e o arquivo existe, o core o lê depois do escaneamento e do hash (spec 05), liga cada grupo ao documento de mesmo caminho e hash ou, sem ele, ao único documento de mesmo hash, e insere as anotações. Um grupo sem documento continua no arquivo e é tentado de novo a cada abertura.

- O arquivo tem um campo `version`. Uma versão mais nova que a conhecida não é lida nem sobrescrita.
- Um arquivo ilegível vira `annotations.json.corrupt`, nunca é apagado, e um novo é escrito a partir do banco.
- `annotations.json` como link simbólico é recusado, como o `folio.db` (spec 03).

## Ciclo de vida

| Situação | As anotações |
|---|---|
| Renomear ou mover, pelo Folio ou por fora com reconexão | Continuam: estão ligadas ao id |
| Mandar para a lixeira e restaurar | Somem da interface com o documento e voltam com ele |
| Documento ausente há mais de 30 dias | **O documento anotado não sai do índice** (exceção à spec 05). Continua oculto; se o arquivo voltar, a reconexão devolve as anotações |
| Item apagado de vez da lixeira | O mesmo: importar o livro de novo, com o mesmo conteúdo, traz as anotações |
| Conversão | O derivado não herda anotações |

Anotação só é apagada por um pedido do usuário.

## Commands

| Command | Recebe | Devolve |
|---|---|---|
| `list_annotations` | `id` do documento | As anotações, por capítulo e depois por `start` |
| `add_annotation` | `id` do documento, `NewAnnotation` (sem id e sem datas) | A `Annotation` criada |
| `update_annotation` | `annotationId`, `style`, `color`, `note` | A `Annotation` atualizada; o trecho não muda |
| `delete_annotation` | `annotationId` | nada |

Erros novos: `AnnotationsUnsupported` (formato que não é EPUB), `AnnotationNotFound`, `InvalidAnnotationRange`, `InvalidQuote` e `NoteTooLong`.

## Fora do escopo

- Anotar PDF, DOCX, imagens e tabelas.
- Desenho livre, caneta e borracha.
- Marcadores de página.
- Exportar anotações.
- Pesquisar nas anotações pela biblioteca: a lista do livro tem o próprio filtro.

## Critérios de aceite

- [ ] Um livro sem anotações devolve uma lista vazia.
- [ ] Criar, listar em ordem, mudar estilo, cor e nota, e excluir.
- [ ] Intervalo invertido, trecho vazio, texto acima do limite e formato que não é EPUB são recusados, cada um com o seu erro.
- [ ] Renomear, mover, excluir e restaurar o livro mantêm as anotações.
- [ ] Um livro anotado, ausente há mais de 30 dias, volta com as anotações; um sem anotações sai do índice como antes.
- [ ] Apagar o `folio.db` e reabrir o workspace recupera as anotações, também quando o livro foi renomeado nesse meio-tempo.
- [ ] Um `annotations.json` corrompido ou de versão mais nova não é perdido nem sobrescrito.
- [ ] O arquivo do livro nunca muda.
- [ ] `just check` verde.
