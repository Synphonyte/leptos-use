use leptos::prelude::*;

#[cfg_attr(feature = "ssr", allow(dead_code))]
/// Returns `None` if `location.href` is inaccessible (for example in a sandboxed
/// cross-origin iframe, where it throws a `SecurityError`) or cannot be parsed.
fn get() -> Option<web_sys::Url> {
    let href = window().location().href().ok()?;
    web_sys::Url::new(&href).ok()
}

pub mod params {
    use cfg_if::cfg_if;

    #[cfg(all(feature = "ssr", any(feature = "axum", feature = "actix")))]
    fn query_param(query: &str, key: &str) -> Option<String> {
        form_urlencoded::parse(query.as_bytes())
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.into_owned())
    }

    /// Read the first matching parameter from the request or browser URL.
    pub fn get(k: &str) -> Option<String> {
        cfg_if! { if #[cfg(all(feature = "ssr", feature = "axum"))] {
            let parts = leptos::prelude::use_context::<http1::request::Parts>()?;
            query_param(parts.uri.query()?, k)
        } else if #[cfg(all(feature = "ssr", feature = "actix"))] {
            let request = leptos::prelude::use_context::<leptos_actix::Request>()?;
            query_param(request.query_string(), k)
        } else if #[cfg(feature = "ssr")] {
            _ = k;
            None
        } else {
            use super::get as current_url;
            current_url()?.search_params().get(k)
        }}
    }
}
