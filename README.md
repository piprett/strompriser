<h1 align="center"> Strompriser </h1>
<p align="center">A robust service to fetch Norwegian electricity prices.</p>

## Goals

The goal of Strompriser is to fetch Norwegian electricity prices, especially for use in smarthomes, with a focus on being robust.

**Supported price sources:**

- Nord Pool
- ENTSO-E (API key required)

## Deployment

Strompriser will attempt to bind to port 3000. If that is not possible, it will exit with an error. It is designed to be ran in Docker, in which you can re-map the port to whatever you wish.

### Configuration

- `STROMPRISER_AUTH_PASSWORD` can be used to enable HTTP Basic authentication. Username is always empty.

### Compiling

Cross-compiling to Raspberry Pi 3:

```bash
cross build --target armv7-unknown-linux-musleabihf --release
```

## Design decisions

Try datasources in order. If a datasource is missing, try next datasource. If no datasource has it, don't push data.

Timezone is generally in UTC in as much as the program as possible. In locations this is not possible, such as for calculating tax, Europe/Oslo is used instead.
It is based on the IANA database, using the [`chrono_tz`](https://docs.rs/chrono-tz/latest/chrono_tz/) crate.

## Testing

To ensure a robust and consistent experience with as few bugs as possible, Strompriser is developed with a suite of unit tests and integration tests. [`googletest`](https://docs.rs/googletest/latest/googletest/) is used as assertion library. It is recommended to use [`nextest`](https://nexte.st/) to execute the tests, however `cargo test` can also be used.

A combination of unit tests and integrations tests is used. The unit tests test a standalone function or piece of code. These tests are located in the bottom of sourcecode files. The most important tests are the integration tests, these test the software in action, what _actually_ happens. Integration tests are located in the `/test` folder of the project.

## License

The Strompriser project is licensed under the [Mozilla Public License 2.0](https://www.mozilla.org/en-US/MPL/). This is means that in general, anyone may use the software for whatever they please.
