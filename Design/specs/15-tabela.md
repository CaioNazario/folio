# 15 · Tabela

A exibição de tabelas no palco da view de documento (`05-document-view.md`): CSV e TSV, e as planilhas XLSX e ODS, com as abas. O comportamento está em `specs/12-tabelas.md`.

## Palco

- No lugar da página (5.5), a tabela ocupa o palco inteiro, sem papel, direto sobre `--bg`. No fullscreen (`14-fullscreen.md`), o mesmo.
- **Grade:** células com padding `4px 10px`, Cantarell com algarismos tabulares 12px `--tx-2`, uma linha só com ellipsis (o texto inteiro no `title`). Bordas de 1px `--line-3` entre células. Linhas com altura fixa de 28px (44px no layout de gaveta, `12-android.md`), para a rolagem virtual saber a posição de cada uma.
- **Cabeçalho:** fixo no topo ao rolar, fundo `--surf-2`, Cantarell 12px/700 `--tx-1`. Sem cabeçalho no arquivo, mostra A, B, C… em `--tx-8`.
- **Número da linha:** coluna fixa à esquerda, Cantarell com algarismos tabulares 11px `--tx-8`, alinhada à direita, fundo `--surf-2`, formatada pelo `Intl` (`1.234.567`). No CSV, a numeração das linhas de dado a partir de 1. Na planilha, o número da linha na planilha (`specs/12-tabelas.md`, "Leitura"): com cabeçalho, a primeira linha de dado é a 2. **Marca de cabeçalho de tabela do Excel:** o número de cada linha de dado que está em `sheetLook.headerRows` (as linhas da planilha que são cabeçalho de alguma tabela do Excel) ganha o número em `--tx-1` semibold e uma barra de 2px `--nav-accent` à esquerda, com o nome acessível `table.tableHeaderRow` ("Linha 4: cabeçalho de tabela"). A numeração é a original da planilha: uma tabela que começa na linha 4 fica marcada na 4, com o cabeçalho fixo ligado ou desligado (`hasHeader` vem do core). Só se marcam as linhas que aparecem no corpo: a linha 1, quando é o cabeçalho fixo, não ganha marca. Sem `sheetLook` (CSV, ODS), nenhuma linha é marcada.
- **Largura das colunas:** calculada pelas primeiras 200 linhas (o texto mais largo, medido na fonte da tabela, entre 64px e 320px); o usuário arrasta a borda do cabeçalho para mudar, sem salvar. Numa aba XLSX, a largura inicial de cada coluna vem do arquivo: a largura explícita da coluna, depois a largura padrão da aba e, por fim, essa estimativa pelo conteúdo (que continua valendo no CSV, no ODS e na coluna sem largura no arquivo). A largura do arquivo, em caracteres, vira, por caractere, a largura de um dígito a 12px medida na fonte da interface em uso, nunca menos que 7,6px (o respiro da célula não encolhe com a fonte, e um número que cabe não pode passar a ser cortado; é também o valor quando não há como medir), a 100%, entre 32px e 640px; valor ausente, não finito ou menor ou igual a zero cai no passo seguinte. O zoom multiplica depois, pela mesma geometria do cabeçalho e do corpo, e o arrasto substitui a largura inicial durante a sessão da grade. Rolagem horizontal quando passa da largura do palco.
- **Colunas virtuais:** uma aba pode ter até 16.384 colunas, então só as colunas sob o viewport horizontal, mais 3 de cada lado (overscan), existem no DOM, no cabeçalho e em cada linha. A faixa sai de somas de prefixo das larguras e busca binária (`visibleColumns.ts`), e muda só quando a rolagem horizontal troca a faixa. As colunas fora dela viram espaçadores de largura fixa à esquerda e à direita, sem `transform`, para a seleção de texto de uma linha continuar natural; o cabeçalho usa a mesma faixa e os mesmos espaçadores, então fica alinhado com as linhas. A coluna de numeração fica fixa (`sticky`) enquanto as colunas rolam. Redimensionar uma coluna desloca os offsets das seguintes. As larguras vêm das primeiras 200 linhas, mas lendo no máximo 100 mil células (uma aba larga amostra menos linhas) e são recalculadas só quando mudam as larguras, o número de colunas ou o zoom, não a cada render. A rolagem vertical (virtual e proporcional) não muda.
- **Campo cortado** (mais de 32 KiB): termina com `…` e o `title` avisa "Campo cortado: mostrando os primeiros 32 KB".
- **Rolagem virtual:** só as linhas perto da tela existem no DOM; os trechos são pedidos ao core conforme a rolagem, com uma margem de uma tela antes e depois. Linha ainda não carregada aparece com as células vazias em `--surf-2`, sem spinner.
- **Rolagem proporcional:** o WebKitGTK não desenha elemento com mais de uns 33 milhões de px, o que corta em torno de 1,2 milhão de linhas de 28px. Acima de 15 milhões de px (`MAX_SPACER_HEIGHT`, em `scrollMapping.ts`) o espaçador para de crescer e a barra passa a ser proporcional: a linha do topo vem da fração da rolagem (`scrollTop / (altura do espaçador - altura do palco)`) aplicada às linhas (`total - linhas visíveis`), e as linhas ficam posicionadas a partir do topo da tela. A última linha é alcançável em qualquer tamanho. Abaixo do limite, a rolagem é em pixels reais, como antes. A linha do topo se mantém quando o total cresce durante a contagem, quando o zoom muda e ao retomar a linha salva. Na rolagem proporcional, uma volta de roda ou uma tecla de página move proporcionalmente mais linhas (a rolagem em pixels vezes linhas por pixel).
- **Seleção:** o texto das células é selecionável e copiável; não há seleção de células como numa planilha.

