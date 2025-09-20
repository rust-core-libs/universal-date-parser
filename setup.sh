#!/bin/bash

# Universal Date Parser - Setup Script
# Comprehensive setup for development, testing, and publishing

set -e

echo "🚀 Setting up Universal Date Parser development environment..."

# Check if Rust is installed
if ! command -v rustc &> /dev/null; then
    echo "❌ Rust is not installed. Please install Rust first:"
    echo "   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

# Check if Cargo is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Cargo is not installed. Please install Rust toolchain first."
    exit 1
fi

echo "✅ Rust toolchain detected"

# Update Rust toolchain
echo "🔄 Updating Rust toolchain..."
rustup update

# Add WebAssembly target for WASM builds
echo "🌐 Adding WebAssembly target..."
rustup target add wasm32-unknown-unknown

# Install wasm-pack for WebAssembly packaging
if ! command -v wasm-pack &> /dev/null; then
    echo "📦 Installing wasm-pack..."
    curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
else
    echo "✅ wasm-pack already installed"
fi

# Install cargo-edit for dependency management
if ! cargo install --list | grep -q "cargo-edit"; then
    echo "🔧 Installing cargo-edit..."
    cargo install cargo-edit
else
    echo "✅ cargo-edit already installed"
fi

# Install criterion for benchmarking (if not already available)
echo "📊 Setting up benchmarking tools..."
if ! cargo install --list | grep -q "cargo-criterion"; then
    echo "📈 Installing cargo-criterion..."
    cargo install cargo-criterion
else
    echo "✅ cargo-criterion already installed"
fi

# Build the project
echo "🔨 Building Universal Date Parser..."
cargo build

# Run tests
echo "🧪 Running tests..."
cargo test

# Run benchmarks
echo "📊 Running performance benchmarks..."
cargo bench

# Build release version
echo "🚢 Building release version..."
cargo build --release

# Build WebAssembly version
echo "🌐 Building WebAssembly package..."
wasm-pack build --target web --out-dir pkg

# Check package contents
echo "📦 Verifying package contents..."
cargo package --list

echo ""
echo "✨ Setup complete! Universal Date Parser is ready for development."
echo ""
echo "📋 Available commands:"
echo "   cargo test          - Run test suite"
echo "   cargo bench         - Run performance benchmarks"
echo "   cargo build         - Build debug version"
echo "   cargo build --release - Build optimized release"
echo "   wasm-pack build     - Build WebAssembly package"
echo "   cargo package       - Create publication package"
echo ""
echo "🚀 Ready to parse dates at lightning speed!"
