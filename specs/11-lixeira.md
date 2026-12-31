# 11 · Lixeira do Folio

A Lixeira do Folio substitui a lixeira do sistema, no Linux e no Android: um item excluído vai para dentro do próprio workspace, onde o Folio o conhece, lista, restaura e, passados 30 dias, apaga de vez. É a única parte do Folio que apaga arquivos permanentemente (spec 01, garantia 4).

## Onde fica

`<workspace>/.folio/trash/<uuid>/<nome original>`. Cada item excluído (documento, pasta ou projeto) ganha uma pasta própria, com um uuid novo, e o item entra nela com o nome que tinha. O uuid isola itens de mesmo nome e dá ao item um identificador estável para o banco, a interface e a restauração.

- **Mover, não copiar:** o item vai por `rename` sem sobrescrita, atômico e sem copiar. Se o `rename` falhar porque o destino está noutro filesystem (um ponto de montagem dentro da pasta), um arquivo cai na cópia segura da garantia 3 (copiar, conferir o hash, só então remover a origem). Uma pasta nesse caso não é excluída: a exclusão falha com o erro de disco e nada muda.
- **Dentro do workspace:** `.folio/` é oculta e nunca aparece na árvore, no índice nem no escaneamento. A lixeira não tem limite de tamanho: o espaço dela é o do workspace.
- **Um link simbólico** vai como o link, nunca o alvo (spec 04).

## Registro

A tabela `trash` do banco do workspace guarda um item por linha:

| Coluna | Tipo | Significado |
|---|---|---|
| `id` | texto (uuid) | O nome da pasta em `.folio/trash/` |
| `original_path` | bytes, opcional | O caminho relativo de onde o item saiu; vazio para um arquivo da Entrada |
| `kind` | texto | `document` ou `dir` |
| `origin` | texto | `workspace` ou `inbox` |
| `name` | bytes | O nome do item na pasta do uuid, exatamente como estava no disco |
| `deleted_at` | inteiro (ms UTC) | Quando foi excluído, pelo `Clock` |

A ordem é a da garantia 5: o disco antes do banco. Se o banco falhar depois do `rename`, o item fica em `.folio/trash/<uuid>/` sem linha, e o reconhecimento de órfãos (abaixo) o encontra.

## Excluir

- **Documento:** vai para a lixeira e fica ausente no índice (`missing_since`, spec 05), como antes. Sai da interface na hora.
- **Projeto ou pasta:** vai inteiro, com tudo dentro. Para o índice, é o mesmo que o diretório sumir do disco (spec 05).
- **Arquivo da Entrada:** também vai para a Lixeira do Folio, com `origin = inbox` e sem `original_path` (spec 09). Exige workspace aberto: sem workspace, a ação não existe.
- **Falha:** se o `rename` ou a cópia falhar, nada é excluído e o erro de disco chega à interface (spec 01). Não há fallback para apagar de vez.
- **Fora do workspace:** uma pasta ou um documento alcançado por um atalho que leva para fora do workspace não é excluído (`OutsideWorkspace`, spec 01, garantia 8).
- **`.folio/trash` como link simbólico:** abrir o workspace recusa com `UnsafeStateDir` (spec 03), porque a abertura apaga os itens com mais de 30 dias e apagaria o que estiver no destino do link; excluir também recusa, antes de criar ou mover qualquer coisa, para o link plantado com o workspace já aberto: o item iria parar onde o link aponta, fora do workspace. Vale nas duas plataformas; no Android com `Documents/Folio` público, qualquer app com acesso a todos os arquivos poderia plantar o link.
- Excluir um documento não pede confirmação; excluir uma pasta ou um projeto pede (`Design/specs/`).

## Restaurar, apagar e esvaziar

- **Restaurar** devolve o item ao `original_path`. Se o nome estiver ocupado, o item volta com o sufixo ` (n)` (garantia 1). Se a pasta de origem não existir mais, volta para a raiz do workspace. Um arquivo da Entrada volta para a pasta da Entrada. O item restaurado é reindexado (numa pasta, como no escaneamento: o que não pode ser lido é pulado, com aviso no log, e outro workspace ali dentro não é percorrido; o que já tinha saído da pasta antes da exclusão fica ausente); voltando ao mesmo caminho em até 30 dias, mantém o id, o favorito e as relações (spec 05). Uma pasta recupera também o ícone e o favorito dela e das de dentro, onde quer que volte (spec 03, "Ícones"). Se sobrar outro arquivo na pasta do item em `.folio/trash/`, a restauração vale assim mesmo: a sobra fica no disco e vira um aviso no log.
- **Apagar de vez depois de 30 dias:** ao abrir o workspace, e uma vez por dia enquanto ele ficar aberto, o core apaga os itens com `deleted_at` acima de 30 dias. O `deleted_at` vem do `Clock`, nunca do relógio direto.
- **Esvaziar a lixeira** apaga todos os itens de uma vez, com confirmação na interface.
- Apagar de vez uma pasta, por qualquer um desses caminhos, remove o ícone e o favorito guardados para ela.
- **Reconhecimento de órfãos:** se o banco se perder (spec 01, garantia 6), as pastas `.folio/trash/<uuid>/` continuam no disco, e um escaneamento da lixeira as reconhece pelo uuid: cada uma volta a ser um item, com o `deleted_at` da data de modificação da pasta. O caminho original se perdeu, e Restaurar leva o item para a raiz.
- **Nome vindo do disco:** o nome que a restauração e o reconhecimento leem de dentro de `.folio/trash/<uuid>/` não é confiável. Um nome com `/` ou `..`, ou uma pasta `<uuid>` que seja link simbólico, é recusado (o item some do ponto de vista da restauração, com `TrashItemNotFound`), e nada é movido nem apagado por ele (garantia 8). Um documento que era um link simbólico, esse sim, é um item válido: vai e volta como o link.

## Erros

Os de disco (cheio, sem permissão) seguem a spec 01. `TrashItemNotFound` quando o item não está na lixeira (ou a pasta dele não é uma pasta comum). Um nome adulterado reaproveita `InvalidName`. `TrashUnavailable` deixa de existir: a Lixeira do Folio não depende de nenhum serviço do sistema.

## Critérios de aceite

- [x] Excluir um documento move o arquivo para `.folio/trash/<uuid>/<nome>` e o registra na tabela `trash`.
- [x] Excluir uma pasta ou projeto move a pasta inteira.
- [x] O documento excluído sai da interface e fica ausente no índice.
- [x] Um arquivo da Entrada excluído vai para a Lixeira do Folio.
- [x] Restaurar devolve o item com o mesmo id, trata nome ocupado e pasta de origem apagada.
- [x] Itens com mais de 30 dias são apagados de vez; os mais novos ficam.
- [x] Esvaziar a lixeira apaga tudo.
- [x] Os itens de `.folio/trash/` sobrevivem a um banco perdido e são reconhecidos.
- [x] Um nome adulterado em `.folio/trash/` nunca escapa da pasta do uuid.
- [x] Com `.folio/trash` trocado por um link simbólico, o workspace não abre e excluir é recusado; nada é movido nem apagado.
