frontend:
    cd yew && trunk --config release.toml build --cargo-profile release-s

server: frontend
    cargo build --features bundle-frontend --release --manifest-path server/Cargo.toml
