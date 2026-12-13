FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        grub-common \
        grub2-common \
        grub-pc-bin \
        xorriso \
        mtools \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /work
