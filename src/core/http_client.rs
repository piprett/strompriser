//! The http_client module standardizes the creation of reqwest clients.
//! The only exported member, HTTP_CLIENT, is a static that any part of the Strompriser application may use.

use reqwest::{Client, ClientBuilder, Url, dns, redirect};
use std::{
    net::SocketAddr,
    sync::{Arc, LazyLock, OnceLock},
    time::Duration,
};
use thiserror::Error;
use tracing::warn;

/// Array of all domains permitted to be destination with the default HTTP client.
/// This helps prevent SSRF attacks in a security in depth approach.
// TODO: Prevent local IPs (this is not a security issue, as it only aims to block when other measures fail)
const PERMITTED_DOMAINS: [&str; 3] = [
    "dataportal-api.nordpoolgroup.com",
    "web-api.tp.entsoe.eu",
    "data.norges-bank.no",
];

/// User-Agent of requests made by Strompriser. We act in good faith,
/// and as such make us identifiable to the upstream APIs.
const USER_AGENT: &str = concat!("Strompriser/", env!("CARGO_PKG_VERSION"));

/// Allows disabling protections, such as in tests.
/// When not set, it will default to protections being on.
/// When set to false, protections will be on.
/// Only when set to true, protections will be disabled.
pub static DISABLE_HTTP_PROTECTIONS: OnceLock<bool> = OnceLock::new();

pub static HTTP_CLIENT: LazyLock<Client> = LazyLock::new(|| {
    let protections_enabled = !DISABLE_HTTP_PROTECTIONS.get_or_init(|| false);

    if !protections_enabled {
        warn!("HTTP protections has been disabled. This should only be used during development!");
    }

    get_reqwest_client_builder(protections_enabled)
        .build()
        .expect("Unable to build HTTP client")
});

fn get_reqwest_client_builder(protections_enabled: bool) -> ClientBuilder {
    let mut client = Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(30))
        .redirect(redirect::Policy::custom(
            |attempt| match redirection_policy(attempt.url(), attempt.previous()) {
                Ok(()) => attempt.follow(),
                Err(msg) => attempt.error(msg),
            },
        ))
        .referer(false);

    if protections_enabled {
        client = client
            .dns_resolver(WhitelistDnsResolver {
                permitted: Arc::new(PERMITTED_DOMAINS),
            })
            .https_only(true);
    }

    client
}

fn redirection_policy(target: &Url, previous: &[Url]) -> Result<(), String> {
    let start = previous.last().expect("Redirect from nowhere");

    if previous.len() >= 3 {
        warn!(
            "Blocked HTTP request with redirect from {start} to {target} due to redirect count (>=3). This could suggest an upstream API change."
        );
        return Err("Too many redirects".to_string());
    }

    if !PERMITTED_DOMAINS.contains(&target.host_str().unwrap_or("")) {
        warn!(
            "Blocked HTTP request with redirect from {start} to {target} due to domain whitelist. This could suggest an SSRF attack or an upstream API change."
        );
        return Err("Attempted redirect to non-permitted domain".to_string());
    }

    warn!("HTTP redirect from {start} to {target}. This could suggest an upstream API change.");

    Ok(())
}

#[derive(Debug, Error)]
enum DnsResolverError {
    #[error("Not permitted to access domain {0}")]
    NotPermitted(String),
    #[error("Unable to lookup DNS entry: {0}")]
    Failure(String),
}

