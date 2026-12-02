# Hurdles

Coisas que já nos morderam e como resolvemos. Leia antes de começar uma tarefa na área. Quando algo morder e a solução aparecer, registre aqui no mesmo commit da correção. Se ainda não há solução, o lugar é o `notes/`, não este arquivo.

Formato: **sintoma**, **causa**, **solução**.

## Máquina e build

### Compilar derruba o terminal

- **Sintoma:** durante `cargo build` ou `just check`, o terminal (Warp) fecha de repente, levando os agentes junto.
- **Causa:** a máquina de desenvolvimento tem 8 núcleos e 15 GB de RAM. Duas compilações completas em paralelo (duas worktrees ou dois agentes) esgotam CPU e memória.
- **Solução:**
  - Limite os jobs e a prioridade: `CARGO_BUILD_JOBS=4 nice -n 10 just check`. Com outra compilação rodando, use 2 jobs.
  - Não rode duas compilações completas ao mesmo tempo.

### Worktree de agente quebra o lint e os testes

- **Sintoma:** o ESLint falha com centenas de erros ("multiple candidate TSConfigRootDirs"), inclusive em arquivos do `src/` que não mudaram, e o Vitest roda testes em dobro.
- **Causa:** as worktrees dos agentes paralelos ficam em `.claude/worktrees/`, dentro do repositório, e o ESLint e o Vitest varrem a pasta.
- **Solução:**
  - `.claude` está nos `ignores` do `eslint.config.js` e no `exclude` do `vite.config.ts`.
  - `/.claude/worktrees/` está no `.gitignore`.
  - Não remova essas entradas.

## Testes do frontend

### Teste estoura o tempo sob carga

- **Sintoma:** um teste do Vitest, como o `App.test.tsx`, falha por timeout no `just check`, mas passa sozinho.
- **Causa:** a CPU está saturada por uma compilação em paralelo (load acima de 10).
- **Solução:** rode o teste sozinho, ou com `--maxWorkers=2`, para confirmar. Só investigue se ele falhar com a máquina livre.

### Command sem mock vira `null`

- **Sintoma:** `TypeError` longe da causa, como `Cannot read properties of null (reading 'trim')`.
- **Causa:** o `mockIPC` devolve `null` para todo command que o teste não declarou.
- **Solução:** declare o mock de cada command que o fluxo chama. Os da Entrada estão juntos em `INBOX_COMMANDS` (`src/app/fixtures.ts`).

### jsdom não tem `elementFromPoint`

- **Sintoma:** o teste de soltar arquivos sobre a árvore quebra com `document.elementFromPoint is not a function`.
- **Causa:** o jsdom não faz layout e não implementa a função.
- **Solução:** troque a função por um stub no próprio teste, como o `dropOn` de `src/app/Import.test.tsx` faz.

## Tauri e WebKitGTK

### A posição do drag-and-drop vem em pixels físicos

- **Sintoma:** soltar arquivos sobre um projeto da árvore cai no elemento errado em telas com escala diferente de 1.
- **Causa:** o evento `tauri://drag-drop` entrega `position` em pixels físicos, e o DOM trabalha em pixels CSS.
- **Solução:** divida a posição por `window.devicePixelRatio` antes do `elementFromPoint` (`src/features/inbox/dropTarget.ts`).

### Texto borrado em caixa centralizada

- **Sintoma:** um diálogo (Novo projeto, ou o "Converter arquivo" depois de entrar numa pasta) aparece com o texto levemente embaçado; outro diálogo, ou o mesmo com outra altura, fica nítido.
- **Causa:** centralizar com `top/left: 50%` mais `translate(-50%, -50%)`. Com altura (ou largura) ímpar, a metade cai em meio pixel, e o WebKitGTK desenha o texto da camada transformada fora da grade de pixels.
- **Solução:** centralizar pelo layout, que o motor alinha em pixel inteiro: o Dialog fica dentro do overlay com `grid place-items-center`; o toast usa `inset-x-0 mx-auto w-fit`. Não use `-translate-1/2` para centralizar caixa com texto.
- **Mesmo caso no arraste:** o rótulo que segue o cursor borrava com `translate`, porque o Wayland entrega a posição do cursor com casas decimais. Ele usa `left/top` arredondados (`ghostPosition`); por ser `fixed`, não recalcula o layout do resto.

## Memória

### A RAM do app não volta depois de uma conversão

- **Sintoma:** o processo do app (sem o WebKit) passa de ~150 MB para ~400 MB de heap (`RssAnon`) depois de converter o PDF do Go em todas as direções, e fica nesse patamar. Não é vazamento: estabiliza a partir da segunda rodada, e só ~60–100 MB estão em uso.
- **Causa:** o glibc guarda nas arenas a memória que a conversão libera. Duas coisas pioram isso: o Typst abre 8 threads (rayon) na primeira compilação, cada uma com sua arena e vivas até o app fechar; e o limite de `mmap` dinâmico, que sobe a cada bloco grande liberado e passa a pôr os buffers seguintes dentro das arenas, fragmentando-as. O `free()` só devolve o topo de uma arena; ninguém chamava `malloc_trim`. Trocar de alocador não resolveu: o mimalloc também ficou em 260–390 MB.
- **Solução:** `src-tauri/src/memory.rs` fixa `M_MMAP_THRESHOLD` em 128 KiB na abertura (sozinho, corta ~40%) e chama `malloc_trim(0)` ao fim de cada conversão (o heap fica em ~100 MB; nenhum custo de tempo medido). É o único módulo com `unsafe` do projeto. Para medir de novo: um harness que converte pelo `ConversionQueue` e lê `VmRSS`, `RssAnon` e `VmHWM` de `/proc/self/status` a cada passo.

