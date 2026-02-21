# Builder
FROM rust:1.93 AS builder

RUN rustup target add x86_64-unknown-linux-musl
RUN apt update && apt install -y musl-tools musl-dev
RUN update-ca-certificates

# Create appuser
ENV USER=strompriser
ENV UID=10001

RUN adduser \
    --disabled-password \
    --gecos "" \
    --home "/nonexistent" \
    --shell "/sbin/nologin" \
    --no-create-home \
    --uid "${UID}" \
    "${USER}"

WORKDIR /strompriser
COPY ./ .
RUN cargo build --target x86_64-unknown-linux-musl --release

# Final image
FROM scratch

# Import data from builder
COPY --from=builder /etc/passwd /etc/passwd
COPY --from=builder /etc/group /etc/group
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt

WORKDIR /strompriser

# Copy our build
COPY --from=builder /strompriser/target/x86_64-unknown-linux-musl/release/strompriser ./

# Use an unprivileged user
USER strompriser:strompriser

CMD ["/strompriser/strompriser"]
