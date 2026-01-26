FROM alpine:latest AS build

RUN apk update && apk add just cargo rust rust-wasm tar curl
RUN curl -L https://github.com/trunk-rs/trunk/releases/download/v0.21.14/trunk-aarch64-unknown-linux-musl.tar.gz -o /tmp/trunk.tar.gz
RUN tar -xvf /tmp/trunk.tar.gz -C /usr/local/bin trunk

COPY ./ ./2048
RUN cd /2048 && just server

FROM alpine:latest
COPY --from=build ./2048/target/release/server /usr/local/bin/2048-server