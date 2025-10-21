pub mod common;

use axum::{body::Body, extract::Request};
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
                .uri("/")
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
                .uri("/")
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
                .uri("/")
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
