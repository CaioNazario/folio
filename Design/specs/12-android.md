# 12 · Android

A mesma UI das specs 01 a 11 num celular Android, com a sidebar numa **gaveta** (regra 6 de `00-visao-geral.md`). Esta spec só diz o que muda: o que ela não menciona segue igual ao desktop. O comportamento do backend no Android (pasta do workspace, compartilhar) fica em `specs/` (ver "Fora desta spec").

Referência: Redmi 12 (HyperOS 2, Android 15), 1080×2460 com densidade 2.75, ou seja, uns 393×895 px de CSS. Retrato é o caso principal; paisagem tem que funcionar, sem layout próprio.

## Quando vale

- **Layout de gaveta:** plataforma Android (`platform()` do `@tauri-apps/plugin-os` igual a `android`) **e** janela com menos de 840px de largura **ou** menos de 480px de altura. O celular deitado (~895×393) continua na gaveta: o layout do desktop, com sidebar fixa, controles de mouse e pin por hover, não serve ao toque com tão pouca altura. Tablet, com as duas medidas grandes, usa o layout do desktop (`02-layout.md`).
- No desktop, a janela estreita segue "Recolher a sidebar" (`02-layout.md`).
- O shell põe `data-layout="drawer"` no elemento raiz quando o layout de gaveta vale, e tira quando a janela deixa de ser estreita ou baixa. Os estilos usam uma variante do Tailwind ligada a esse atributo (`@custom-variant drawer`), do mesmo jeito que o tema usa o `data-theme`. Componente nenhum testa a plataforma por conta própria: quem decide é um hook do shell.
- **Plataforma, em qualquer largura:** o app põe também `data-platform="android"` no elemento raiz, com a variante `@custom-variant android`. As margens seguras e a ocultação das barras de rolagem seguem esse atributo, e não o layout de gaveta: um tablet passa de 840px, sai da gaveta e continua com as barras do sistema por cima. O que é do layout (gaveta, barra superior, folhas inferiores, página preenchendo o palco) segue `drawer`.

## Shell

```
┌──────────────────────────────┐
│ barra de status (margem)     │
├──────────────────────────────┤
│ ☰  Título da view         ⋮  │  barra superior, 56px
├──────────────────────────────┤
│                              │
│ Área principal               │
│ (largura inteira)            │
│                              │
│ Toast                        │
├──────────────────────────────┤
│ barra de navegação (margem)  │
└──────────────────────────────┘
```

- A área principal ocupa a largura inteira. A sidebar sai do fluxo e vai para a gaveta.
- **Barra superior:** 56px, `padding: 0 8px`, gap 4, fundo `--bg`, `border-bottom: 1px solid --line-3`.
  - À esquerda, o botão "Abrir menu": 44×44, sem borda nem fundo, ícone Lucide `menu` 20px `--tx-1`, hover e toque `--surf-3`, raio 9.
  - No meio, o título da view (15/700 `--tx-1`, uma linha com ellipsis): "Documentos" na Home, "Entrada" na Entrada, "Lixeira" na Lixeira, o nome do documento na view de documento.
  - À direita, as ações da view (ver "Telas").
- A barra superior substitui o cabeçalho da view de documento (5.1). Na Home e na Entrada ela vem por cima do conteúdo, e o título grande da página continua lá.

## Gaveta

