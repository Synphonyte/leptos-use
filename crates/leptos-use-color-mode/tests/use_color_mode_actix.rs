#![cfg(all(feature = "ssr", feature = "actix", not(target_arch = "wasm32")))]

//! Server-side rendering with the color mode read from the URL of an Actix request.

use actix_web::test::TestRequest;
use leptos::prelude::*;
use leptos_use_color_mode::{
    ColorMode, UseColorModeOptions, UseColorModeReturn, use_color_mode_with_options,
};

/// Renders `use_color_mode` for a request to `uri` that has the mode `light` in its cookie.
fn render(uri: &str) -> ColorMode {
    let owner = Owner::new();
    owner.set();

    let request = TestRequest::with_uri(uri)
        .insert_header(("cookie", "leptos-use-color-scheme=light"))
        .to_http_request();
    provide_context(leptos_actix::Request::new(&request));

    let UseColorModeReturn { mode, .. } = use_color_mode_with_options(
        UseColorModeOptions::default()
            .cookie_enabled(true)
            .initial_value_from_url_param("color mode"),
    );

    mode.get_untracked()
}

#[test]
fn first_matching_url_parameter_overrides_the_cookie() {
    assert_eq!(
        render("/?ignored=light&color+mode=d%61rk&color+mode=light"),
        ColorMode::Dark
    );
}

#[test]
fn without_the_url_parameter_the_cookie_is_used() {
    assert_eq!(render("/"), ColorMode::Light);
    assert_eq!(render("/?ignored=dark"), ColorMode::Light);
}
