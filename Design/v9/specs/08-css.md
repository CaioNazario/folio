<!-- Gerado por Design/v9/extrator/run.mjs. Não edite à mão: mude a referência ou o extrator e rode de novo. -->

# CSS da referência

As regras que valem para as telas extraídas. É para consulta: o app usa Tailwind e os tokens de `02-cores.md`.

```css
* { box-sizing: border-box; }
html, body { margin: 0px; background: var(--background,#1b1b1d); color: var(--foreground,#eee); }
#app[data-theme="dark"] { --bg: #000; --rail: #070707; --s1: #0d0d0e; --s2: #151517; --s3: #1f1f22; --s4: #2b2b2f; --ln: #212124; --ln2: #333338; --t1: #fff; --t2: #e6e8ea; --t3: #b9bfc6; --t4: #8f979f; --ac: #fff; --acT: #000; --paper: #efece5; --ptx: #22242a; --pmut: #6c6960; --prule: #d8d3c8; --pal: #e5e1d8; --shadow: 0 14px 40px rgba(0,0,0,.6); --sh1: 0 2px 10px rgba(0,0,0,.5); --addb: #2e4038; --addt: #bcd9cb; --delb: #432f2f; --delt: #e0c4c0; color-scheme: dark; }
#app[data-theme="light"] { --bg: #eff1f5; --rail: #e6e9ef; --s1: #f7f8fa; --s2: #fff; --s3: #dfe3ea; --s4: #ccd0da; --ln: #d9dde5; --ln2: #bcc0cc; --t1: #3c3f58; --t2: #4c4f69; --t3: #5c5f77; --t4: #666980; --ac: #3c3f58; --acT: #fff; --paper: #fff; --ptx: #22242a; --pmut: #6c6960; --prule: #d8d3c8; --pal: #f3f1ec; --shadow: 0 14px 34px rgba(76,79,105,.2); --sh1: 0 2px 10px rgba(76,79,105,.14); --addb: #dcefe3; --addt: #1d5a3c; --delb: #f7ded9; --delt: #7a2f28; color-scheme: light; }
#app { position: relative; display: flex; height: 840px; overflow: hidden; border-radius: 11px; border: 1px solid var(--ln2); background: var(--bg); color: var(--t2); font: 15px / 1.4 Cantarell, "Adwaita Sans", sans-serif; container: app / inline-size; }
#app.solo { height: calc(-78px + 100vh); min-height: 640px; }
:where(#app) :is(button, input, textarea) { font: inherit; color: inherit; }
:where(#app) button { background: none; border: 0px; cursor: pointer; padding: 0px; }
#app :focus-visible { outline: 2px solid var(--ac); outline-offset: 2px; }
#app svg.i { width: 18px; height: 18px; flex: 0 0 auto; fill: none; stroke: currentcolor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
.num { font-variant-numeric: tabular-nums; }
.clip { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.grow { flex: 1 1 0%; min-width: 0px; }
.ib { width: 38px; height: 38px; border-radius: 50%; display: inline-grid; place-items: center; flex: 0 0 auto; color: var(--t2); }
.ib:hover { background: var(--s3); }
.ib[aria-pressed="true"], .ib[aria-expanded="true"] { background: var(--s4); color: var(--t1); }
.ib:disabled { opacity: 0.35; cursor: default; }
.pill { display: inline-flex; align-items: center; justify-content: center; gap: 8px; height: 38px; border-radius: 12px; white-space: nowrap; padding: 0px 16px !important; background: var(--s3) !important; font-weight: 700 !important; }
.pill:hover { background: var(--s4) !important; }
.pill.pri { background: var(--ac) !important; color: var(--acT) !important; }
#side { width: 300px; flex: 0 0 auto; display: flex; flex-direction: column; background: var(--rail); border-right: 1px solid var(--ln); min-height: 0px; z-index: 20; }
#app.noside #side { display: none; }
.sh { display: flex; align-items: center; gap: 4px; height: 58px; padding: 0px 12px 0px 16px; flex: 0 0 auto; }
.sb { flex: 1 1 0%; overflow: auto; padding: 4px 10px 14px; min-height: 0px; scrollbar-width: thin; scrollbar-color: var(--ln2) transparent; }
.sb h3 { font-size: 13px; font-weight: 700; color: var(--t4); margin: 18px 10px 6px; display: flex; justify-content: space-between; }
.row { align-items: center; gap: 11px; width: 100%; min-height: 38px; border-radius: 8px; text-align: left; display: flex !important; padding: 5px 11px !important; }
.row:hover { background: var(--s2); }
.row[aria-current="true"] { background: var(--s3); color: var(--t1); }
.row small, .muted { color: var(--t4); font-size: 13px; }
.row .mini { width: 24px; height: 34px; border-radius: 4px; overflow: hidden; flex: 0 0 auto; display: flex; align-items: flex-end; }
.mini svg { width: 100%; display: block; border-radius: 3px; }
.sf { display: flex; align-items: center; gap: 10px; padding: 11px 14px; border-top: 1px solid var(--ln); font-size: 13px; }
.av { width: 32px; height: 32px; border-radius: 50%; background: var(--s3); display: grid; place-items: center; font-weight: 700; }
.bookid { display: flex; align-items: center; gap: 13px; padding: 6px 14px 14px; }
.bookid .cv { width: 54px; flex: 0 0 auto; border-radius: 5px; overflow: hidden; box-shadow: var(--sh1); }
.bookid svg:not(.i) { display: block; width: 100%; }
.tabs { display: flex; gap: 4px; padding: 8px; border-top: 1px solid var(--ln); }
.tabs button { flex: 1 1 0%; display: flex; flex-direction: column; align-items: center; gap: 3px; border-radius: 9px; color: var(--t3); padding: 8px 2px !important; font-size: 12px !important; font-weight: 700 !important; }
.tabs button:hover { background: var(--s2); }
.tabs button[aria-selected="true"] { background: var(--s3); color: var(--t1); }
.search { display: flex; align-items: center; gap: 9px; height: 42px; padding: 0px 6px 0px 15px; border-radius: 12px; background: var(--s2); border: 1px solid var(--ln); }
.search:focus-within { border-color: var(--t4); }
.search input { flex: 1 1 0%; min-width: 0px; background: none; border: 0px; outline: 0px !important; }
.search input::placeholder, textarea::placeholder { color: var(--t4); }
.ann { background: var(--s2); border-radius: 11px; padding: 13px 14px 7px; margin: 0px 2px 10px; border: 1px solid var(--ln); }
.ann .q { display: flex; gap: 10px; width: 100%; text-align: left; }
.ann .q span { font-family: Literata, serif; font-size: 14px; line-height: 1.5; display: -webkit-box; -webkit-line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; }
.ann .sw { width: 5px; border-radius: 9px; flex: 0 0 auto; }
.ann p { margin: 10px 0px 0px; padding-top: 10px; border-top: 1px solid var(--ln); font-size: 14px; }
.ann footer { display: flex; align-items: center; justify-content: space-between; color: var(--t4); font-size: 13px; margin-top: 3px; }
main { flex: 1 1 0%; min-width: 0px; display: flex; flex-direction: column; position: relative; container: main / inline-size; }
.scroll { flex: 1 1 0%; overflow: auto; min-height: 0px; scrollbar-width: thin; scrollbar-color: var(--ln2) transparent; }
.lib { max-width: 1180px; margin: 0px auto; padding: 26px 34px 50px; }
.lt { display: flex; align-items: center; gap: 10px; margin-bottom: 18px; }
.lt h1 { font-size: 28px; margin: 0px; flex: 1 1 0%; color: var(--t1); letter-spacing: -0.01em; }
.sline { display: flex; gap: 10px; align-items: center; }
.sline .search { flex: 1 1 0%; height: 48px; font-size: 16px; }
.filters { display: flex; flex-wrap: wrap; gap: 8px; margin: 12px 0px 6px; position: relative; }
.fbtn { align-items: center; gap: 7px; height: 36px; border-radius: 12px; display: inline-flex !important; padding: 0px 13px !important; border: 1px solid var(--ln2) !important; }
.fbtn:hover { background: var(--s2) !important; }
.fbtn.on { background: var(--ac) !important; color: var(--acT) !important; border-color: transparent !important; font-weight: 700 !important; }
.fbtn svg.i { width: 15px !important; height: 15px !important; }
.pop { position: absolute; z-index: 40; background: var(--s2); border: 1px solid var(--ln2); border-radius: 14px; box-shadow: var(--shadow); padding: 9px; }
.pop label.opt { display: flex; align-items: center; gap: 11px; min-height: 38px; padding: 4px 11px; border-radius: 8px; cursor: pointer; }
.pop label.opt:hover { background: var(--s3); }
.pop label.opt span { flex: 1 1 0%; }
.pop input[type="checkbox"], .pop input[type="radio"] { accent-color: var(--ac); width: 17px; height: 17px; margin: 0px; }
.pop h4 { margin: 10px 11px 5px; font-size: 13px; color: var(--t4); }
.years { display: flex; gap: 8px; padding: 2px 10px 8px; align-items: center; }
.years input { width: 92px; height: 36px; border-radius: 7px; border: 1px solid var(--ln2); background: var(--s1); padding: 0px 11px; }
.pop .mi { display: flex; align-items: center; gap: 11px; width: 100%; min-height: 38px; border-radius: 8px; text-align: left; padding: 4px 12px !important; }
.pop .mi:hover { background: var(--s3); }
.sec { display: flex; align-items: baseline; gap: 10px; margin: 28px 0px 13px; }
.sec h2 { font-size: 17px; margin: 0px; color: var(--t1); }
.cont { display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 14px; }
.cc { gap: 16px; align-items: center; text-align: left; border-radius: 14px; display: flex !important; padding: 14px !important; background: var(--s1) !important; border: 1px solid var(--ln) !important; }
.cc:hover { background: var(--s2) !important; }
.cc .cv { width: 66px; height: 99px; flex: 0 0 auto; display: flex; align-items: flex-end; }
.cc svg:not(.i) { width: 100%; display: block; border-radius: 5px; }
.cc b { display: block; color: var(--t1); font-size: 16px; }
.bar { height: 5px; border-radius: 9px; background: var(--s4); overflow: hidden; margin-top: 12px; }
.bar i { display: block; height: 100%; background: var(--ac); border-radius: 9px; }
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(146px, 1fr)); gap: 28px 22px; }
.card { position: relative; min-width: 0px; }
.card > .open { display: block; width: 100%; text-align: left; }
.card .cv { aspect-ratio: 2 / 3; display: flex; align-items: flex-end; margin-bottom: 10px; }
.card .cv svg { width: 100%; display: block; border-radius: 7px; box-shadow: var(--sh1); transition: transform 0.16s; }
.card > .open:hover .cv svg { transform: translateY(-4px); }
.card b { display: block; color: var(--t1); }
.card .meta { display: flex; align-items: center; gap: 4px; color: var(--t4); font-size: 13px; padding-right: 32px; }
.card .ib { position: absolute; right: -6px; bottom: -7px; width: 34px; height: 34px; }
.list .card { display: flex; align-items: center; border-top: 1px solid var(--ln); padding: 8px 4px; }
.list .card .open { display: grid; grid-template-columns: 42px 2fr 1.3fr 0.8fr; gap: 14px; align-items: center; }
.list .cv { width: 36px; height: 54px; margin: 0px; aspect-ratio: auto; }
.list .cv svg { border-radius: 5px; box-shadow: none; }
.list .card .ib { position: static; }
.fmt { color: var(--fc); font-size: 12px; font-weight: 700; }
[data-theme="light"] .fmt { color: color-mix(in srgb,var(--fc) 58%,#000); }
.card b.fmt { display: inline; color: var(--fc); }
[data-theme="light"] .card b.fmt { color: color-mix(in srgb,var(--fc) 58%,#000); }
.empty { padding: 70px 20px; text-align: center; color: var(--t3); }
.hb { height: 58px; flex: 0 0 auto; display: grid; grid-template-columns: 1fr minmax(0px, auto) 1fr; align-items: center; gap: 12px; padding: 0px 12px; border-bottom: 1px solid var(--ln); z-index: 10; }
.hb > div { display: flex; align-items: center; gap: 6px; min-width: 0px; }
.hb > div:last-child { justify-content: flex-end; }
.hb .ti { font-weight: 700; color: var(--t1); }
.pn { display: flex; align-items: center; gap: 8px; color: var(--t4); white-space: nowrap; }
.pn input { width: 50px; height: 36px; border: 0px; border-radius: 7px; background: var(--s3); text-align: center; color: var(--t1) !important; }
.seg { display: flex; gap: 2px; padding: 3px; border-radius: 12px; background: var(--s2); }
.seg button { display: flex; align-items: center; gap: 7px; height: 34px; border-radius: 12px; color: var(--t3); padding: 0px 13px !important; }
.seg button[aria-pressed="true"] { background: var(--s4); color: var(--t1); font-weight: 700 !important; }
.stage { flex: 1 1 0%; min-height: 0px; position: relative; display: flex; }
.book { position: relative; flex: 1 1 0%; min-width: 0px; margin: 14px; border-radius: 12px; background: var(--pg); color: var(--ptx2); overflow: hidden; }
.book.pp { --pg: var(--paper); --ptx2: #22242a; }
.book.pw { --pg: #fff; --ptx2: #1c1c1e; }
.book.pd { --pg: #1d1d1f; --ptx2: #e4e2dd; }
.flow { position: absolute; inset: 44px 60px 54px; overflow: hidden; column-gap: 76px; column-fill: auto; font-family: var(--rf,Literata),serif; font-size: var(--rs,18px); line-height: 1.62; hyphens: auto; text-align: justify; }
.flow p { margin: 0px; text-indent: 1.5em; orphans: 2; widows: 2; }
.flow h2 { break-before: column; text-align: center; font-size: 1.3em; margin: 1.8em 0px 0.1em; font-weight: 700; }
.flow h2:first-child { break-before: auto; }
.flow h2 + h3 { text-align: center; font-weight: 400; font-variant: small-caps; font-size: 1.25em; margin: 0px 0px 2.2em; }
.flow h3 + p { text-indent: 0px; }
.loc { position: absolute; bottom: 18px; font-size: 13px; opacity: 0.7; }
.turn { top: 0px; bottom: 0px; width: 48px; z-index: 4; display: grid; place-items: center; opacity: 0.35; position: absolute !important; }
.turn:hover { opacity: 1; }
mark { background: none; color: inherit; cursor: pointer; border-radius: 3px; -webkit-box-decoration-break: clone; box-decoration-break: clone; }
mark.hl { background: color-mix(in srgb,var(--c) 42%,transparent); }
mark.ul { text-decoration: underline 2px var(--c); text-underline-offset: 4px; }
mark.sq { text-decoration: underline wavy 1.5px var(--c); text-underline-offset: 4px; }
mark.st { text-decoration: line-through 2px var(--c); }
.ink { position: absolute; inset: 0px; width: 100%; height: 100%; pointer-events: none; z-index: 3; }
.fabs { position: absolute; right: 28px; bottom: 28px; z-index: 12; display: flex; flex-direction: column; align-items: flex-end; gap: 9px; }
.fab { width: 44px; height: 44px; border-radius: 50%; display: grid; place-items: center; box-shadow: var(--sh1); background: var(--s2) !important; border: 1px solid var(--ln2) !important; }
.fab:hover { background: var(--s3) !important; }
.tool { display: flex; align-items: center; gap: 3px; padding: 5px; border-radius: 12px; background: var(--s2); border: 1px solid var(--ln2); box-shadow: var(--shadow); }
.tool .sep { width: 1px; height: 22px; background: var(--ln2); margin: 0px 5px; }
.dot { width: 20px; height: 20px; border-radius: 50%; display: block; box-shadow: rgba(128, 128, 128, 0.5) 0px 0px 0px 1px inset; }
.sel { width: min(320px, 88vw); }
.sel .tool { box-shadow: none; border: 0px; background: none; padding: 0px; justify-content: space-between; }
.sel textarea { scrollbar-width: thin; scrollbar-color: var(--ln2) transparent; width: 100%; height: 84px; resize: none; border-right: 0px; border-bottom: 0px; border-left: 0px; border-image: none; border-top: 1px solid var(--ln); background: none; padding: 12px; outline: 0px; margin-top: 6px; }
.docs { flex: 1 1 0%; overflow: auto; padding: 26px 26px 100px; min-width: 0px; scrollbar-width: thin; scrollbar-color: var(--ln2) transparent; }
.sheet { position: relative; max-width: calc(780px*var(--z,1)); margin: 0px auto 22px; background: var(--paper); color: var(--ptx); border-radius: 10px; padding: calc(66px*var(--z,1)) calc(74px*var(--z,1)); font: calc(17px*var(--z,1))/1.65 Literata,serif; min-height: calc(940px*var(--z,1)); }
.sheet h1 { font-size: 1.65em; line-height: 1.25; margin: 0px 0px 0.3em; }
.sheet h2 { font-size: 1.18em; margin: 1.4em 0px 0.4em; }
.sheet p { margin: 0px 0px 0.85em; }
.sheet .by { font-style: italic; color: var(--pmut); padding-bottom: 1em; border-bottom: 1px solid var(--prule); margin-bottom: 1.3em; }
.scrim { position: absolute; inset: 0px; background: rgba(0, 0, 0, 0.55); z-index: 60; display: grid; place-items: center; padding: 20px; }
.info { display: grid; grid-template-columns: minmax(0px, 0.82fr) 1fr; width: min(880px, 100%); max-height: 100%; height: 590px; background: var(--s2); border-radius: 17px; overflow: hidden; box-shadow: var(--shadow); position: relative; }
.info .art { overflow: hidden; background: var(--s3); display: grid; place-items: center; }
.info .art > svg { width: 100%; height: 100%; display: block; }
.info .art.doc > svg { width: 72%; height: auto; border-radius: 6px; box-shadow: var(--shadow); }
.info .tx { padding: 44px 30px 26px; overflow: auto; scrollbar-width: thin; }
.info h2 { margin: 0px; font-size: 25px; line-height: 1.2; color: var(--t1); }
.info h3 { margin: 5px 0px 0px; font-size: 18px; }
.info dl { display: grid; grid-template-columns: repeat(3, 1fr); gap: 18px 16px; margin: 22px 0px; }
.info dt { font-size: 13px; font-weight: 700; color: var(--t1); }
.info dd { margin: 3px 0px 0px; overflow-wrap: anywhere; }
.info .x { position: absolute; right: 14px; top: 14px; background: var(--s4); z-index: 2; }
.tag { gap: 6px; align-items: center; border-radius: 12px; margin: 0px 5px 7px 0px; display: inline-flex !important; background: var(--s3) !important; padding: 6px 13px !important; font-size: 14px !important; }
.tag:hover { background: var(--s4) !important; }
.tag svg.i { width: 14px !important; height: 14px !important; }
.toast { position: absolute; bottom: 26px; left: 50%; transform: translateX(-50%); z-index: 80; background: var(--ac); color: var(--acT); border-radius: 12px; padding: 11px 20px; font-weight: 700; box-shadow: var(--shadow); }
@container main (max-width: 1000px) { .hb .conv span { display: none; } }
@container main (max-width: 680px) { .lib { padding: 18px 16px 40px; } }
@container main (max-width: 680px) { .hb .ti, .pn span { display: none; } }
@container main (max-width: 680px) { .hb { grid-template-columns: 1fr 0px auto; } }
@container main (max-width: 680px) { .docs { padding-inline: 12px; } }
@container main (max-width: 680px) { .sheet { padding: 34px 26px; } }
@container main (max-width: 680px) { .flow { inset: 34px 34px 50px; } }
@container main (max-width: 680px) { .turn { width: 32px; } }
@container main (max-width: 680px) { .list .card .open { grid-template-columns: 42px 1fr; } }
@container main (max-width: 680px) { .list .open > :nth-child(n+3) { display: none; } }
@container app (max-width: 860px) { #side { position: absolute; inset: 0px auto 0px 0px; box-shadow: var(--shadow); } }
@container app (max-width: 640px) { .info { grid-template-columns: 1fr; height: auto; overflow: auto; } }
@container app (max-width: 640px) { .info .art { height: 220px; } }
@container app (max-width: 640px) { .info .art > svg, .info .art.doc > svg { width: auto; height: 190px; } }
@container app (max-width: 640px) { .info .tx { padding-top: 22px; overflow: visible; } }
@container app (max-width: 640px) { .info dl { grid-template-columns: 1fr 1fr; } }
@media (prefers-reduced-motion: reduce) { #app * { transition: none !important; } }
.ib { border-radius: 9px; }
.pill { border-radius: 10px; }
.fab { border-radius: 12px; }
.seg { border-radius: 11px; }
.seg button { border-radius: 8px; }
.tool { border-radius: 13px; }
.search .pill { border-radius: 8px; }
.lib .search { border-radius: 13px; }
.fbtn { border-radius: 9px; }
.tag { border-radius: 8px; }
.sf2 { display: flex; gap: 4px; padding: 0px 10px 10px; }
.sf2 .ib { flex: 1 1 0%; background: var(--s2); }
.sf2 .ib:hover { background: var(--s3); }
.cap { font-size: 13px; white-space: nowrap; }
@container main (max-width: 1000px) { .cap { display: none; } }
.book .flow { inset: 44px max(60px, 50% - 340px) 54px; }
#app *, #app { caret-color: transparent; transition: none !important; }
```

## Sobras

Regras que nenhuma tela usa (edição, desenho, versões). **Não implementar:** `[hidden]` `.pgth` `.pgth button` `.pgth .p` `.pgth button[aria-current="true"] .p` `.pgth svg` `.seg svg.i` `.ink.on` `.ink .m` `.sheet[contenteditable]` `.sheet td` `.sheet table` `.topbar` `.edit .docs` `.savebar` `#board` `#board text` `.hist` `.hist h2` `.ver` `.ver:hover` `.ver[aria-current="true"]` `.ver i` `.ver[aria-current="true"] i` `.dbar` `.diff` `.dr` `.dr > div` `.dr > div + div` `.diff.uni .dr` `.diff.uni .dr > div + div` `.dr.cur` `.dr .h1` `.dr .h2` `.dr.head` `ins` `del` `.none` `.seg.modes span` `.hist` `.savebar .muted` `.savebar` `.savebar .pill`
