# Simpler approach using 'cross' tool for easier cross-compilation
FROM rust:latest

WORKDIR /app

# Install cross tool
RUN cargo install cross

COPY . .

# Build for Linux x86_64
RUN cross build --release --target x86_64-unknown-linux-gnu --bin server
RUN cross build --release --target x86_64-unknown-linux-gnu --bin client

# Build for Windows x86_64
RUN cross build --release --target x86_64-pc-windows-gnu --bin server
RUN cross build --release --target x86_64-pc-windows-gnu --bin client

# Build for macOS x86_64 (requires macOS SDK)
# RUN cross build --release --target x86_64-apple-darwin --bin server
# RUN cross build --release --target x86_64-apple-darwin --bin client

# Create output directory
RUN mkdir -p /app/dist && \
    cp target/x86_64-unknown-linux-gnu/release/server /app/dist/server-linux-x86_64 && \
    cp target/x86_64-unknown-linux-gnu/release/client /app/dist/client-linux-x86_64 && \
    cp target/x86_64-pc-windows-gnu/release/server.exe /app/dist/server-windows-x86_64.exe && \
    cp target/x86_64-pc-windows-gnu/release/client.exe /app/dist/client-windows-x86_64.exe

CMD ["/bin/bash"]