- **Conteúdo:** a sidebar inteira de `03-sidebar.md`, na mesma ordem. Com um EPUB aberto, a sidebar do livro (`17-epub.md`). O botão "Recolher barra lateral" não aparece, porque a gaveta já faz esse papel.
- **Painel:** largura `min(320px, 85vw)`, altura inteira, fundo `--bg-rail`, `border-right: 1px solid --line-3`, sombra `--shadow-2` só aberta (fechada, ela vazaria na borda da tela), z-index 35: abaixo do dropdown (40), para o menu de toque longo de uma linha aparecer por cima dela, e do diálogo (50). As margens seguras de cima e de baixo ficam dentro dele.
- **Fundo escurecido:** `--bg` com 60% de opacidade, igual ao do diálogo. Tocar nele fecha a gaveta.
- **Abre** pelo botão "Abrir menu" ou arrastando um dedo para a direita a partir de perto da borda esquerda: o toque começa nos primeiros 48px da tela. A borda em si é o gesto de voltar do Android, e o sistema fica com o toque que começa nela; o Folio só recebe o que começa um pouco para dentro. **Limite conhecido:** com a navegação por gestos do Android, a área do voltar cobre os 48px, e o arraste para abrir não chega ao Folio; ele funciona com a navegação por botões (conferido no Redmi 12, 13/12/2026). Com gestos, a gaveta abre pelo botão "Abrir menu" e fecha arrastando, que não depende da borda. Aceito assim, sem alargar a faixa: mais para dentro, ela tomaria o deslizar do EPUB e a rolagem lateral das tabelas.
- **Arrastar com o dedo:** o painel acompanha o dedo, sem transição, e o fundo escurecido acompanha a posição. O arraste vira da gaveta quando anda 10px na direção dela (para a direita fechada, para a esquerda aberta) e mais na horizontal que na vertical; um arraste que começa vertical é rolagem e nunca vira gaveta. Ao soltar, um movimento rápido (mais de 0,5px/ms) segue para o lado dele; senão, a gaveta vai para o lado mais perto (abre se passou da metade). Aberta, ela fecha arrastando para a esquerda sobre o painel ou sobre o fundo escurecido.
- **O arraste da gaveta não chega à view:** reconhecido como da gaveta, ele não vira página no EPUB nem rola a tabela.
- **No fullscreen**, a gaveta também vale no desktop (`14-fullscreen.md`).
- **Fecha** com o fundo escurecido, com o voltar do sistema e com uma escolha que troca a view: abrir documento, Home pelo logo, Entrada, resultado de busca. Abrir ou fechar pasta na árvore, fixar ou buscar não fecham a gaveta.
- **Movimento** (botão, fundo, voltar e o fim do arraste): o painel desliza da esquerda (`translateX(-100%)` ↔ `0`) em 260ms `cubic-bezier(.32,.72,.34,1)`, a curva das pastas (`01-tokens.md`, "Motion"). O fundo faz fade em 200ms ease.
- **Estado:** a gaveta fechada continua montada e guarda pastas abertas, rolagem e busca, como a sidebar recolhida (`02-layout.md`).
- Abrir a gaveta fecha os menus abertos. Com a gaveta aberta, o foco fica dentro dela, e ao fechar volta para o botão "Abrir menu".

## Margens seguras

O Android 15 desenha o app atrás da barra de status e da barra de navegação (edge-to-edge). O conteúdo nunca fica embaixo delas:

- O `index.html` declara `viewport-fit=cover`. O shell aplica as margens como padding, no Android em qualquer largura (`android:`), também no layout do desktop: `env(safe-area-inset-top)` mais 8px em cima da barra superior (a barra respira abaixo da barra de status, e a faixa, com o fundo `--bg` da barra, parece uma peça só com ela; no fullscreen, que esconde a barra de status, os 8px saem com ela e a leitura fica com a tela toda), o mesmo dentro da gaveta, `env(safe-area-inset-bottom)` embaixo da área principal e dentro da gaveta, e os laterais em paisagem.
- As faixas atrás das barras do sistema têm fundo `--bg`, então trocam com o tema.
- Os ícones da barra de status seguem o tema: claros no escuro, escuros no claro.
- **Spike S-A1, resolvido (29/11/2026):** o WebView do Android 15 dentro do Tauri preenche o `env(safe-area-inset-*)` com `viewport-fit=cover`, e os ícones da barra de status ficaram legíveis nos dois temas (claros no escuro, escuros no claro). Conferido no Redmi 12. Se outro aparelho não preencher, a `MainActivity` lê os `WindowInsets` e os passa para o CSS como `--inset-top`, `--inset-bottom`, `--inset-left` e `--inset-right`.

## Toque

- **Alvos:** todo controle tocável tem pelo menos 44×44 px de área de toque. O desenho pode ser menor, com a área crescendo por padding.
- **Linhas da gaveta:** padding vertical de 10px em vez de 5 ou 6, e nome em 15px em vez de 13. A linha com capa (`03-sidebar.md`, "Miniaturas") usa 5px, porque a capa já dá os 44px de toque. Ícones, cores e recuos da árvore não mudam.
- **Sem barras de rolagem:** a rolagem por toque dispensa as barras, que ficam escondidas no Android em qualquer largura (`scrollbar-width: none` e, porque o WebView ignora essa propriedade e desenha o `::-webkit-scrollbar` de 11px da base, `::-webkit-scrollbar { display: none }`). Uma barra clássica ocupa largura e, em certos zooms, fazia a página do PDF ajustada à largura piscar: a barra aparecia, a página encolhia, a barra sumia.
- **Sem hover:** os estados de hover não valem no toque. O fundo de toque (`:active`) usa a mesma cor do hover de cada componente.
- **Botão de pin:** só aparece em quem é favorito (opacidade 1, `--nav-accent`), porque a revelação por hover (`06-components.md`) não existe no toque. Fixar e desafixar ficam no menu de toque longo.
- **Menu de contexto:** um toque longo numa linha (os 700 ms do menu de contexto do Radix, ou o `contextmenu` que o WebView dispara) abre o menu que o clique direito abre no desktop (`specs/10-compartilhamento.md`, "Onde as ações aparecem"), com o mesmo item de favorito no topo: "Adicionar aos favoritos" ou "Remover dos favoritos". Mover o dedo antes do tempo cancela, porque aí é rolagem.
- **Arrastar:** arrastar para mover e arrastar para fora não existem no layout de gaveta: o toque longo abre o menu, e mover um documento de pasta no Android fica para quando `specs/03-workspace.md` definir um "Mover para…".