#[derive(Clone)]
struct WhitelistDnsResolver {
    permitted: Arc<[&'static str]>,
}

impl WhitelistDnsResolver {
    async fn resolve_domain(
        &self,
        domain: &str,
    ) -> Result<Option<SocketAddr>, Box<dyn std::error::Error + Send + Sync>> {
        const PORT_SEGMENT: &str = ":443";

        if !self.permitted.contains(&domain) {
            Err(DnsResolverError::NotPermitted(domain.to_string()))?;
        }

        let result = tokio::net::lookup_host([domain, PORT_SEGMENT].concat())
            .await
            .map_err(|e| {
                warn!("Error while resolving DNS domain {domain}. Caused by {e}");
                DnsResolverError::Failure(domain.to_string())
            })?
            .next();

        Ok(result)
    }
}

impl dns::Resolve for WhitelistDnsResolver {
    fn resolve(&self, name: dns::Name) -> dns::Resolving {
        let resolver = self.clone(); // Cheap to clone Arc

        Box::pin(async move {
            let result = resolver.resolve_domain(name.as_str()).await?;
            Ok::<dns::Addrs, _>(Box::new(result.into_iter()))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;
    use reqwest::Url;

    const EXAMPLE_PERMITTED: &str = PERMITTED_DOMAINS[0];

    #[gtest]
    fn test_permitted_domains_no_empty() {
        expect_that!(PERMITTED_DOMAINS, each(not(eq(""))))
    }

    #[gtest]
    fn test_permitted_domains_matches_parsed_host_str() {
        for domain in PERMITTED_DOMAINS {
            expect_that!(
                domain,
                eq(("https://".to_string() + domain)
                    .parse::<Url>()
                    .unwrap()
                    .host_str()
                    .unwrap())
            );
        }
    }

    #[gtest]
    fn test_user_agent_includes_project_name() {
        expect_that!(USER_AGENT.to_lowercase(), contains_substring("strompriser"));
    }

    #[gtest]
    fn test_user_agent_includes_version() {
        expect_that!(USER_AGENT, contains_substring(env!("CARGO_PKG_VERSION")));
        expect_that!(
            env!("CARGO_PKG_VERSION"),
            matches_regex(r"^[0-9]+\.[0-9]+\.[0-9]+$")
        );
    }

    // If it is long, it is a good indicator that the useragent is leaking data
    #[gtest]
    fn test_user_agent_not_long() {
        expect_that!(USER_AGENT.to_string(), char_count(le(32)));
    }

    #[gtest]
    fn test_redirect_policy_allows() {
        expect_that!(
            redirection_policy(
                &Url::parse(format!("https://{EXAMPLE_PERMITTED}/b").as_str()).unwrap(),
                &[Url::parse(format!("https://{EXAMPLE_PERMITTED}/a").as_str()).unwrap()],
            ),
            ok(())
        );
    }

    #[gtest]
    fn test_redirect_policy_denies_after_many() {
        expect_that!(
            redirection_policy(
                &Url::parse(format!("https://{EXAMPLE_PERMITTED}/e").as_str()).unwrap(),
                &[
                    Url::parse(format!("https://{EXAMPLE_PERMITTED}/a").as_str()).unwrap(),
                    Url::parse(format!("https://{EXAMPLE_PERMITTED}/b").as_str()).unwrap(),
                    Url::parse(format!("https://{EXAMPLE_PERMITTED}/c").as_str()).unwrap(),
                    Url::parse(format!("https://{EXAMPLE_PERMITTED}/d").as_str()).unwrap(),
                ],
            ),
            err(anything())
        );
    }

    #[gtest]
    fn test_redirect_policy_denies_unpermitted() {
        expect_that!(
            redirection_policy(
                &Url::parse("https://example.com/b").unwrap(),
                &[Url::parse("https://example.com/a").unwrap()],
            ),
            err(anything())
        );
    }

    #[tokio::test]
    #[gtest]
    async fn test_dns_resolves_permitted() {
        let resolver = WhitelistDnsResolver {
            permitted: Arc::new(["localhost"]),
        };
        expect_that!(resolver.resolve_domain("localhost").await, ok(anything()));
    }

    #[tokio::test]
    #[gtest]
    async fn test_dns_blocks_non_permitted() {
        let resolver = WhitelistDnsResolver {
            permitted: Arc::new(["example.com"]),
        };
        expect_that!(resolver.resolve_domain("localhost").await, err(anything()));
    }

    #[tokio::test]
    #[gtest]
    async fn test_dns_fails_nonexistant_domain() {
        let resolver = WhitelistDnsResolver {
            permitted: Arc::new(["domain.nonexistant"]),
        };
        expect_that!(
            resolver.resolve_domain("domain.nonexistant").await,
            err(anything())
        );
    }
}
