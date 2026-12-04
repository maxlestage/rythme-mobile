# The presentation site (site/): Facile serves it. Rythme is installed by its
# installer, then Facile by Rythme: ready-to-use programs, no Rust.
FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home-dir /app app
RUN curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh -s -- --dir /usr/local/bin \
    && rythme install facile --dir /usr/local/bin
WORKDIR /app
COPY site/ .
USER app
ENV PORT=3000 FACILE_ENV=production
EXPOSE 3000
CMD ["facile", "serve", "."]
