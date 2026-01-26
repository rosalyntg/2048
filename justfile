frontend:
    cd yew && trunk --config release.toml build --cargo-profile release-s

server_native: frontend
    cargo build --features bundle-frontend --release --manifest-path server/Cargo.toml

server_arm64: frontend
    RUSTFLAGS="-Clinker=aarch64-linux-gnu-gcc" cargo build --features bundle-frontend --release --manifest-path server/Cargo.toml --target aarch64-unknown-linux-musl