# Strompriser

A useful utility to scrape, parse, and push Norwegian electricity prices.

Compiling for Raspberry Pi 3:

```bash
cross build --target armv7-unknown-linux-musleabihf --release
```

## Data sources

### Nordpool

## Deployment

Strompriser will attempt to bind to port 3000. If that is not possible, it will exit with an error. It is designed to be ran in Docker, in which you can re-map the port to whatever you wish.

## Design decisions

Try datasources in order. If a datasource is missing, try next datasource. If no datasource has it, don't push data.

## License

The Strompriser project is licensed under the [Mozilla Public License 2.0](https://www.mozilla.org/en-US/MPL/). This is means that in general, anyone may use the software for whatever they please.
