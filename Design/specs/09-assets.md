# 09 · Ícones e assets

## Ícones
Todos são **Lucide** (lucide.dev): stroke 2 (exceto o plus), `stroke-linecap/linejoin: round`, `fill: none`, `currentColor`.

| Ícone | Tamanho | Onde |
|---|---|---|
| plus | 15 (stroke 3) | Importar documento |
| search | 13 | Busca |
| pin | 12 | Botão de pin |
| chevron-right | 12 | Expandir pasta |
| folder | 13 / 14 / 16 | Favoritos, árvore, cards de projeto |
| folder-open | 14 | Pasta aberta |
| file | 13 | Arquivo nos favoritos |
| sun / moon / monitor | 13 | Seletor de tema |
| upload | 15 | Card "Importar arquivos" |
| file-plus | 15 | Card "Converter arquivo" |
| folder-plus | 15 | Card "Novo projeto" |
| chevron-down | 13 | Botão Converter |
| ellipsis-vertical | 15 | Botão Mais |
| maximize / minimize | 13 | Fullscreen |
| minus / plus | 13 | Zoom do palco |
| languages / check | 13 | Seletor de idioma |

## Logo (wordmark)
SVG inline, viewBox `0 0 164 58`, renderizado com height 22, `fill: currentColor`:
```svg
<svg viewBox="0 0 164 58" height="22" xmlns="http://www.w3.org/2000/svg">
  <path d="M3 4H22V52H3A3 3 0 0 1 0 49V7A3 3 0 0 1 3 4Z" fill="currentColor"/>
  <path d="M26 0H45A3 3 0 0 1 48 3V45A3 3 0 0 1 45 48H26Z" fill="currentColor"/>
  <text x="62" y="46" font-family="'Source Serif 4','Source Serif Pro',Georgia,serif"
        font-size="46" font-weight="600" letter-spacing="-0.9" fill="currentColor"
        textLength="96" lengthAdjust="spacingAndGlyphs">Folio</text>
</svg>
```
O símbolo são duas folhas deslocadas (a esquerda 4px mais baixa). Converter o texto em path para não depender da fonte.

## Ícone do app
O símbolo do logo, sem o texto, em `--tx-1` do tema escuro (`#ffffff`) sobre um quadrado arredondado `--surf-1` (`#0a0a0a`) com borda de 4px `#262626`, para não sumir em fundo escuro. A fonte é `src-tauri/icons/icon.svg` (viewBox `0 0 1024 1024`, quadrado de 896 com raio 200, símbolo com 448 de altura no centro); os PNG, o `.ico` e o `.icns` saem dele com `npx tauri icon src-tauri/icons/icon.svg -o src-tauri/icons`, sem as pastas `android/` e `ios/`. Os do Android saem do mesmo comando com `-o` numa pasta temporária, e a pasta `android/` dela vai para `src-tauri/gen/android/app/src/main/res` (os `mipmap-*` e o `mipmap-anydpi-v26`). O fundo do ícone adaptativo é `#0A0A0A` (`--surf-1`), não o branco que o comando gera: o lançador recorta o ícone no formato dele, e o branco apareceria em volta do quadrado. O iOS fica de fora enquanto a plataforma não entra. O ícone é o mesmo nos dois temas, como o de qualquer app no lançador.

## Fontes
Fontes empacotadas pelo Fontsource (nada vem da rede): `Cantarell` (400, 700), `Literata` variável (normal e itálica) e `IBM Plex Mono` (400, 500, só para código). As duas primeiras são o padrão e podem ser trocadas pelo usuário (`01-tokens.md`). Source Serif 4 só se o logo continuar como texto.

## Imagens
Nenhuma.
