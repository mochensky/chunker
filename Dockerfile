FROM alpine:3.21

ARG TARGETARCH

RUN apk add --no-cache ca-certificates su-exec tini

# The static Linux builds of the release: build/chunker-linux-amd64 and build/chunker-linux-arm64.
COPY --chmod=755 build/chunker-linux-${TARGETARCH} /usr/local/bin/chunker
COPY --chmod=755 docker/entrypoint.sh /entrypoint.sh

# The access token and the downloaded server jars: /data/chunker.
ENV XDG_CACHE_HOME=/data

WORKDIR /server
VOLUME ["/data"]
EXPOSE 8730

ENTRYPOINT ["/sbin/tini", "--", "/entrypoint.sh"]
