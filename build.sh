#!/bin/bash
# Multi-platform Rust build script using Docker

set -e

TARGETS=(
  "x86_64-unknown-linux-gnu:server-linux-x86_64:server"
  "x86_64-unknown-linux-gnu:client-linux-x86_64:client"
  "x86_64-pc-windows-gnu:server-windows-x86_64.exe:server"
  "x86_64-pc-windows-gnu:client-windows-x86_64.exe:client"
)

echo "Starting multi-platform Rust build..."
echo "Building for: Linux (x86_64), Windows (x86_64)"
echo ""

# Create dist directory
mkdir -p dist

# Run Docker build
docker build -t rust-reverse-proxy-builder:latest .

# Create container and extract binaries
CONTAINER_ID=$(docker create rust-reverse-proxy-builder:latest)
docker cp $CONTAINER_ID:/app/dist/. ./dist/
docker rm $CONTAINER_ID

echo ""
echo "✓ Build complete!"
echo "Output binaries in ./dist/"
ls -lh dist/
