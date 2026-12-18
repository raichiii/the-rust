FROM ubuntu:latest

RUN apt-get update \
    && apt-get -y install vim curl \
    && curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh -s -- -y \
    && rm -rf /var/lib/apt/lists/*

RUN apt-get update \
    && apt-get -y install build-essential

WORKDIR /workspace
