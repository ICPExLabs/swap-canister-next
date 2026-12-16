FROM rust:1.99.0-bookworm@sha256:114c7a4425406451c2866b6aafe69fe29b1b298832db1277d411ac73c82d04d6 AS tools

WORKDIR /build
COPY rust-toolchain.toml ./
RUN test "$(uname -m)" = x86_64 && rustup show active-toolchain && rustc --version

RUN curl -fsSL --retry 3 https://github.com/dfinity/ic-wasm/releases/download/0.9.11/ic-wasm-x86_64-unknown-linux-gnu.tar.xz -o ic-wasm.tar.xz \
    && echo "5aeea4ada46748a4b69e6d97d934074a64c45da4272882412103cce110aaf86b  ic-wasm.tar.xz" | sha256sum -c - \
    && tar -xJf ic-wasm.tar.xz --strip-components=1 -C /usr/local/bin ic-wasm-x86_64-unknown-linux-gnu/ic-wasm \
    && ic-wasm --version
RUN curl -fsSL --retry 3 https://github.com/protocolbuffers/protobuf/releases/download/v33.2/protoc-33.2-linux-x86_64.zip -o protoc.zip \
    && echo "b24b53f87c151bfd48b112fe4c3a6e6574e5198874f38036aff41df3456b8caf  protoc.zip" | sha256sum -c - \
    && unzip -q protoc.zip 'bin/protoc' 'include/*' -d /usr/local \
    && protoc --version

FROM tools AS dependencies
COPY Cargo.toml Cargo.lock ./
COPY common/Cargo.toml common/
COPY canisters/archive-token/Cargo.toml canisters/archive-token/
COPY canisters/archive-swap/Cargo.toml canisters/archive-swap/
COPY canisters/swap/Cargo.toml canisters/swap/
RUN cargo fetch --locked --target wasm32-unknown-unknown --target x86_64-unknown-linux-gnu

FROM dependencies AS build
ENV SOURCE_DATE_EPOCH=0 TZ=UTC LC_ALL=C CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0
COPY . .
RUN --network=none bash scripts/build-wasm.sh

FROM scratch AS artifacts
COPY --from=build /artifacts/ /