## Menus em folha inferior

No layout de gaveta, todo menu (Mais, Converter, menu de contexto, idioma) abre como folha inferior em vez de dropdown ancorado. Os menus continuam os do Radix, com foco, `Esc` e clique fora; o `styles.css` cola o wrapper do popper no rodapé, e os menus ficam modais, para um toque fora não atravessar para a linha de trás:

- Painel com a aparência do dropdown (`06-components.md`): fundo `--surf-2`, borda 1px `--bar`, sombra `--shadow-2`, padding 9. Raio 14 só nos cantos de cima.
- Largura inteira, colado embaixo, acima de `env(safe-area-inset-bottom)`, altura máxima de 70% da tela com rolagem interna, z-index 40.
- Fundo escurecido igual ao da gaveta (`--bg` com 60%). Tocar nele fecha a folha.
- Itens com altura mínima de 48px, `padding: 12px 14px`, 15px. Cores como no desktop.
- No topo, o nome do documento, da pasta ou do arquivo da Entrada a que o menu se refere, em texto discreto. O Converter mantém o cabeçalho "Converter para".
- Desliza de baixo em 260ms `cubic-bezier(.32,.72,.34,1)`.
- Um submenu (Ícone, no menu de pasta) abre como outra folha por cima da primeira. O voltar do sistema fecha o menu inteiro. A grade de ícones fica 4×4 com células de 48×48.

## Telas

### Home (04)

- Barra superior: "Abrir menu" e o título "Documentos". Padding `16px 16px 32px` mais a área segura.
- Pesquisa e filtros continuam no topo; os filtros quebram em mais de uma linha e abrem como folha inferior.
- Limpar, tentar de novo a pesquisa ou abrir um menu de filtro não abre o teclado: o foco vai para a linha de filtros ou para o painel do menu.
- "Continuar lendo" em uma coluna. Na grade, capas de pelo menos 146px, com espaço de 16px entre as colunas.
- Botões, filtros e linhas têm altura de toque de pelo menos 44px. O toque longo abre o menu do documento.

### Entrada (`specs/09-entrada.md`)
- Barra superior: "Abrir menu" e o título "Entrada". O conteúdo tem o padding da Home, e o resto segue a tela do desktop, com as linhas em toque longo para o menu. Na largura do celular, cada linha usa duas ou mais (`specs/09-entrada.md`, "Interface").

### Lixeira (`13-lixeira.md`)
- Barra superior: "Abrir menu" e o título "Lixeira". O conteúdo tem o padding da Home, e o resto segue a tela do desktop. "Mover para lixeira" volta aos menus (folha inferior) de documento, de pasta e de arquivo da Entrada: a Lixeira do Folio vive dentro do workspace e não depende do sistema (`specs/11-lixeira.md`). "Restaurar" e "Esvaziar lixeira" têm altura mínima de 44px. Na largura do celular, a origem e o prazo vão para baixo do nome (`13-lixeira.md`, "Área principal").

