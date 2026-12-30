#!/bin/sh
# Monta o site em target/site. Precisa do alvo: rustup target add wasm32-unknown-unknown
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --profile site --target wasm32-unknown-unknown -p henwatch-web
rm -rf target/site
mkdir -p target/site
cp site/index.html site/estilo.css site/pagina.js site/icone.svg target/site/
cp docs/img/escuro.png target/site/previa.png
cp target/wasm32-unknown-unknown/site/henwatch_web.wasm target/site/henwatch.wasm