### Valores das células da planilha

O core entrega o valor com o tipo; a célula o formata no idioma ativo:

| Tipo | Como aparece |
|---|---|
| Texto | Como no CSV, alinhado à esquerda |
| Número | Pelo `Intl.NumberFormat` do idioma, até 10 casas decimais, sem separador de milhar (`1234,5` em pt-BR, `1234.5` em en), alinhado à direita. Sem o formato de exibição do arquivo (moeda, porcentagem) |
| Data e hora | Pelo `Intl.DateTimeFormat`, sem conversão de fuso: só a data quando a hora é 00:00:00, data e hora senão (`18/03/2026`, `18/03/2026 21:30`); só a hora quando a data é o dia zero da planilha (`21:30`). Alinhada à direita |
| Booleano | "VERDADEIRO" e "FALSO" (`table.true`, `table.false`), centralizado |
| Erro | O código (`#DIV/0!`) em `--tx-8`, centralizado |

### Aparência das células (XLSX)

Numa planilha com estilo (`sheetLook` não nulo), cada célula aponta por `style` para um item de `sheetLook.styles`; a resolução, a formatação por tipo e a caixa de seleção ficam num módulo compartilhado com o cabeçalho fixo (`cellLook.ts`, `CellContent.tsx`).

- **Estilo por índice:** o índice 0 é válido. Sem `style`, com paleta ausente ou com índice fora da paleta, a célula tem o visual padrão do corpo, igual ao de uma planilha sem estilo.
- **Negrito e itálico:** `font-bold` e `italic`. A cor do tipo (o erro em `--tx-8`) não muda.
- **Alinhamento:** o explícito (`Left`, `Center`, `Right`) substitui o do tipo da tabela acima; sem ele vale o do tipo.
- **Tamanho:** `size` é relativo à fonte padrão do arquivo (ausente = igual). A fonte é `min(12px × zoom × (size ?? 1), floor(altura da linha × 0,75))`, para o texto nunca passar da linha.
- **Caixa de seleção:** um booleano com `checkbox` mostra um indicador somente leitura no lugar de VERDADEIRO/FALSO: ícone Lucide `square-check` (marcado) ou `square` (desmarcado), `role="img"` com `aria-label` `table.checked` ou `table.unchecked`, e o mesmo texto no `title` da célula. Não é um `input` nem recebe foco. `checkbox` num valor que não é booleano é ignorado: vale a formatação do tipo.
- **Cabeçalho fixo:** com o cabeçalho ligado, a linha 1 vem em `columns` e, se alguma célula dela tem estilo, `headerCellMetadata` traz uma entrada por coluna (`kind`, `truncated`, `style`; `null` na célula sem estilo). A célula do cabeçalho com metadado de estilo válido segue o mesmo caminho do corpo (resolução do estilo, formatação por tipo e idioma, caixa de seleção) e a mesma tipografia: Cantarell com algarismos tabulares, cor, negrito, itálico, alinhamento e tamanho do corpo, sobre o fundo `--surf-2` do cabeçalho; o `title` é o do corpo. Sem metadado, com entrada `null` ou com estilo inválido, a célula tem o visual padrão do cabeçalho (Cantarell semibold `--tx-1`). Continua `columnheader`, com a alça de redimensionamento. Ao desligar o cabeçalho, a linha volta ao corpo com o seu estilo (a grade recarrega, sem `headerCellMetadata`); ao religar, volta ao cabeçalho.

## Abas

Só nas planilhas, e só com mais de uma aba visível: com uma aba só, a barra não aparece e a planilha fica igual a um CSV.

