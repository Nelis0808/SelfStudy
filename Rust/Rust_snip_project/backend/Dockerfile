# Stage 1: compile. The full `rust` image includes the C compiler SQLite needs.
FROM rust:1-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY migrations ./migrations
COPY src ./src
RUN cargo build --release

# Stage 2: a small runtime image with only the compiled binary.
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home snip \
    && mkdir /data && chown snip /data
COPY --from=build /app/target/release/snip /usr/local/bin/snip
USER snip
ENV DATABASE_URL=sqlite:///data/snip.db BIND_ADDR=0.0.0.0:3000
VOLUME /data
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=3s CMD curl -fs http://localhost:3000/health || exit 1
CMD ["snip"]
