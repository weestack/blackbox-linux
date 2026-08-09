#!/usr/bin/env bash
# Provisions a Rocky Linux 10 VM as a remote-dev host

set -euo pipefail

export HOME="${HOME:-/root}"

RUST_NIGHTLY="nightly-2026-05-05"
BPF_LINKER_VERSION="0.10.3"

log() { printf '\n\033[1;34m==> %s\033[0m\n' "$*"; }

if [ "$(id -u)" -ne 0 ]; then
    echo "This VM is configured to run as root (eBPF load + LSM attach need it)." >&2
    exit 1
fi

log "dnf: enable EPEL and CRB repositories"
dnf install -y epel-release
dnf config-manager --set-enabled crb || true

log "dnf: build deps"
dnf groupinstall -y "Development Tools"
dnf install -y \
    ca-certificates \
    clang \
    clang-devel \
    curl \
    git \
    nano \
    tree \
    libbpf-devel \
    llvm \
    openssl-devel \
    pkgconfig \
    kernel-tools \
    bpftool

if ! command -v rustup >/dev/null 2>&1; then
    log "rustup: installing"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
        | sh -s -- -y --default-toolchain stable --profile minimal
fi

. "$HOME/.cargo/env"

log "rustup: toolchains"
rustup default stable
rustup toolchain install "${RUST_NIGHTLY}" --component rust-src --profile minimal

log "rustup: cross targets"
rustup target add --toolchain "${RUST_NIGHTLY}" x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu

log "dnf: cross-compile gcc"
dnf install -y \
    gcc-x86_64-linux-gnu \
    gcc-aarch64-linux-gnu || true

installed_bpf_linker="$(bpf-linker --version 2>/dev/null | awk '{print $2}' || true)"
if [ "${installed_bpf_linker}" != "${BPF_LINKER_VERSION}" ]; then
    log "cargo install bpf-linker ${BPF_LINKER_VERSION}"
    cargo install --locked --version "${BPF_LINKER_VERSION}" bpf-linker
fi

if [ "${INSTALL_AYA_TOOL:-0}" = "1" ]; then
    log "dnf: bpftool"
    dnf install -y bpftool
    cargo install --git https://github.com/aya-rs/aya aya-tool
    cargo install bindgen-cli
fi

if ! command -v cargo-deb >/dev/null 2>&1; then
    log "cargo install cargo-deb"
    cargo install --locked cargo-deb
fi

mkdir -p "$HOME/.cargo"
cat > "$HOME/.cargo/config.toml" <<'EOF'
[target.x86_64-unknown-linux-gnu]
linker = "x86_64-linux-gnu-gcc"

[target.aarch64-unknown-linux-gnu]
linker = "gcc"
EOF



log "Done."
