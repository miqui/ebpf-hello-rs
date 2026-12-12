FROM rust:1-bookworm AS tools
WORKDIR /src
# Pinned nightly (rust-toolchain.toml) is installed on first cargo use.
COPY rust-toolchain.toml .
RUN rustup toolchain install
# Prebuilt static bpf-linker (avoids matching a system LLVM). Arch picked at build time.
ARG BPF_LINKER_VERSION=0.13.0
RUN apt-get update && apt-get install -y --no-install-recommends zstd \
    && rm -rf /var/lib/apt/lists/* \
    && curl -fsSL "https://github.com/aya-rs/bpf-linker/releases/download/v${BPF_LINKER_VERSION}/bpf-linker-$(uname -m)-unknown-linux-musl.tar.zst" \
       | zstd -d | tar -x -C /usr/local/bin \
    && bpf-linker --version

FROM tools AS build
COPY . .
RUN cargo fmt --all --check \
    && (cd ebpf-hello-ebpf && cargo fmt --check) \
    && cargo clippy --locked -p ebpf-hello -- -D warnings \
    && cargo build --locked --release -p ebpf-hello

FROM debian:bookworm-slim AS runtime
COPY --from=build /src/target/release/ebpf-hello /usr/local/bin/ebpf-hello
COPY docker/entrypoint.sh /entrypoint.sh
ENTRYPOINT ["/entrypoint.sh"]
