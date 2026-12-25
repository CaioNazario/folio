# 09 · Ícones e assets

## Ícones
Todos são **Lucide** (lucide.dev). Traço, tamanhos e quem usa cada um estão em `Design/v9/specs/03-icones.md`. O traço e o tamanho padrão (18) são definidos num lugar só, a regra `.lucide` de `src/app/styles.css`; um ícone menor pede o tamanho no próprio uso.

O que a referência não tem:

| Ícone | Tamanho | Onde |
|---|---|---|
| pin | 12 | Botão de pin; no menu (18), favoritos |
| chevron-right | 12 | Trilha do seletor de arquivos |
| file | 13 | Arquivo nos favoritos e no item arrastado |
| sun-moon / languages | 18 | Botões de Tema e Idioma do rodapé |
| upload | 18 | Card "Importar arquivos" |
| file-plus | 18 | Card "Converter arquivo", "Converter para…" do menu Mais |
| minimize | 18 | Sair da tela cheia |

## Logo
O símbolo, um SVG inline de viewBox `0 0 48 52` renderizado com height 22, em `currentColor`, e ao lado, a 10px, o nome "Folio" em texto, na fonte de leitura padrão (Literata) 21/700. Os dois saem em `--tx-2`, a cor que o logo define para si, onde quer que apareça:
```svg
<svg viewBox="0 0 48 52" width="20.3" height="22" xmlns="http://www.w3.org/2000/svg">
  <path d="M3 4H22V52H3A3 3 0 0 1 0 49V7A3 3 0 0 1 3 4Z" fill="currentColor"/>
  <path d="M26 0H45A3 3 0 0 1 48 3V45A3 3 0 0 1 45 48H26Z" fill="currentColor"/>
</svg>
```
O símbolo são duas folhas deslocadas (a esquerda 4px mais baixa). O logo inteiro tem o nome acessível "Folio".

## Ícone do app
O símbolo do logo, sem o texto, em `--tx-1` do tema escuro (`#ffffff`) sobre um quadrado arredondado `--surf-1` (`#0a0a0a`) com borda de 4px `#262626`, para não sumir em fundo escuro. A fonte é `src-tauri/icons/icon.svg` (viewBox `0 0 1024 1024`, quadrado de 896 com raio 200, símbolo com 448 de altura no centro); os PNG, o `.ico` e o `.icns` saem dele com `npx tauri icon src-tauri/icons/icon.svg -o src-tauri/icons`, sem as pastas `android/` e `ios/`. Os do Android saem do mesmo comando com `-o` numa pasta temporária, e a pasta `android/` dela vai para `src-tauri/gen/android/app/src/main/res` (os `mipmap-*` e o `mipmap-anydpi-v26`). O fundo do ícone adaptativo é `#0A0A0A` (`--surf-1`), não o branco que o comando gera: o lançador recorta o ícone no formato dele, e o branco apareceria em volta do quadrado. O iOS fica de fora enquanto a plataforma não entra. O ícone é o mesmo nos dois temas, como o de qualquer app no lançador.

## Fontes
Fontes empacotadas pelo Fontsource (nada vem da rede): `Cantarell` (400, 700), `Literata` variável (normal e itálica) e `IBM Plex Mono` (400, 500, só para código). As duas primeiras são o padrão e podem ser trocadas pelo usuário (`01-tokens.md`).

## Imagens
Nenhuma.
