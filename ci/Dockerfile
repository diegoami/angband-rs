# The CI container (ci/README.md): every Linux CI job runs in this image,
# and `ci/run.sh` runs any command in it locally, so a CI result reproduces
# with one command on any x86-64 machine with Docker.
#
# One toolchain everywhere: GCC 13.3.0 and Rust 1.100.0 (GOALS D4).
# ci/check-toolchain.sh fails a job whose compilers are not these. The base
# image is pinned by digest, Ubuntu packages by an archive snapshot, GCC by
# its exact package version, and Rust and rustup by exact version. Changing
# this file changes the image tag (ci/image-tag.sh).

# Ubuntu 24.04, pinned by digest.
ARG UBUNTU_IMAGE=docker.io/library/ubuntu:24.04@sha256:261d8cb462e9e7dba34577fd5e443220b1d9cc650157958bbab4523a5c5124e2
FROM ${UBUNTU_IMAGE}

# The package lists as they were at this instant, whenever the image is built.
ARG APT_SNAPSHOT=20261201T000000Z
# GCC 13.3.0: cc, gcc, g++ and cpp are this exact package.
ARG GCC_MAJOR=13
ARG GCC_PACKAGE_VERSION=13.3.0-6ubuntu2~24.04.1
# Rust: the same as rust-toolchain.toml (ci/check-toolchain.sh checks it).
ARG RUST_VERSION=1.100.0
ARG RUSTUP_VERSION=1.29.3

ENV DEBIAN_FRONTEND=noninteractive \
    LANG=C.UTF-8 \
    RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

# gcc-N and g++-N only, never the distribution's default `gcc` package, so
# that cc, gcc and g++ are one GCC. The rest are the oracle build (cmake and
# OpenSSL), terminal/frontend development, and the harness and its checks
# (python3, git, curl, xz, bc, gawk and ccache, among others).
#
# The snapshot is served over HTTPS only, and the base image has no CA
# certificates: they come first, from the image's own archive (HTTP, the
# packages checked by the archive's signatures) at the release pocket's
# versions, which never change, so the step is the same on every build.
# Certificate verification stays on; the snapshot step then installs its
# own ca-certificates and openssl over them.
ARG BOOTSTRAP_CA_CERTIFICATES=20240203
ARG BOOTSTRAP_OPENSSL=3.0.13-0ubuntu3
RUN apt-get update -qq \
 && apt-get install -y -qq --no-install-recommends \
      "ca-certificates=${BOOTSTRAP_CA_CERTIFICATES}" "openssl=${BOOTSTRAP_OPENSSL}" \
 && rm -rf /var/lib/apt/lists/*
# snapshot.ubuntu.com can go down for minutes to hours (502/503), and a bare
# `apt-get update` then only warns, so the install fails with "Unable to
# locate package". The update therefore fails on any fetch error and is tried
# three times. If the snapshot is still down, the build falls back to the
# regular archive and says so: GCC's exact package is still demanded, and
# ci/check-toolchain.sh checks it, but the other packages may then be newer
# than the snapshot. See ci/README.md before treating such an image as the
# fully snapshot-pinned one.
RUN snap="--snapshot ${APT_SNAPSHOT}"; ok=; \
    for i in 1 2 3; do \
      if apt-get -o Acquire::Retries=5 -o APT::Update::Error-Mode=any update -qq ${snap}; then ok=1; break; fi; \
      echo "snapshot fetch failed (try $i of 3)" >&2; sleep $((i * 10)); \
    done; \
    if [ -z "$ok" ]; then \
      echo "SNAPSHOT UNREACHABLE: building from the regular archive (GCC pin still enforced)" >&2; \
      snap=""; rm -rf /var/lib/apt/lists/*; \
      apt-get -o Acquire::Retries=5 -o APT::Update::Error-Mode=any update -qq; \
    fi \
 && { if [ -n "$ok" ]; then echo "snapshot ${APT_SNAPSHOT}"; else echo "regular archive"; fi; } > /etc/angband-rs-ci-apt-source \
 && apt-get -o Acquire::Retries=5 install -y -qq --no-install-recommends ${snap} \
      ca-certificates openssl \
      "gcc-${GCC_MAJOR}=${GCC_PACKAGE_VERSION}" "g++-${GCC_MAJOR}=${GCC_PACKAGE_VERSION}" "cpp-${GCC_MAJOR}=${GCC_PACKAGE_VERSION}" libc6-dev binutils make cmake pkg-config \
      libx11-dev libssl-dev libncurses-dev \
      python3 git curl xz-utils zstd gzip bzip2 zip unzip file patch less procps util-linux bc gawk ccache \
 && for t in gcc g++ cpp; do ln -sf "/usr/bin/$t-${GCC_MAJOR}" "/usr/local/bin/$t"; done \
 && ln -sf /usr/local/bin/gcc /usr/local/bin/cc \
 && ln -sf /usr/local/bin/g++ /usr/local/bin/c++ \
 && ! dpkg-query -W -f='${Status}' gcc 2>/dev/null | grep -q 'ok installed' \
 && rm -rf /var/lib/apt/lists/*

# Rust, by exact version, with the components CI checks with.
RUN curl -fsSL --retry 3 -o /tmp/rustup-init \
      "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init" \
 && curl -fsSL --retry 3 -o /tmp/rustup-init.sha256 \
      "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init.sha256" \
 && echo "$(cut -d' ' -f1 /tmp/rustup-init.sha256)  /tmp/rustup-init" | sha256sum -c - \
 && chmod +x /tmp/rustup-init \
 && /tmp/rustup-init -y -q --no-modify-path --profile minimal \
      --default-toolchain "${RUST_VERSION}" --component rustfmt,clippy \
 && rm /tmp/rustup-init /tmp/rustup-init.sha256 \
 && rm -rf "${CARGO_HOME}/registry" "${CARGO_HOME}/git" \
 && chmod -R a+rwX "${CARGO_HOME}" "${RUSTUP_HOME}"

# The checkout is mounted with another owner (the runner's, or the local
# user's): git accepts it.
RUN git config --system --add safe.directory '*'

# What the image holds, for the logs and for ci/README.md.
RUN printf '%s\n' "$(. /etc/os-release && echo "$PRETTY_NAME")" "$(cc --version | head -1)" \
      "$(rustc --version)" "$(cargo --version)" "$(cmake --version | head -1)" \
      "$(python3 --version)" > /etc/angband-rs-ci-toolchain \
 && cat /etc/angband-rs-ci-toolchain
