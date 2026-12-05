# simian-api image (ADR 0041, I-6). Build context: backend/. Built only by .github/workflows/deploy-api.yml,
# tagged with the git SHA and deployed by digest. Base images use exact versions, never `latest`;
# pin them by digest at scaffold (owner TODO: Rust version must match backend/rust-toolchain.toml).
# No secrets at build time or in the image (S-10): runtime secrets come from Key Vault references.

FROM rust:1.91-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked --bin simian-api \
 && cp target/release/simian-api /simian-api

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /simian-api /usr/local/bin/simian-api
USER nonroot:nonroot
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/simian-api"]
