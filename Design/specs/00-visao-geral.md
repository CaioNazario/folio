# 00 · Visão geral (frontend)

## O produto

O Folio é um leitor e gerenciador local de documentos (Tauri 2 + React). A interface tem duas colunas: a **sidebar** à esquerda, com navegação por favoritos, projetos e recentes, e a **área principal** à direita, que mostra uma view por vez: a **Home** ("Documentos") ou a **visualização de documento**, com o leitor. Não há edição: o usuário lê, organiza e converte. O tema é escuro por padrão, com claro e "seguir o sistema".

Estas specs nasceram do protótipo `Design/Folio v5.dc.html` e hoje descrevem o **design v9**: biblioteca com capas, leitor de livros, anotações e fontes à escolha. A referência visual é `Design/v9/folio-v9.html` (`19-referencia-v9.md`); o protótipo v5 fica como histórico. São a fonte da verdade da **aparência**. A branch `experimental` tem um protótipo funcional do v9, só como referência: o código dela não passou por TDD e não é mergeado. O **escopo** da 0.1.0 e o comportamento do backend estão em `specs/` (comece por `specs/00-visao-geral.md`).

## Regras

Toda tela, componente e estilo do Folio segue o que está em `Design/`.

1. **Fidelidade à risca.** A aparência é a da referência `Design/v9/folio-v9.html`, com o design extraído em `Design/v9/specs/` e o processo de conferência de `19-referencia-v9.md`. Cores, tipografia, espaçamentos, raios, estados e ordem dos elementos são finais: recriar pixel a pixel, sem reinterpretar. Diferença que não esteja na tabela "Diferenças permitidas" é defeito.
2. **Tudo via tokens.** Cores e superfícies vêm das CSS custom properties de `01-tokens.md`, nunca de hex fixo no componente. O tema é o atributo `data-theme` no elemento raiz; dark é o padrão.
3. **O que estas specs não cobrem segue a mesma aparência.** Telas, estados e componentes novos (erro de conversão, loading, estados vazios, diálogos, Entrada, Lixeira, tabelas) reutilizam os tokens, os componentes de `06-components.md`, os ícones Lucide, as fontes de `01-tokens.md` e os mesmos raios e espaçamentos. Nenhuma linguagem visual nova.
4. **A referência define a aparência, não o escopo nem o código.** O HTML e o JavaScript dela não são portados.
5. **Pendências conhecidas** estão em `10-known-issues.md` e são resolvidas na implementação, seguindo as sugestões de lá.
6. **Android:** a mesma UI, com a sidebar numa gaveta, menus em folha inferior e margens para as barras do sistema (`12-android.md`). A plataforma é detectada via `@tauri-apps/plugin-os`.

## Glossário

| Termo | Significado |
|---|---|
| **Sidebar** | Coluna esquerda: logo, Importar, busca, navegação, Favoritos, Projetos, Recentes e rodapé (spec 03) |
| **Área principal** | Coluna direita; renderiza uma view por vez e ancora o toast (spec 02) |
| **View** | O que a área principal mostra: `home` ou `doc` (spec 07) |
| **Home** | Tela "Documentos", a biblioteca: pesquisa, filtros, "Continuar lendo" e todos os documentos com capa (spec 04) |
| **Visualização de documento** | View `doc`: cabeçalho com voltar, título, página, Converter e Mais, e o palco (spec 05) |
| **Palco** | Área do leitor, com a página renderizada e os botões flutuantes de zoom e fullscreen (spec 05) |
| **Página** | O documento renderizado dentro do palco, com fundo `--paper` (spec 05) |
| **Fullscreen** | O documento na tela inteira, sem sidebar, cabeçalho nem botões (spec 14) |
| **Árvore** | Lista de projetos da sidebar, que expandem e mostram seus arquivos (spec 03) |
| **Botão de pin** | Liga e desliga favorito em qualquer linha da sidebar (spec 06) |
| **Dropdown Converter** | Menu de formatos de destino da conversão (specs 05 e 07) |
| **Menu Mais** | Renomear, Mostrar na pasta, Copiar arquivo, Informações, Mover para lixeira (spec 05) |
| **Toast** | Aviso flutuante no centro inferior, que some após 2600ms (spec 06) |
| **Token** | CSS custom property de cor, sombra ou raio, com valores dark e light (spec 01) |
| **Marca do formato** | O nome do formato (PDF, MD...) em texto, na cor dele (spec 06) |

## Mapa de specs

