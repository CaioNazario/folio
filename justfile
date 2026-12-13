# Validação completa, na ordem do AGENTS.md ("Verificação automática").
# O cargo test vem antes do frontend porque regenera os bindings do ts-rs.
check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    npx eslint .
    npx tsc -b
    npx vitest run

# Clippy para o alvo do Android. O código atrás de cfg(target_os = "android")
# não compila no Linux, então só isto pega uma quebra dele. Pede o NDK em
# NDK_HOME: as engines têm C (o SQLite do rusqlite, por exemplo). O 24 do
# compilador é o minSdk de src-tauri/gen/android/app/build.gradle.kts.
check-android:
    #!/usr/bin/env bash
    set -euo pipefail
    bin="${NDK_HOME:?defina NDK_HOME com o NDK do Android}/toolchains/llvm/prebuilt/linux-x86_64/bin"
    export CC_aarch64_linux_android="$bin/aarch64-linux-android24-clang"
    export CXX_aarch64_linux_android="$bin/aarch64-linux-android24-clang++"
    export AR_aarch64_linux_android="$bin/llvm-ar"
    cargo clippy --target aarch64-linux-android -p folio-core -p folio --all-targets -- -D warnings

# Formata o código Rust.
fmt:
    cargo fmt --all

# Abre o app em modo de desenvolvimento.
dev:
    npm run tauri dev

# Downloads de cada plataforma, somados em todas as releases do GitHub.
downloads:
    gh api --paginate repos/CaioNazario/folio/releases --jq '.[].assets[] | select(.name != "SHA256SUMS") | [.name, .download_count] | @tsv' \
      | awk -F'\t' '{ p = $1 ~ /\.apk$/ ? "Android (.apk)" : $1 ~ /\.deb$/ ? "Linux .deb" : $1 ~ /\.rpm$/ ? "Linux .rpm" : $1 ~ /\.AppImage$/ ? "Linux AppImage" : $1 ~ /\.(exe|msi)$/ ? "Windows" : "other"; n[p] += $2; t += $2 } END { for (p in n) printf "%6d  %s\n", n[p], p | "sort -rn"; close("sort -rn"); printf "%6d  total\n", t }'
