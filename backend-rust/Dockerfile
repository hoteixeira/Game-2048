# ── Estágio de build ──────────────────────────────────────────────────────────
# Usa a imagem oficial do Rust para compilar o projeto em modo release.
FROM rust:1.86-slim AS builder

# Instala dependências de sistema necessárias para compilar o sqlx com TLS
RUN apt-get update && \
    apt-get install -y --no-install-recommends \
        pkg-config \
        libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copia os arquivos de dependências primeiro para aproveitar o cache de layers
COPY Cargo.toml Cargo.lock* ./

# Cria um main.rs falso para baixar e compilar apenas as dependências
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release 2>/dev/null || true

# Agora copia o código fonte real e compila o binário final
COPY src ./src
RUN touch src/main.rs && cargo build --release

# ── Estágio de execução ───────────────────────────────────────────────────────
# Imagem mínima Debian para executar o binário compilado
FROM debian:bookworm-slim

# Instala dependências de runtime (libssl para conexões TLS com MySQL)
RUN apt-get update && \
    apt-get install -y --no-install-recommends \
        ca-certificates \
        libssl3 \
        curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copia apenas o binário do estágio de build
COPY --from=builder /app/target/release/backend_2048 ./backend_2048

# Porta padrão do servidor
EXPOSE 8000

# Inicia o servidor Rust
CMD ["./backend_2048"]