### A RAM do WebKit sobe a cada DOCX aberto

- **Sintoma:** cada abertura de um DOCX soma de 11 a 19 MB ao WebKit (DOCX de 6,6 MB), e a memória só volta quando o app fecha. Fechar o documento não muda nada.
- **Causa:** o `docx-preview` entrega as imagens, as fontes embutidas e os marcadores de lista como URLs `blob:` e nunca as revoga. Cada URL prende os bytes no processo de rede do WebKit enquanto a página existir, e o app é uma página só.
- **Solução:** ao fechar o documento, o frontend revoga todas as URLs `blob:` que a página criou (`src/features/document/docx/blobUrls.ts`), inclusive as que chegam depois do fechamento, quando a renderização termina atrasada. A imagem EMF trocada pelo BMP ou pelo espaço reservado tem a URL revogada na troca (`undrawableImages.ts`). Commit `7fbe37c`. Os testes garantem a revogação, não a devolução da memória pelo WebKit: para confirmar, abra e feche o mesmo DOCX umas 5 vezes e some o PSS (`/proc/<pid>/smaps_rollup`) dos processos do WebKit a cada passo. Depois da primeira abertura, o valor deve ficar estável.

## Android

### O build não acha o SDK

- **Sintoma:** `tauri android init` ou `tauri android build` falha pedindo o SDK, o NDK ou o Java.
- **Causa:** o Gradle e o cargo-ndk leem tudo de variáveis de ambiente, e o JDK da máquina é o do asdf, fora do `PATH` padrão.
- **Solução:** exporte antes do build: `JAVA_HOME=~/.asdf/installs/java/openjdk-21.0.2`, `ANDROID_HOME=~/Android/Sdk` e `NDK_HOME=$ANDROID_HOME/ndk/28.2.13676358`. O SDK tem platform 36, build-tools 36.0.0, NDK r28c e platform-tools, instalados pelo `sdkmanager` das command-line tools.

### `adb install` recusado no Xiaomi

- **Sintoma:** `adb install` falha na hora com `INSTALL_FAILED_USER_RESTRICTED: Install canceled by user`, sem diálogo no celular.
- **Causa:** no HyperOS/MIUI, "Instalar via USB" (Opções do desenvolvedor) vem desligado, e o tempo limite da autorização de depuração derruba a permissão.
- **Solução:** ligue "Instalar via USB" (pede conta Mi) e desligue o tempo limite da autorização adb. Depois de mexer nas opções, ligue de novo a "Depuração USB" e aceite o computador. Com o APK de debug (~800 MB), `adb push` para `/data/local/tmp/` e `adb shell pm install -r` é mais previsível que o `adb install` direto.

### O app de debug não abre pelo nome do pacote

- **Sintoma:** `adb shell monkey -p com.caionazario.folio …` não abre nada depois de instalar o APK de debug.
- **Causa:** o build de debug acrescenta o sufixo `.debug` ao `applicationId`.
- **Solução:** use `com.caionazario.folio.debug` no debug, para abrir e para filtrar o `logcat` (`adb logcat --pid=$(adb shell pidof com.caionazario.folio.debug)`).

### O APK de release sai sem assinatura

- **Sintoma:** `npx tauri android build --apk` gera um APK de release que o Android recusa instalar (`INSTALL_PARSE_FAILED_NO_CERTIFICATES`).
- **Causa:** o `build.gradle.kts` gerado pelo Tauri não tem configuração de assinatura, e o APK de release precisa ser assinado. O de debug usa a chave de debug do SDK.
- **Solução:** o `app/build.gradle.kts` assina a release quando existe `src-tauri/gen/android/keystore.properties` (`password`, `keyAlias`, `storeFile`). O arquivo fica fora do git, pelo `.gitignore` do Android, e a chave fica fora do repositório. Sem o arquivo, a release continua saindo sem assinatura. Para uma chave de teste local:
  `keytool -genkeypair -keystore ~/.android/folio-test.jks -storetype PKCS12 -alias folio-test -keyalg RSA -keysize 4096 -validity 3650 -dname "CN=Folio test key"`.
  Um APK assinado com outra chave não atualiza o instalado: é preciso desinstalar antes. O pacote da release é `com.caionazario.folio`, sem o `.debug`, então ela convive com o app de debug no aparelho.

## Ponte Rust ↔ TypeScript

### Variante de erro nova quebra o `tsc -b`

- **Sintoma:** depois de criar uma variante em `Error`/`BridgeError`, o `tsc -b` falha nos dicionários de idioma.
- **Causa:** a seção `errors` dos dicionários usa `satisfies ErrorMessages`, que exige uma mensagem por variante. É proposital: nenhum erro chega à tela sem texto.
- **Solução:** escreva a mensagem em `src/lib/i18n/pt.ts` e `src/lib/i18n/en.ts` no mesmo commit da variante.
