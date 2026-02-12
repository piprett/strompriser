<h1 align="center"> Strompriser </h1>
<p align="center">Strompriser is a robust microservice to fetch and process Norwegian electricity prices.</p>

The goal of Strompriser is to be a robust microservice to fetch and process Norwegian electricity prices, particularily for homemade smarthome systems. The day-ahead price data can for example be used to optimize energy usage to the cheapest hours. Users of Home Assistant or those outside of Norway, might be better of using the [ge-spot](https://github.com/enoch85/ge-spot) project. It has the same relibability features, but also integrates with Home Assistant and is not specific to Norway.

The upstream APIs used for prices have historically been unreliable for personal use. To solve this, Strompriser has support for multiple price sources, with automatic fail-over. It supports [Nord Pool](https://www.nordpoolgroup.com/) with and without API key, and [ENTSO-E](https://transparency.entsoe.eu/) with API key. The collected market data must then be processed to a universal data structure, currency, and timezone. [Norges Bank's API](https://app.norges-bank.no/query/index.html#/no/currency?currency=EUR) is used to convert from Euros to Norwegian Kroner. Strompriser always delivers prices in NOK/kWh.

Strompriser exposes an HTTP API for other applications to receieve the processed data from. The API responses are in JSON and easy to work with. The exposed API is versioned, and no breaking changes will be pushed to existing versions. No authentication is implemented in Strompriser itself as there are numerous methods of authentication. This is trivial for users to implement using reverse proxies. Authentication would add unnecessary complexity to the software. There is also no graphical user interface implemented due to the scope of the project. Complexity could directly reduce the robustness of the service, undermining the initial goal. These scope constraints are similar to those of microservices.

## Taxes and fees

There are several taxes and fees in electricity costs. These are regularily updated, so configuration options let the user change them without updating the software.

1. Electricity price
2. Fees
   - Energy tax ("Energiledd")
   - Consumption tax ("Forbruksavgift")
3. VAT ("mva")
   - Not in `NO4`

## Deployment

Strompriser will attempt to bind to port 3000. If that is not possible, it will exit with an error. The software is designed to be ran inside virtual or containerized environments like Docker, which allows re-mapping the port.

### Compiling

Cross-compiling to Raspberry Pi 3:

```bash
cross build --target armv7-unknown-linux-musleabihf --release
```

### Configuration

Configure Strompriser using environment variables or CLI options. Environment variables are recommended.

| Name                                 | Environment variable           | Value type                                    |
| ------------------------------------ | ------------------------------ | --------------------------------------------- |
| Energy tax daytime override          | `STROMPRISER_ENERGY_TAX_DAY`   | Float NOK/kWh                                 |
| Energy tax nighttime override        | `STROMPRISER_ENERGY_TAX_NIGHT` | Float NOK/kWh                                 |
| Delivery areas to fetch and push for | `STROMPRISER_DELIVERY_AREAS`   | Comma seperated list of areas (e.g `NO2,NO3`) |

## Design decisions

Try datasources in order. If a datasource is missing, try next datasource. If no datasource has it, don't push data.

Timezone is generally in UTC in as much as the program as possible. In locations this is not possible, such as for calculating tax, Europe/Oslo is used instead. It is based on the IANA database using the [`chrono_tz`](https://docs.rs/chrono-tz/latest/chrono_tz/) crate. During compilation it is made sure that only Norwegian timezones are compiled.

## Testing

To ensure a robust and consistent experience with as few bugs as possible, Strompriser is developed with a suite of unit tests and integration tests. [`googletest`](https://docs.rs/googletest/latest/googletest/) is used as assertion library. It is recommended to use [`nextest`](https://nexte.st/) to execute the tests, however `cargo test` can also be used.

A combination of unit tests and integrations tests is used. The unit tests test a standalone function or piece of code. These tests are located in the bottom of sourcecode files. The most important tests are the integration tests, these test the software in action, what _actually_ happens. Integration tests are located in the `/test` folder of the project.

## Contributions and licensing

Strompriser is primarily designed to fit the creator's requirements. Issues and bug reports are welcome. Code contributions too are welcome, however beware of the scope of the project. The project is licensed under the [Mozilla Public License 2.0](https://www.mozilla.org/en-US/MPL/). This is means that in general, anyone may use the software for whatever they please, with attribution. It also means that anyone is permitted to fork the project and make adjustments as they see fit.
