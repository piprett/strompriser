<h1 align="center"> Strompriser </h1>
<p align="center">Strompriser is a robust microservice to fetch and process Norwegian electricity prices.</p>

The goal of Strompriser is to be a robust microservice to fetch and process Norwegian electricity prices, particularily for custom smarthome systems. The day-ahead price data can for example be used to optimize energy usage to the cheapest hours.

The upstream APIs used for prices have historically been unreliable for personal use. To solve this, Strompriser has support for multiple price sources, with automatic fail-over. It supports [Nord Pool](https://www.nordpoolgroup.com/), and the [ENTSO-E Transparency Platform](https://transparency.entsoe.eu/) (requires API key). The collected market data must then be processed to a universal data structure, currency, and timezone. [Norges Bank's API](https://app.norges-bank.no/query/index.html#/no/currency?currency=EUR) is used to convert from Euros to Norwegian Kroner. Strompriser always delivers prices in NOK/kWh.

Users of Home Assistant or those outside of Norway, might be more interested in the [ge-spot](https://github.com/enoch85/ge-spot) project. It has smiliar reliability features, but also integrates with Home Assistant and is not specific to Norway. Users looking for a fully integrated turnkey solution should consider [evcc](https://evcc.io/en/). These projects are not affiliated with Strompriser.

## Deployment

Strompriser will attempt to bind to port 3000. If that is not possible, it will exit with an error. The software is designed to be ran inside virtual or containerized environments like Docker, which allow re-mapping the port. When not using Docker, it is easy to build Strompriser to an executable binary: `cargo build --release`.

### General configuration

| Configuration Option                                    | Environment variable         | Value type                                    |
| ------------------------------------------------------- | ---------------------------- | --------------------------------------------- |
| Delivery areas to fetch and push data for. **REQUIRED** | `STROMPRISER_DELIVERY_AREAS` | Comma seperated list of areas (e.g `NO2,NO3`) |

### Price sources

Nordpool, the preferred price source, and does not require any configuration. ENTSO-E is available and recommended as a failover, but requires an API key. API keys are given for free to those who apply following [their guide](https://transparencyplatform.zendesk.com/hc/en-us/articles/12845911031188-How-to-get-security-token).

| Configuration Option | Environment variable         | Value type                                          |
| -------------------- | ---------------------------- | --------------------------------------------------- |
| ENTSO-E API key      | `STROMPRISER_ENTSOE_API_KEY` | API key, sometimes refered to as a "security token" |

### Taxes and fees

There are several taxes and fees in electricity costs. These are regularily updated, so configuration options let the administrator change them without updating the software. The fees are applied as follows:

1. Electricity price
2. Fees
   - Energy tax ("Energiledd")
   - Consumption tax ("Forbruksavgift")
3. VAT ("mva")
   - Not in `NO4`

| Configuration Option          | Environment variable           | Value type     |
| ----------------------------- | ------------------------------ | -------------- |
| VAT multiplier override       | `STROMPRISER_VAT_MULTIPLIER`   | Float, $`> 1`$ |
| Consumption tax override      | `STROMPRISER_CONSUMPTION_TAX`  | Float, NOK/kWh |
| Energy tax daytime override   | `STROMPRISER_ENERGY_TAX_DAY`   | Float, NOK/kWh |
| Energy tax nighttime override | `STROMPRISER_ENERGY_TAX_NIGHT` | Float, NOK/kWh |

## Development

Use of LLMs to generate code in this project should be avoided, and must be declared in the commit. For more information on contributions, see [CONTRIBUTING.md](https://github.com/piprett/strompriser/blob/main/CONTRIBUTING.md).

### Design decisions

Strompriser attempts to fetch prices using the enabled datasources in order until the entire day is fetched. If all datasources fail, retry later.

Strompriser exposes an HTTP API for other applications to retrieve the processed data from. The API responses are in JSON and easy to work with. The exposed API is versioned, and no breaking changes will be made to existing versions. No authentication is implemented in Strompriser itself as there are numerous methods of authentication. This is trivial for users to implement using reverse proxies, and authentication would add unnecessary complexity to the software. There is also no graphical user interface implemented due to the scope of the project. Complexity could directly reduce the robustness of the service, undermining the primary goal. These scope constraints are similar to those of microservices. The microservice architecture is also beneficial to security, as the electricity price fetcher is unable to access, for example, user data.

There is only implemented one currency exchange rate provider, as fail-over is not neccesarry. Not all power price sources require currency conversion. For example, the Nord Pool price source does not require conversion. This means that Strompriser can fetch prices like normal, even without working currency conversion. The exchange rates are also heavily cached as they are not critical. If it fails to fetch new data, it will use the last fetched one for up to 7 days, while logging a warning. Often times, consumers are only interested in how the electricity prices are in relation to others.

### Testing

To ensure a robust and consistent experience with as few bugs as possible, Strompriser is developed with a suite of unit tests and integration tests. [`googletest`](https://docs.rs/googletest/latest/googletest/) is used as assertion library. It is recommended to use [`nextest`](https://nexte.st/) to execute the tests (`cargo nextest r`), however `cargo test` also works.

A combination of unit tests and integrations tests is used. The unit tests test a standalone function or piece of code. These tests are located in the bottom of sourcecode files. The most important tests are the integration tests, these test the software in action, what _actually_ happens. Integration tests are located in the `/test` folder of the project.

### Security

The application is designed with security in mind. See the [security policy](https://github.com/piprett/strompriser) for information on reporting security vulnerabilities.

Supply-chain attacks is considered one of the biggest attack vectors of this software. The code dependencies is reduced to what is needed, and the crates used are popular. A minimum publish date has been configured for crates, in hope that other projects will discover attacks before Strompriser. Only the project maintainer has permission to publish new versions of the software. The GitHub actions do not have write permissions to the repository. Even with this in mind, it is recommended that consumers run the software in a container or micro-VM.
