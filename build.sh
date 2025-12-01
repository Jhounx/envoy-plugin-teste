#!/bin/bash

# Script para compilar o plugin WASM

set -e

echo "🔨 Compilando plugin WASM..."

# Usa Rust 1.70.0 que suporta wasm32-wasi (necessário para Envoy)
RUST_VERSION="1.71.0"
TARGET="wasm32-wasi"

# Verifica se a toolchain está instalada
if ! rustup toolchain list | grep -q "$RUST_VERSION"; then
    echo "📦 Instalando Rust $RUST_VERSION..."
    rustup install $RUST_VERSION
    rustup target add $TARGET --toolchain $RUST_VERSION
fi

cd wasm

# Compila o plugin usando a versão específica do Rust
# Força o uso da toolchain do rustup removendo o Homebrew do PATH
echo "⚙️  Compilando com Rust $RUST_VERSION para target $TARGET..."
export PATH="$HOME/.rustup/toolchains/$RUST_VERSION-aarch64-apple-darwin/bin:/opt/homebrew/bin:$PATH"
RUSTUP_TOOLCHAIN=$RUST_VERSION cargo build --release --target $TARGET

# Copia o arquivo compilado para a raiz
echo "📋 Copiando arquivo WASM para a raiz..."
cp target/$TARGET/release/envoy_wasm_jwt.wasm ../envoy-wasm-jwt.wasm

echo "✅ Compilação concluída!"
echo "📁 Arquivo: ./envoy-wasm-jwt.wasm"