| # | Spec | Cobre |
|---|---|---|
| 01 | [tokens](01-tokens.md) | Cores dark e light, tipografia, raios, sombras, motion, scrollbar |
| 02 | [layout](02-layout.md) | Shell da janela: sidebar, recolher, área principal, tema na raiz |
| 03 | [sidebar](03-sidebar.md) | Logo, Importar, busca, Entrada, Lixeira, Favoritos, Projetos, Recentes, rodapé, fontes, idioma e tema |
| 04 | [home](04-home.md) | A biblioteca: pesquisa, filtros, "Continuar lendo", grade, lista e capas |
| 05 | [document-view](05-document-view.md) | Cabeçalho, Converter, Mais, botões flutuantes, página e janela Informações |
| 06 | [components](06-components.md) | Botões, linha de navegação, pin, card, rótulo, dropdown, popover, diálogo, aviso, marca do formato |
| 07 | [state-interactions](07-state-interactions.md) | Estado da UI, navegação, menus, conversão, favoritos, tema |
| 08 | [data](08-data.md) | Tipos e dados mock do protótipo |
| 09 | [assets](09-assets.md) | Ícones Lucide, logo (SVG) e fontes |
| 10 | [known-issues](10-known-issues.md) | Bugs, lacunas e decisões pendentes do protótipo |
| 11 | [i18n](11-i18n.md) | Português e inglês pelo idioma do sistema, dicionários tipados, formatação, erros do backend |
| 12 | [android](12-android.md) | Layout de gaveta no celular, margens seguras, toque, folhas inferiores, voltar do sistema |
| 13 | [lixeira](13-lixeira.md) | Linha da Lixeira na sidebar, a view com Restaurar e Esvaziar, o Dialog de esvaziar |
| 14 | [fullscreen](14-fullscreen.md) | Fullscreen da view de documento: janela e modo imersivo, barras por cima, gaveta, página inteira |
| 15 | [tabela](15-tabela.md) | Tabela virtual do CSV (e das planilhas): grade, cabeçalho fixo, contagem de linhas, botão de cabeçalho |
| 16 | [imagem](16-imagem.md) | Visualizador de JPG e PNG: encaixe, zoom, arrastar, dimensões no cabeçalho |
| 17 | [epub](17-epub.md) | Leitor de EPUB: reflowable (paginação ou rolagem, cor da página, opções de leitura) e fixed-layout, sidebar do livro, sumário, links, atalhos |
| 18 | [anotacoes](18-anotacoes.md) | Balão, marcas no texto e aba de anotações do leitor de EPUB |
| 19 | [referencia-v9](19-referencia-v9.md) | **Leia primeiro em qualquer trabalho de interface.** A referência visual, onde está cada parte do design extraído e como conferir |

## Ordem de implementação

Ordem planejada. Cada etapa só consome dados reais quando o command do backend correspondente existir (`specs/`); até lá, usa `mockIPC` nos testes.

1. Base: tokens no `src/app/styles.css` (01), shell da janela (02), fontes e logo (09), dicionários e formatadores de idioma (11)
2. Componentes compartilhados (06): botões, linha de navegação, card, dropdown, toast, botão de pin
3. Sidebar (03): árvore de projetos, Favoritos, Recentes, rodapé e seletor de tema
4. Visualização de documento (05): cabeçalho, palco, botões flutuantes e fullscreen, com o leitor de cada formato
5. Home (04)
6. Interações (07) ligadas ao backend: abrir documento, favoritos, recentes, conversão, tema persistido
7. Pendências de `10-known-issues.md`, resolvidas na spec da tela que cada uma afeta
8. Android (12), depois da 0.1.0, quando a plataforma entrar no roadmap
9. Etapa B (só leitura): abas das planilhas sobre a tabela (15), depois o EPUB (17), que espera o spike S11 (`specs/14-epub.md`). O RTF não tem spec própria aqui: usa a exibição do MD (05)
10. Design v9, uma etapa por vez, cada uma utilizável sozinha:
    1. Fontes, raios e tom da sidebar (01, 02, 06, 09)
    2. Seletor de fontes (03; `specs/02-persistencia.md`)
    3. Listagem da biblioteca, metadados em segundo plano e capas (`specs/17-biblioteca.md`)
    4. Home nova, com miniaturas na sidebar (04, 03)
    5. Pesquisa e filtros (04)
    6. Cabeçalho único e botões flutuantes (05, 14, 15, 16)
    7. Janela Informações (05)
    8. Sidebar do livro (17, 02)
    9. Anotações: dados (`specs/18-anotacoes.md`) e depois a interface (18)

O `08-data.md` não é implementado: os tipos reais vêm de `src/lib/bindings/` (ts-rs) e os dados, dos commands do Tauri.

## Divergências do protótipo v5 com a 0.1.0

O protótipo antigo mostra coisas que a 0.1.0 não entrega (ver "Fora do escopo da 0.1.0" em `specs/00-visao-geral.md`):

- **Versões e timeline:** o badge "v1/v2/v3", os tokens reservados de diff (`--add-*`, `--del-*`, `--mod-*`) e a nota "entra na timeline como derivado" do dropdown Converter dependem de versionamento, que está fora da 0.1.0. O badge só mostra "derivado".
- **Formatos de conversão:** o dropdown oferece PDF, MD, TXT, PNG e JPG. Na 0.1.0 os formatos são PDF, TXT, MD e DOCX, e o dropdown só lista as conversões disponíveis para o documento aberto. CSV, imagens, planilhas, EPUB e RTF são só leitura: o dropdown não aparece para eles.
- **Página do documento:** no protótipo é um layout fixo (kicker, título, autoria, blocos). No produto, o conteúdo vem da engine de cada formato; a página é a de `05-document-view.md`, 5.5.
- **Tags:** "Adicionar tag" do menu Mais fica fora da 0.1.0.
- **Dados mock:** nomes, contagens, tamanhos e o caminho "~/Documentos" do rodapé são ilustrativos.

## Fora de escopo

- Botão Editar e qualquer edição de documento
- Timeline de versões e diff
- Busca no conteúdo dos documentos (a busca da sidebar é só por nome)
- Layout de Android: especificado em `12-android.md`, implementado com a versão Android

## Critérios de aceite globais

- [ ] Cada tela bate com a referência v9 nos temas escuro e claro (`19-referencia-v9.md`, "Como conferir").
- [x] Nenhuma cor fora dos tokens: nada de hex em componente nem cor da paleta padrão do Tailwind.
- [x] Trocar o tema muda a interface inteira sem recarregar, e a escolha persiste entre aberturas.
- [x] Menus fecham com clique fora e com Esc (`10-known-issues.md` #12).
- [ ] Validado no app (`npm run tauri dev`, WebKitGTK), não só no navegador.
- [x] `just check` verde.