- **Barra de abas:** embaixo da grade, como no Excel e no LibreOffice, altura 30px (44px no layout de gaveta), fundo `--surf-2`, `border-top: 1px solid --line-3`. Rolagem horizontal quando as abas não cabem, sem barra visível (roda do mouse e arrasto), com um degradê de 16px nas pontas que têm mais abas escondidas.
- **Aba:** Cantarell 12px `--tx-5`, `padding: 0 12px`, uma linha com ellipsis até 200px (o nome inteiro no `title`), separadas por 1px `--line-3`. Hover `--hover-3`. A aba aberta: `--tx-1`, fundo `--bg` (o da grade, para parecer ligada a ela) e uma linha de 2px `--accent` em cima.
- **Trocar de aba:** clicar, ou `Ctrl` `Page Down` / `Ctrl` `Page Up` (próxima / anterior, como nas planilhas). A grade troca de conteúdo e volta para a linha do topo em que aquela aba estava nesta sessão (a primeira, se ainda não foi aberta); a largura das colunas é calculada de novo. A aba aberta rola para ficar visível.
- **Acessibilidade:** `role="tablist"` com `aria-label` "Abas da planilha", cada aba `role="tab"` com `aria-selected`, setas ← → movem o foco entre as abas, `Enter` e espaço abrem.
- **Fullscreen:** a barra de abas continua, embaixo do documento.
- **Android:** as abas têm 44px de altura e rolam com o dedo.
## Controles

No cabeçalho (05, 5.1), no lugar do campo de página:

- **Linhas:** Cantarell com algarismos tabulares 11px `--tx-5`, "{N} linhas" quando a contagem terminou; "{N} linhas até agora" enquanto conta. N pelo `Intl`. Na planilha, as linhas da aba aberta, sempre exatas. Numa barra estreita a contagem some, ficando só para o leitor de tela.
- **Primeira linha é cabeçalho:** botão de ícone de alternância, ícone Lucide `heading`, `aria-pressed`, title "Primeira linha é cabeçalho". Mudar recarrega a grade mantendo a linha do topo. Na planilha, vale para a aba aberta.
- **Zoom:** os botões flutuantes (05, 5.4), acima da barra de abas; o zoom escala o tamanho da fonte e a altura das linhas (50% a 300%).
- Fullscreen, como nos outros formatos.

## Estados

- **Carregando:** o estado de carregamento do palco (`specs/07-reader.md`, "Estados do palco") até chegarem as primeiras linhas.
- **Falha no meio:** se a leitura falha depois de uma linha, as anteriores continuam e uma faixa no rodapé da grade, Cantarell 12px `--tx-8`, diz "Não foi possível ler o arquivo depois da linha {N}".
- **Vazio:** um CSV sem nenhuma linha mostra "Este arquivo não tem linhas" no centro do palco, `--tx-8`. Uma aba de planilha vazia mostra "Esta aba não tem células", e a barra de abas continua.
- **Aba grande demais** (`SheetTooLarge`): "Esta aba é grande demais para o Folio abrir (máximo de 5 milhões de células)" no centro do palco, `--tx-8`, com "Mostrar na pasta"; a barra de abas continua (no ODS, que não abre inteiro, o palco mostra a mensagem sem a barra).
- **Senha (XLSX):** o estado Senha do palco (`specs/07-reader.md`, "Estados do palco"), como no DOCX.
- **Proteção não suportada (ODS):** o estado do palco de `specs/07-reader.md`.
- **Pré-visualização da Entrada:** "O Folio ainda não exibe este formato", como hoje para o CSV.

## Textos (i18n)

`table.label` (nome acessível da grade), `table.rowNumber` (nome acessível da coluna de números), `table.tableHeaderRow` (nome acessível do número de uma linha que é cabeçalho de tabela do Excel, com `{{row}}`), `table.rows`, `table.rowsSoFar`, `table.headerToggle`, `table.fieldCut`, `table.readFailedAfter`, `table.empty`, e os valores de Informações `table.yes`, `table.no`, `table.separators.*`, `table.encodings.*`. Das planilhas: `table.sheets` (nome acessível da barra de abas), `table.sheetEmpty`, `table.sheetTooLarge`, `table.true`, `table.false`, `table.checked`, `table.unchecked` (rótulos da caixa de seleção), e em Informações o rótulo de `extra.sheets` ("Abas"). Tudo em pt-BR e en (`11-i18n.md`).

## Critérios de aceite

- [ ] Um CSV de 10 GB rola de ponta a ponta sem travar, com o cabeçalho e a numeração fixos, nos temas escuro e claro.
- [ ] Uma tabela com milhões de linhas (acima de ~1,2 milhão) chega à última linha arrastando a barra até o fim, e retoma na linha salva.
- [x] O total de linhas cresce enquanto a contagem roda e fica fixo quando termina.
- [x] O botão de cabeçalho alterna entre os nomes do arquivo e A, B, C…, e a linha do topo não muda.
- [ ] No Android, as linhas têm 44px, a rolagem é por toque e a pinça ajusta o zoom.
- [x] Uma planilha com várias abas mostra a barra de abas embaixo da grade; clicar e `Ctrl` `Page Down`/`Page Up` trocam de aba, e cada aba volta para a linha em que estava; com uma aba só, a barra não aparece.
- [ ] Número, data, booleano e erro aparecem formatados pelo idioma ativo, nos temas escuro e claro.
- [x] A barra de abas tem os papéis de `tablist` e `tab` e é navegável pelo teclado.
- [x] Aba vazia, aba grande demais, XLSX com senha e ODS protegido mostram o estado certo.
