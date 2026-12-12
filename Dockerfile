FROM debian:bookworm-slim

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y --no-install-recommends \
    debootstrap \
    squashfs-tools \
    xorriso \
    grub-pc-bin \
    grub-efi-amd64-bin \
    grub-common \
    grub2-common \
    mtools \
    dosfstools \
    ca-certificates \
    curl \
    rsync \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /work
