# 15 · Tabela

A exibição de tabelas no palco da view de documento (`05-document-view.md`): CSV e TSV agora; XLSX e ODS, com as abas, na etapa B. O comportamento está em `specs/12-tabelas.md`.

## Palco

- No lugar da página (5.5), a tabela ocupa o palco inteiro, sem papel: fundo `--surf-1`, sem a sombra nem a borda da página. No fullscreen (`14-fullscreen.md`), o mesmo.
- **Grade:** células com padding `4px 10px`, Plex Mono 12px `--tx-2`, uma linha só com ellipsis (o texto inteiro no `title`). Bordas de 1px `--line-3` entre células. Linhas com altura fixa de 28px (44px no layout de gaveta, `12-android.md`), para a rolagem virtual saber a posição de cada uma.
- **Cabeçalho:** fixo no topo ao rolar, fundo `--surf-2`, Plex Sans 12px/600 `--tx-1`. Sem cabeçalho no arquivo, mostra A, B, C… em `--tx-8`.
- **Número da linha:** coluna fixa à esquerda, Plex Mono 11px `--tx-8`, alinhada à direita, fundo `--surf-2`, com a numeração das linhas de dado a partir de 1, formatada pelo `Intl` (`1.234.567`).
- **Largura das colunas:** calculada pelas primeiras 200 linhas (o texto mais longo, entre 64px e 320px); o usuário arrasta a borda do cabeçalho para mudar, sem salvar. Rolagem horizontal quando passa da largura do palco.
- **Campo cortado** (mais de 32 KiB): termina com `…` e o `title` avisa "Campo cortado: mostrando os primeiros 32 KB".
- **Rolagem virtual:** só as linhas perto da tela existem no DOM; os trechos são pedidos ao core conforme a rolagem, com uma margem de uma tela antes e depois. Linha ainda não carregada aparece com as células vazias em `--surf-2`, sem spinner.
- **Seleção:** o texto das células é selecionável e copiável; não há seleção de células como numa planilha.

## Toolbar

A toolbar do palco (5.4) troca página e navegação por:

- **Linhas:** Plex Mono 11px `--tx-5`, "{N} linhas" quando a contagem terminou; "{N} linhas até agora" enquanto conta. N pelo `Intl`.
- **Primeira linha é cabeçalho:** botão de alternância no estilo "Ícone pequeno", ícone Lucide `heading`, `aria-pressed`, title "Primeira linha é cabeçalho". Mudar recarrega a grade mantendo a linha do topo.
- **Zoom:** os mesmos botões; o zoom escala o tamanho da fonte e a altura das linhas (50% a 300%).
- Fullscreen, como nos outros formatos.

## Ícone

Nos Favoritos, o ícone do documento CSV é Lucide `sheet` em vez de `file` (`03-sidebar.md`). Na árvore, nos Recentes e na busca nada muda: lá os documentos não têm ícone por formato.

## Estados

- **Carregando:** o estado de carregamento do palco (`specs/07-reader.md`, "Estados do palco") até chegarem as primeiras linhas.
- **Falha no meio:** se a leitura falha depois de uma linha, as anteriores continuam e uma faixa no rodapé da grade, Plex Sans 12px `--tx-8`, diz "Não foi possível ler o arquivo depois da linha {N}".
- **Vazio:** um CSV sem nenhuma linha mostra "Este arquivo não tem linhas" no centro do palco, `--tx-8`.

## Textos (i18n)

`table.rows`, `table.rowsSoFar`, `table.headerToggle`, `table.fieldCut`, `table.readFailedAfter`, `table.empty`, em pt-BR e en (`11-i18n.md`).

## Critérios de aceite

- [ ] Um CSV de 10 GB rola de ponta a ponta sem travar, com o cabeçalho e a numeração fixos, nos temas escuro e claro.
- [ ] O total de linhas cresce enquanto a contagem roda e fica fixo quando termina.
- [ ] O botão de cabeçalho alterna entre os nomes do arquivo e A, B, C…, e a linha do topo não muda.
- [ ] No Android, as linhas têm 44px, a rolagem é por toque e a pinça ajusta o zoom.
