# Toolchain for `make olc` / `make qa`. Only the hardware-free `notlok-core` crate builds here.
FROM rust:1-slim
RUN rustup component add clippy rustfmt
WORKDIR /app/src-tauri
