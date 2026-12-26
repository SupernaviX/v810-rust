FROM ubuntu:22.04

ARG DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
  g++ \
  make \
  ninja-build \
  file \
  curl \
  ca-certificates \
  python3 \
  git \
  sudo \
  gdb \
  libssl-dev \
  pkg-config \
  xz-utils \
  mingw-w64 \
  zlib1g-dev \
    && rm -rf /var/lib/apt/lists/*
RUN curl -OL https://github.com/Kitware/CMake/releases/download/v3.31.12/cmake-3.31.12-linux-x86_64.tar.gz && \
  tar -xvf cmake-3.31.12-linux-x86_64.tar.gz && \
  mv cmake-3.31.12-linux-x86_64/bin/* /usr/local/bin && \
  mv cmake-3.31.12-linux-x86_64/share/* /usr/local/share

COPY scripts/sccache.sh /scripts/
RUN sh /scripts/sccache.sh

ENV RUST_CONFIGURE_ARGS="--build=x86_64-unknown-linux-gnu"

COPY scripts/x86_64-gnu-next-trait-solver-polonius.sh /scripts/
ENV SCRIPT="/scripts/x86_64-gnu-next-trait-solver-polonius.sh"
