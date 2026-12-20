FROM lukemathwalker/cargo-chef:latest-rust-1.100-bookworm AS chef
WORKDIR /build

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /build/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json -p struct_to_db -p link_import

COPY . .

RUN cargo build --release -p struct_to_db -p link_import

FROM debian:bookworm-slim AS runtime

RUN apt-get update && \
    apt-get install -y --no-install-recommends \
      ca-certificates \
      rclone \
      curl \
      bash && \
    rm -rf /var/lib/apt/lists/*

RUN useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin scholia

WORKDIR /app
COPY --from=builder /build/target/release/struct_to_db /build/target/release/link_import /usr/local/bin/
# The import scripts are shared verbatim with local dev (`just db <corpus>`,
# `just links`), so the jobs can never drift from the local flow.
COPY scripts/ingest.sh scripts/links.sh scripts/lib.sh /app/scripts/
COPY jobs/ingest/entrypoint.sh jobs/ingest/links_entrypoint.sh jobs/ingest/job_lib.sh /app/

RUN chmod +x /app/entrypoint.sh /app/links_entrypoint.sh
RUN mkdir -p /app/assets && chown -R scholia:scholia /app

USER scholia
ENTRYPOINT ["/app/entrypoint.sh"]
