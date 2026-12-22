# groundwork, built and tested the way it ships: the release binary, run on a clean system.
FROM rust:1.100.1-slim-trixie AS build
# native-tls links OpenSSL on Linux.
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY . .
RUN cargo build --locked --release --bin groundwork

FROM debian:trixie-20261218-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3t64 git && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/groundwork /usr/local/bin/groundwork
COPY fixtures /fixtures
# The image's own check: init from Twinora's answers, offline, without the gate.
RUN groundwork --offline init /tmp/check --skip-gate --answers /fixtures/answers/twinora.yaml > /dev/null \
 && test -f /tmp/check/apps/lab/docs/features/areas/use-cases.md \
 && rm -rf /tmp/check
WORKDIR /work
ENTRYPOINT ["groundwork"]
CMD ["--help"]
