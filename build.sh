#!/bin/bash
# Script para compilar e executar o projeto (Linux/macOS)

set -e

echo "=========================================="
echo "Desafio Estruturas de Dados - Rust"
echo "=========================================="
echo ""

# Verificar se Rust está instalado
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust não está instalado!"
    echo "Visite: https://www.rust-lang.org/tools/install"
    exit 1
fi

echo "✓ Rust encontrado"
echo ""

# Limpar build anterior (opcional)
echo "Limpando builds anteriores..."
cargo clean

echo ""
echo "Compilando projeto..."
cargo build --release

echo ""
echo "Executando testes..."
cargo test

echo ""
echo "=========================================="
echo "✅ Compilação e testes concluídos!"
echo "=========================================="
echo ""
echo "Para executar o programa:"
echo "  cargo run --release"
echo ""
echo "Para executar em modo debug:"
echo "  cargo run"
echo ""
