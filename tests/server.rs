pub mod common;

use std::collections::HashMap;

use axum::{body::Body, extract::Request};
use chrono::{DateTime, Utc};
use googletest::prelude::*;
use reqwest::{Method, StatusCode};
use tower::util::ServiceExt;

#[gtest]
#[tokio::test]
async fn password_auth_stops_request() {
    let router = common::testing_setup()
        .password("example password")
        .call()
        .await;

    let response = router
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/v1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    expect_that!(response.status(), eq(StatusCode::UNAUTHORIZED));
    expect_that!(
        response.headers().get("www-authenticate"),
        some(eq("Basic"))
    );
    expect_that!(response.headers().get("content-length"), some(eq("0")));
    expect_that!(common::convert_response_str(response).await, eq(""));
}

#[gtest]
#[tokio::test]
async fn password_auth_allows_authed_request() {
    let router = common::testing_setup()
        .password("example password")
        .call()
        .await;

    let response = router
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/v1")
                .header("Authorization", "Basic OmV4YW1wbGUgcGFzc3dvcmQ=") //base64(":example password")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    expect_that!(response.status(), eq(StatusCode::OK));
    expect_that!(response.headers().get("www-authenticate"), none());
    expect_that!(response.headers().get("content-length"), some(not(eq("0"))));
    expect_that!(common::convert_response_str(response).await, not(eq("")));
}

#[gtest]
#[tokio::test]
async fn password_auth_disabled() {
    let router = common::testing_setup().call().await;

    let response = router
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/v1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    expect_that!(response.status(), eq(StatusCode::OK));
    expect_that!(response.headers().get("www-authenticate"), none());
    expect_that!(response.headers().get("content-length"), some(not(eq("0"))));
    expect_that!(common::convert_response_str(response).await, not(eq("")));
}

#[gtest]
#[tokio::test]
async fn instance_metadata() {
    let router = common::testing_setup().call().await;

    let response = router
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/v1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    expect_that!(response.status(), eq(StatusCode::OK));

    let converted = common::convert_response(response).await;
    // version number matches SemVer
    expect_that!(
        converted.get("version").unwrap().as_str().unwrap(),
        matches_regex(r"^(\d+\.)?(\d+\.)?(\*|\d+)$")
    );

    // The default setup contains no price sources
    expect_that!(
        converted.get("enabledSources").unwrap().as_array().unwrap(),
        len(eq(0))
    )
}

#[gtest]
#[tokio::test]
async fn security_txt_serves() {
    let router = common::testing_setup().call().await;

    let response = router
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/.well-known/security.txt")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    expect_that!(response.status(), eq(StatusCode::OK));
    expect_that!(
        response.headers().get("Content-Type"),
        some(eq("text/plain; charset=utf-8"))
    );
}

#[gtest]
#[tokio::test]
async fn security_txt_expiry() {
    let router = common::testing_setup().call().await;

    let response = router
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/.well-known/security.txt")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let res = common::convert_response_str(response).await;
    let mut entries = HashMap::new();

    for line in res.lines() {
        let (key, value) = line.split_once(": ").unwrap();
        entries.insert(key, value);
    }

    let expiry_str = entries.get("Expires").unwrap();
    let expiry = expiry_str.parse::<DateTime<Utc>>().unwrap();
    assert_that!(expiry, gt(Utc::now()));
}