### Visualização de documento (05)
- Barra superior: "Abrir menu", o nome do documento e o botão "Mais" (44×44, ícone `ellipsis-vertical` 20px `--tx-1`, sem borda nem fundo). O caminho fica em Informações.
- "Converter" vira o primeiro item do menu Mais, "Converter para…". Ele fecha o Mais e abre a folha do Converter (5.2), com o cabeçalho e a nota de rodapé. Sem formatos disponíveis, o item aparece desabilitado.
- O palco fica sempre sem padding, borda nem raio, como no fullscreen (5.4).
- **Fullscreen:** o botão é o flutuante de 05, 5.4, e o app entra no modo imersivo (`14-fullscreen.md`).
- **A página enche o palco:** em 100%, o documento tem a largura inteira do palco, sem margem, calha nem borda em volta, e o ajuste acompanha o tamanho da janela (rotação, tela dividida). PDF: o pdf.js sem bordas de página (`removePageBorders`), com 4px entre páginas, e um documento mais baixo que o palco fica centralizado na vertical, como no visualizador de arquivos do Android. DOCX: sem a calha de 12px. MD, TXT e RTF: a folha ocupa o palco inteiro, sem raio nem borda, com as margens internas da folha estreita (05, 5.5).
- O campo de página fica na barra superior, e o zoom, nos botões flutuantes de 44×44.
- **Pinça:** o gesto de pinça ajusta o zoom do leitor, dentro dos mesmos limites dos botões (50% a 300%). O zoom de página do WebView fica desligado, para a pinça não ampliar a interface inteira.

### Diálogos (06)
- A largura já é a da janela menos 32. Abaixo de 440px, a janela Informações (5.6) fica em uma coluna, com a capa em cima.
- Com o teclado virtual aberto, o diálogo sobe para o campo não ficar escondido, e a altura máxima passa a ser a da área visível (`visualViewport`).

### Toast (06)
- `bottom: calc(26px + env(safe-area-inset-bottom))`. Largura máxima da janela menos 32, com o texto quebrando em linhas.

## Voltar do sistema

O botão ou gesto de voltar do Android desfaz o passo mais recente, nesta ordem. Cada toque desfaz um só:

1. Fecha a folha inferior (ou volta do submenu para o menu).
2. Fecha o diálogo, como o `Esc`.
3. Fecha a gaveta.
4. Sai do fullscreen (`14-fullscreen.md`).
5. Limpa a busca, se a gaveta está fechada e há busca ativa.
6. Na view de documento ou na Entrada, volta para a Home.
7. Na Home, deixa o Android tratar: o app vai para segundo plano.

O app escuta o evento com o `onBackButtonPress` do `@tauri-apps/api/app`, no shell, e só deixa o Android fechar quando nada da lista se aplica.

## Acesso aos arquivos

No Android 11 ou mais novo, sem a permissão "Acesso a todos os arquivos", o app abre nesta tela antes de qualquer outra, a cada início enquanto a permissão faltar (`specs/03-workspace.md`, "Workspace no Android"). No Android 7 a 10 ela não existe.

- **Cartão:** o mesmo da escolha do workspace, centralizado, com as margens seguras: logo, título, três parágrafos e os botões à direita, todos com 44px de altura mínima.
- **Textos** (chaves em `workspace.access`, `11-i18n.md`):

| Chave | pt-BR | en |
|---|---|---|
| `title` | Permitir acesso aos arquivos | Allow file access |
| `why` | Com o acesso, o Folio guarda seus documentos em Documentos/Folio, onde o gerenciador de arquivos e o computador também os encontram, e eles continuam no celular se você desinstalar o app. | With access, Folio keeps your documents in Documents/Folio, where your file manager and computer can find them too, and they stay on your phone if you uninstall the app. |
| `permission` | O Android chama essa permissão de "Acesso a todos os arquivos". O Folio só lê e grava na pasta dele e nos arquivos que você importa. | Android calls this permission "All files access". Folio only reads and writes its own folder and the files you import. |
| `without` | Sem ela, os documentos ficam na pasta do app e são apagados se você desinstalar o Folio. | Without it, your documents stay in the app's folder and are deleted if you uninstall Folio. |
| `allow` | Permitir | Allow |
| `notNow` | Agora não | Not now |
| `notGranted` | O acesso não foi concedido. | Access was not granted. |
| `moving` | Movendo seus documentos para Documentos/Folio… | Moving your documents to Documents/Folio… |
| `moveFailed` | Não foi possível mover os documentos. Eles continuam na pasta do app. | Couldn't move your documents. They are still in the app's folder. |

- **"Permitir"** (o botão principal, como "Criar e abrir") abre a tela do sistema pelo `request_storage_access`. Ao voltar:
  - **Concedida:** o cartão troca os botões pelo texto `moving` (`role="status"`) enquanto o `migrate_to_public_workspace` roda, e depois segue para o workspace. Sem nada para mover, a troca é instantânea.
  - **Negada:** o cartão fica, com `notGranted` abaixo dos parágrafos.
  - **Falha na migração:** `moveFailed` em `--danger` (`role="alert"`), e "Permitir" vira "Tentar de novo" (`workspace.retry`), que chama a migração outra vez.
