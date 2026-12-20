pub mod common;

use axum::{body::Body, extract::Request};
use googletest::prelude::*;
use reqwest::{Method, StatusCode};
use tower::util::ServiceExt;

#[gtest]
#[tokio::test]
async fn instance_metadata() {
    let router = common::testing_setup(None);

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
    let router = common::testing_setup(None);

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

    let converted = common::convert_response_str(response).await;
    expect_that!(converted.len(), ge(100));
}

#[gtest]
#[tokio::test]
async fn homepage_serves() {
    let router = common::testing_setup(None);

    let response = router
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    expect_that!(response.status(), eq(StatusCode::OK));
    expect_that!(
        response.headers().get("Content-Type"),
        some(eq("text/html; charset=utf-8"))
    );

    let converted = common::convert_response_str(response).await;
    expect_that!(converted, char_count(ge(50)));
    expect_that!(
        converted,
        starts_with("<!doctype html>")
            .ignoring_unicode_case()
            .ignoring_outer_whitespace()
    );
    expect_that!(
        converted,
        ends_with("</html>")
            .ignoring_unicode_case()
            .ignoring_outer_whitespace()
    );
}

#[gtest]
#[tokio::test]
async fn price_data_unconfigured_vs_no_data() {
    let router = common::testing_setup(None);
    let response_enabled = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/v1/prices/NO3")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    expect_that!(response_enabled.status(), eq(StatusCode::NO_CONTENT));
    expect_that!(
        response_enabled.headers().get("Content-Type"),
        some(eq("application/json"))
    );

    let response_disabled = router
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/v1/prices/NO1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    expect_that!(response_disabled.status(), eq(StatusCode::NOT_FOUND));
    expect_that!(
        response_disabled.headers().get("Content-Type"),
        some(eq("application/json"))
    );
}
