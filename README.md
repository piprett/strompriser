# Strompriser

A useful utility to scrape, parse, and push Norwegian electricity prices.

Compiling for Raspberry Pi 3:

```bash
cross build --target armv7-unknown-linux-musleabihf --release
```

## Data sources

### Nordpool

## Design decisions

Try datasources in order. If a datasource is missing, try next datasource. If no datasource has it, don't push data.