- **"Agora não"** segue com a pasta privada nesta execução. A tela volta no próximo início.
- O voltar do sistema nesta tela deixa o Android tratar (o app vai para segundo plano), como na Home.

## Escolha do workspace

- A tela "Onde guardar seus documentos?" (`specs/03-workspace.md`) funciona com o diretório padrão, que no Android depende da permissão (`specs/03-workspace.md`, "Workspace no Android"): `Documents/Folio` público com ela, a pasta privada do app (`Android/data/…`, apagada ao desinstalar) sem ela.
- O cartão não mostra o caminho da pasta: no Android ele é técnico (`/storage/emulated/0/…`, ou a pasta privada, que ninguém encontra no gerenciador de arquivos e que carrega o identificador do app). Onde os documentos ficam já foi dito na tela de "Acesso aos arquivos". A descrição também muda, porque não há pasta à vista: em vez de "organiza os documentos desta pasta e das subpastas", diz que o Folio organiza ali os documentos, em projetos e pastas. No lugar da caixa Mono vai um segundo texto, no estilo da descrição, que explica que os documentos importados são cópias e que os originais ficam onde estavam. "Criar e abrir" continua usando o diretório padrão do backend.
- O botão "Escolher outra pasta" some no Android: o workspace é sempre o diretório padrão (`specs/03-workspace.md`), e o seletor de pasta do plugin de diálogo não existe no mobile. Pelo mesmo motivo, "Trocar pasta" e "Escolher pasta" da Entrada somem.
- Um seletor do sistema que falha mostra o toast de erro "Não foi possível abrir o seletor do sistema", em qualquer plataforma; na tela de escolha do workspace, que vem antes do shell e do toast, a mensagem aparece no cartão, como os erros do core. Antes, o erro passava calado e o botão parecia não responder.

## Fora desta spec

O comportamento do backend no Android é especificado em `specs/`, cada um na sua spec:

| Assunto | Spec | Até lá, na UI |
|---|---|---|
| Seletor de pasta do workspace (outra pasta além de `Documents/Folio`) | `specs/03-workspace.md` | Só o diretório padrão |
| "Compartilhar via…" com o share sheet nativo, no lugar de "Copiar arquivo" e de arrastar para fora | `specs/10-compartilhamento.md` | "Copiar arquivo" some dos menus |
| "Mostrar na pasta" | `specs/10-compartilhamento.md` | Some dos menus |
| Importar: o seletor de arquivos do Android devolve URIs `content://`, não caminhos | `specs/09-entrada.md`, "Importação" | Já especificado: o `src-tauri` copia para um temporário e o core importa de lá |
| Leitores no WebView do Android (spikes S2 e S4) e Typst (S3) | `specs/07-reader.md`, `specs/08-conversao.md` | Sem mudança de UI |

## Critérios de aceite

- [x] No Android com menos de 840px de largura ou menos de 480px de altura, a sidebar fica na gaveta e a área principal ocupa a largura inteira; o celular deitado continua na gaveta; com 840px ou mais de largura e 480px ou mais de altura, o layout é o do desktop.
- [x] O desktop não muda em nenhuma largura.
- [x] Nada fica embaixo da barra de status nem da barra de navegação, nos dois temas, em retrato e em paisagem.
- [x] A gaveta abre pelo botão, fecha pelo fundo, pelo voltar e pela troca de view, e guarda pastas abertas e rolagem.
- [x] Toque longo abre o menu de contexto em folha inferior, com o item de favorito; rolar não abre.
- [x] Mais e Converter abrem em folha inferior na view de documento.
- [x] Pinça ajusta o zoom do leitor, e a interface não amplia.
- [x] O voltar do sistema segue a ordem de "Voltar do sistema".
- [x] Todo controle tocável tem pelo menos 44×44 px.
- [x] Os itens de "Fora desta spec" não aparecem nos menus no Android.
- [x] Validado no aparelho (`npm run tauri android build` instalado via `adb`), não só no navegador com a largura reduzida.
- [x] No Android 11+ sem a permissão, a tela "Acesso aos arquivos" aparece antes de tudo; "Agora não" abre a pasta privada, e "Permitir" abre a tela do sistema.
- [x] Ao voltar com a permissão, os documentos aparecem em `Documents/Folio` (gerenciador de arquivos e `adb`) e o Folio abre ali.
- [x] Ao voltar sem a permissão, o cartão continua, com o aviso.
- [x] Os textos da tela existem em pt-BR e en.
- [x] `just check` verde.
