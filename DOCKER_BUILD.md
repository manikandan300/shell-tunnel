# Multi-Platform Docker Build for Rust Reverse Proxy

This project includes Docker setup for building Rust binaries for multiple platforms (Linux, Windows) without needing to install cross-compilation toolchains locally.

## Supported Targets

- **Linux** (x86_64): `x86_64-unknown-linux-gnu`
- **Windows** (x86_64): `x86_64-pc-windows-gnu`
- **macOS** (x86_64): `x86_64-apple-darwin` (requires additional setup)

## Quick Start

### Option 1: Using Build Scripts (Recommended)

#### On Linux/macOS:
```bash
chmod +x build.sh
./build.sh
```

#### On Windows (PowerShell):
```powershell
.\build.bat
```

This will:
1. Build the Docker image
2. Create binaries for Linux and Windows
3. Extract them to `./dist/` directory

### Option 2: Using Docker Compose

```bash
docker-compose up --build
```

### Option 3: Manual Docker Build

```bash
# Build the Docker image
docker build -t rust-reverse-proxy-builder:latest .

# Run the build
docker run --rm -v $(pwd)/dist:/app/dist rust-reverse-proxy-builder:latest

# On Windows (PowerShell):
docker run --rm -v ${PWD}/dist:/app/dist rust-reverse-proxy-builder:latest
```

## Output Files

After successful build, you'll find in the `./dist/` directory:

```
dist/
├── server-linux-x86_64      # Reverse proxy server for Linux
├── client-linux-x86_64      # Reverse proxy client for Linux
├── server-windows-x86_64.exe # Reverse proxy server for Windows
└── client-windows-x86_64.exe # Reverse proxy client for Windows
```

## Building Locally (without Docker)

If you want to build locally using Rust's cross-compilation:

```bash
# Install cross tool
cargo install cross

# Build for Linux
cross build --release --target x86_64-unknown-linux-gnu --bin server
cross build --release --target x86_64-unknown-linux-gnu --bin client

# Build for Windows
cross build --release --target x86_64-pc-windows-gnu --bin server
cross build --release --target x86_64-pc-windows-gnu --bin client
```

## Using Native Compilation (Recommended for Fastest Builds)

The fastest way is to build natively on each platform:

### Linux:
```bash
cargo build --release --bin server
cargo build --release --bin client
```

### Windows:
```powershell
cargo build --release --bin server
cargo build --release --bin client
```

### macOS:
```bash
cargo build --release --bin server
cargo build --release --bin client
```

## Troubleshooting

### Docker not found
- Install Docker Desktop from https://www.docker.com/products/docker-desktop
- Ensure Docker daemon is running

### Permission denied on build.sh
```bash
chmod +x build.sh
./build.sh
```

### Slow builds
- Docker builds take time on first run (downloading Rust toolchain)
- Subsequent builds are faster due to layer caching
- For faster iteration, use local native builds during development

## Deploy Strategy

1. **Development**: Build natively on your development machine
2. **CI/CD**: Use Docker for automated builds across platforms
3. **Distribution**: Name binaries clearly with target platform
   - `server-linux-x86_64` for Linux
   - `server-windows-x86_64.exe` for Windows
   - `server-macos-x86_64` for macOS (when enabled)

## Platform-Specific Notes

### Linux & Windows
Fully supported and tested via Docker cross-compilation.

### macOS
To build for macOS from Linux/Windows Docker, additional setup is needed:
- Install osxcross in the Docker image
- Provide macOS SDK files

This is currently commented out in the Dockerfile. For native macOS builds, compile directly on a macOS machine.

## Next Steps

1. Run the build script to generate binaries
2. Test each binary on its target platform
3. Add CI/CD pipeline (GitHub Actions, GitLab CI, etc.) for automated builds
