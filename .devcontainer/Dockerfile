FROM mcr.microsoft.com/devcontainers/rust:1-bookworm

# System libraries needed to compile the Tauri desktop crate, mirroring
# .github/workflows/ci.yml (libwebkit2gtk-4.1-dev, librsvg2-dev) plus the
# packaging helper used by `tauri build`.
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        libwebkit2gtk-4.1-dev \
        librsvg2-dev \
        libgtk-3-dev \
        patchelf \
    && rm -rf /var/lib/apt/lists/*
