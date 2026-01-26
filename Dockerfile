FROM alpine:latest AS build

RUN apk update && apk add just cargo
RUN cargo install --locked trunk

COPY ./ ./2048
RUN cd /2048 && just server

FROM alpine:latest
COPY --from=build ./2048/target/release/server /usr/local/bin/2048-server