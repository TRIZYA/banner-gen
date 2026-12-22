FROM node:22-bookworm-slim AS frontend
WORKDIR /app/frontend
COPY frontend/package*.json ./
RUN npm ci
COPY frontend/ ./
RUN npm run build

FROM rust:1-bookworm AS backend
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim AS runtime
WORKDIR /app
COPY --from=backend /app/target/release/banner-gen /usr/local/bin/banner-gen
COPY --from=frontend /app/frontend/dist ./frontend/dist
COPY assets ./assets
ENV PORT=3000
EXPOSE 3000
ENTRYPOINT ["/usr/local/bin/banner-gen"]