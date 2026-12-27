use crate::{
    ColorMode, IntoElementMaybeSignal, MaybeRwSignal, StorageType, SyncSignalOptions,
    UseColorModeOptions, UseColorModeReturn, UseCookieOptions, UsePreferredDarkOptions,
    UseStorageOptions, sync_signal_with_options, url, use_cookie_with_options,
    use_preferred_dark_with_options, use_storage_with_options,
};
use cfg_if::cfg_if;
use codee::string::FromToStringCodec;
use leptos::prelude::*;
use leptos::reactive::wrappers::read::Signal;
use std::sync::Arc;

cfg_if! { if #[cfg(not(feature = "ssr"))] {
    use crate::ElementMaybeSignal;
    use wasm_bindgen::JsCast;
}}

/// Reactive color mode (dark / light / customs) with auto data persistence.
///
/// ## Demo
///
/// [Link to Demo](https://github.com/Synphonyte/leptos-use/tree/main/examples/use_color_mode)
///
/// ## Usage
///
/// ```
/// # use leptos::prelude::*;
/// # use leptos_use_color_mode::{use_color_mode, UseColorModeReturn};
/// #
/// # #[component]
/// # fn Demo() -> impl IntoView {
/// let UseColorModeReturn {
///     mode, // Signal<ColorMode::dark | ColorMode::light>
///     set_mode,
///     ..
/// } = use_color_mode();
/// #
/// # view! { }
/// # }
/// ```
///
/// By default, it will match with users' browser preference using [`fn@crate::use_preferred_dark`] (a.k.a. `ColorMode::Auto`).
/// When reading the signal, it will by default return the current color mode (`ColorMode::Dark`, `ColorMode::Light` or
/// your custom modes `ColorMode::Custom("some-custom")`). The `ColorMode::Auto` variant can
/// be included in the returned modes by enabling the `emit_auto` option and using [`use_color_mode_with_options`].
/// When writing to the signal (`set_mode`), it will trigger DOM updates and persist the color mode to local
/// storage (or your custom storage). You can pass `ColorMode::Auto` to set back to auto mode.
///
/// ```
/// # use leptos::prelude::*;
/// # use leptos_use_color_mode::{ColorMode, use_color_mode, UseColorModeReturn};
/// #
/// # #[component]
/// # fn Demo() -> impl IntoView {
/// # let UseColorModeReturn { mode, set_mode, .. } = use_color_mode();
/// #
/// mode.get(); // ColorMode::Dark or ColorMode::Light
///
/// set_mode.set(ColorMode::Dark); // change to dark mode and persist
///
/// set_mode.set(ColorMode::Auto); // change to auto mode
/// #
/// # view! { }
/// # }
/// ```
///
/// ## Options
///
/// ```
/// # use leptos::prelude::*;
/// # use leptos_use_color_mode::{use_color_mode_with_options, UseColorModeOptions, UseColorModeReturn};
/// #
/// # #[component]
/// # fn Demo() -> impl IntoView {
/// let UseColorModeReturn { mode, set_mode, .. } = use_color_mode_with_options(
///     UseColorModeOptions::default()
///         .attribute("theme") // instead of writing to `class`
///         .custom_modes(vec![
///             // custom colors in addition to light/dark
///             "dim".to_string(),
///             "cafe".to_string(),
///         ]),
/// ); // Signal<ColorMode::Dark | ColorMode::Light | ColorMode::Custom("dim") | ColorMode::Custom("cafe")>
/// #
/// # view! { }
/// # }
/// ```
///
/// ### Cookie
///
/// To persist color mode in a cookie, use `use_cookie_with_options` and specify `.cookie_enabled(true)`.
///
/// > Note: To work with SSR you have to add the `axum` or `actix` feature as described in [`fn@crate::use_cookie`].
///
/// ```rust
/// # use leptos::prelude::*;
/// # use leptos_meta::*;
/// # use leptos_use_color_mode::{use_color_mode_with_options, UseColorModeOptions, UseColorModeReturn};
/// #
/// # #[component]
/// # fn Demo() -> impl IntoView {
/// let UseColorModeReturn { mode, set_mode, .. } = use_color_mode_with_options(
///     UseColorModeOptions::default()
///         .cookie_enabled(true),
/// );
///
/// // This adds the color mode class to the `<html>` element even with SSR
/// view! {
///     <Html {..} class=move || mode.get().to_string()/>
/// }
/// # }
/// ```
///
/// For a working example please check out the [ssr example](https://github.com/Synphonyte/leptos-use/blob/main/examples/ssr/src/app.rs).
///
/// ## Server-Side Rendering
///
/// > Make sure you follow the [instructions in Server-Side Rendering](https://leptos-use.rs/server_side_rendering.html).
///
/// On the server this will try to read the
/// [`Sec-CH-Prefers-Color-Scheme` header](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/Sec-CH-Prefers-Color-Scheme)
/// to determine the color mode. If the header is not present it will return `ColorMode::Light`.
/// Please have a look at the linked documentation above for that header to see browser support
/// as well as potential server requirements.
///
/// > If you're using `axum` you have to enable the `"axum"` feature in your Cargo.toml.
/// > In case it's `actix-web` enable the feature `"actix"`.
///
/// ### URL parameter
///
/// If you set [`crate::UseColorModeOptions::initial_value_from_url_param`], the server reads that
/// parameter from the request's URL, so it renders the same initial mode as the client. It takes
/// precedence over the cookie and the header. This needs the `axum` or `actix` feature as well;
/// without them the parameter is only read on the client.
///
/// ### Bring your own header
///
/// In case you're neither using Axum nor Actix or the default implementation is not to your liking,
/// you can provide your own way of reading the color scheme header value using the option
/// [`crate::UseColorModeOptions::ssr_color_header_getter`].
///
/// ### Cookie
///
/// If `cookie_enabled` is set to `true`, a cookie will be used and if present this value will be used
/// on the server as well as on the client. Please note that you have to add the `axum` or `actix`
/// feature as described in [`fn@crate::use_cookie`].
///
/// `ColorMode::Auto` is stored together with the system's mode it resolves to (`auto-dark` or
/// `auto-light`), and rewritten when the system switches while a page is open. Without the header
/// above, the server renders that stored system mode, so only a first visit, or a system that
/// switched between two visits, shows `ColorMode::Light` until hydration. A custom mode therefore
/// can't start with `auto-`. The cookie lives for a year by default
/// ([`crate::UseColorModeOptions::cookie_max_age`]).
///
/// ## See also
///
/// * [`fn@crate::use_preferred_dark`]
/// * [`fn@crate::use_storage`]
/// * [`fn@crate::use_cookie`]
pub fn use_color_mode() -> UseColorModeReturn {
    use_color_mode_with_options(UseColorModeOptions::default())
}

/// Version of [`use_color_mode`] that takes a `UseColorModeOptions`. See [`use_color_mode`] for how to use.
pub fn use_color_mode_with_options<El, M>(options: UseColorModeOptions<El, M>) -> UseColorModeReturn
where
    El: IntoElementMaybeSignal<web_sys::Element, M>,
{
    #[allow(unused_variables)]
    let UseColorModeOptions {
        target,
        attribute,
        initial_value,
        initial_value_from_url_param,
        initial_value_from_url_param_to_storage,
        on_changed,
        storage_signal,
        custom_modes,
        storage_key,
        storage,
        storage_enabled,
        cookie_name,
        cookie_enabled,
        cookie_max_age,
        emit_auto,
        transition_enabled,
        listen_to_storage_changes,
        ssr_color_header_getter,
        _marker,
    } = options;

    let (cookie, set_cookie) = get_cookie_signal(&cookie_name, cookie_enabled, cookie_max_age);

    // Most browsers never send the color scheme header, so on the server the system's mode stored
    // with `auto` stands in for it.
    let cookie_system = cookie
        .get_untracked()
        .and_then(|value| value.strip_prefix("auto-").map(str::to_string));

    let preferred_dark = use_preferred_dark_with_options(UsePreferredDarkOptions {
        ssr_color_header_getter: Arc::new(move || {
            ssr_color_header_getter().or_else(|| cookie_system.clone())
        }),
    });

    let system = Signal::derive(move || {
        if preferred_dark.get() {
            ColorMode::Dark
        } else {
            ColorMode::Light
        }
    });

    let initial_value_from_url = initial_value_from_url_param
        .as_ref()
        .and_then(|param| url::params::get(param))
        .map(|value| ColorMode::from(value.as_str()));

    // The client would otherwise start from `initial_value` and only pick up the cookie in an
    // effect, after hydrating against what the server rendered from it.
    let initial_value = cookie
        .get_untracked()
        .map(|value| MaybeRwSignal::Static(cookie_mode(&value)))
        .unwrap_or(initial_value);

    let (store, set_store) = get_store_signal(
        initial_value,
        initial_value_from_url.clone(),
        initial_value_from_url_param_to_storage,
        storage_signal,
        &storage_key,
        storage_enabled && !cookie_enabled,
        storage,
        listen_to_storage_changes,
    );

    if cookie_enabled {
        let _ = sync_signal_with_options(
            (cookie, set_cookie),
            (store, set_store),
            SyncSignalOptions::with_assigns(
                move |store: &mut ColorMode, cookie: &Option<String>| {
                    if let Some(cookie) = cookie {
                        *store = cookie_mode(cookie);
                    }
                },
                move |cookie: &mut Option<String>, store: &ColorMode| {
                    *cookie = Some(cookie_value(store, &system.get_untracked()))
                },
            )
            // The first sync would overwrite the mode from the URL with the one from the cookie.
            .immediate(initial_value_from_url.is_none()),
        );

        // A system that switches while the page is open would otherwise leave the next load
        // rendering the old mode.
        Effect::watch(
            move || system.get(),
            move |system, _, _| {
                if store.get_untracked() == ColorMode::Auto {
                    set_cookie.set(Some(cookie_value(&ColorMode::Auto, system)));
                }
            },
            false,
        );
    }

    if let Some(value) = initial_value_from_url {
        if initial_value_from_url_param_to_storage {
            set_store.set(value);

            if cookie_enabled {
                // Effects only pick up changes made after their first run, so the cookie has to be
                // set in an effect that runs after the ones that write it to the browser.
                Effect::new(move |_| {
                    set_cookie.set(Some(cookie_value(
                        &store.get_untracked(),
                        &system.get_untracked(),
                    )));
                });
            }
        } else {
            *set_store.write_untracked() = value;
        }
    }

    let state = Signal::derive(move || {
        let value = store.get();
        if value == ColorMode::Auto {
            system.get()
        } else {
            value
        }
    });

    #[cfg(not(feature = "ssr"))]
    {
        let modes: Vec<String> = custom_modes
            .into_iter()
            .chain(vec![
                ColorMode::Dark.to_string(),
                ColorMode::Light.to_string(),
            ])
            .collect();

        let target = target.into_element_maybe_signal();

        let update_html_attrs = {
            move |target: ElementMaybeSignal<web_sys::Element>,
                  attribute: String,
                  value: ColorMode| {
                let el = target.get();

                if let Some(el) = el {
                    let mut style: Option<web_sys::HtmlStyleElement> = None;

                    if !transition_enabled
                        && let Ok(styl) = document().create_element("style")
                        && let Some(head) = document().head()
                    {
                        let styl: web_sys::HtmlStyleElement = styl.unchecked_into();
                        let style_string = "*,*::before,*::after{-webkit-transition:none!important;-moz-transition:none!important;-o-transition:none!important;-ms-transition:none!important;transition:none!important}";
                        styl.set_text_content(Some(style_string));
                        let _ = head.append_child(&styl);
                        style = Some(styl);
                    }

                    if attribute == "class" {
                        for mode in &modes {
                            if &value.to_string() == mode {
                                let _ = el.class_list().add_1(mode);
                            } else {
                                let _ = el.class_list().remove_1(mode);
                            }
                        }
                    } else {
                        let _ = el.set_attribute(&attribute, &value.to_string());
                    }

                    if !transition_enabled
                        && let Some(style) = style
                        && let Some(head) = document().head()
                    {
                        // Calling getComputedStyle forces the browser to redraw
                        if let Ok(Some(style)) = window().get_computed_style(&style) {
                            let _ = style.get_property_value("opacity");
                        }

                        let _ = head.remove_child(&style);
                    }
                }
            }
        };

        let default_on_changed = move |mode: ColorMode| {
            update_html_attrs(target, attribute.clone(), mode);
        };

        let on_changed = move |mode: ColorMode| {
            on_changed(mode, Arc::new(default_on_changed.clone()));
        };

        Effect::new({
            let on_changed = on_changed.clone();

            move |_| {
                on_changed.clone()(state.get());
            }
        });

        on_cleanup(move || {
            on_changed(state.get());
        });
    }

    let mode = Signal::derive(move || if emit_auto { store.get() } else { state.get() });

    UseColorModeReturn {
        mode,
        set_mode: set_store,
        store,
        set_store,
        system,
        state,
    }
}

fn get_cookie_signal(
    cookie_name: &str,
    cookie_enabled: bool,
    cookie_max_age: Option<i64>,
) -> (Signal<Option<String>>, WriteSignal<Option<String>>) {
    if cookie_enabled {
        use_cookie_with_options::<String, FromToStringCodec>(
            cookie_name,
            UseCookieOptions::default()
                .path("/")
                .max_age::<i64>(cookie_max_age),
        )
    } else {
        let (value, set_value) = signal(None);
        (value.into(), set_value)
    }
}

fn cookie_value(mode: &ColorMode, system: &ColorMode) -> String {
    match mode {
        ColorMode::Auto => format!("auto-{system}"),
        mode => mode.to_string(),
    }
}

fn cookie_mode(value: &str) -> ColorMode {
    if value.starts_with("auto-") {
        ColorMode::Auto
    } else {
        ColorMode::from(value)
    }
}

#[allow(clippy::too_many_arguments)]
fn get_store_signal(
    initial_value: MaybeRwSignal<ColorMode>,
    initial_value_from_url: Option<ColorMode>,
    initial_value_from_url_to_storage: bool,
    storage_signal: Option<RwSignal<ColorMode>>,
    storage_key: &str,
    storage_enabled: bool,
    storage: StorageType,
    listen_to_storage_changes: bool,
) -> (Signal<ColorMode>, WriteSignal<ColorMode>) {
    let use_stored = |initial_value| {
        let (stored, set_stored, _) = use_storage_with_options::<ColorMode, FromToStringCodec>(
            storage,
            storage_key,
            UseStorageOptions::default()
                .listen_to_storage_changes(listen_to_storage_changes)
                .initial_value(initial_value),
        );
        (stored, set_stored)
    };

    if let Some(storage_signal) = storage_signal {
        let (store, set_store) = storage_signal.split();
        (store.into(), set_store)
    } else if let Some(value) = initial_value_from_url {
        let (store, set_store) = signal(value.clone());
        let store = Signal::from(store);

        if storage_enabled {
            // `use_storage` persists whatever its signal holds when its effects first run, so the
            // mode from the URL lives in its own signal and only later changes are synced.
            let initial_value = initial_value.into_signal().0.get_untracked();
            let (stored, set_stored) = use_stored(MaybeRwSignal::Static(initial_value));

            if initial_value_from_url_to_storage {
                set_stored.set(value);
            }

            let _ = sync_signal_with_options(
                (stored, set_stored),
                (store, set_store),
                SyncSignalOptions::default().immediate(false),
            );
        }

        (store, set_store)
    } else if storage_enabled {
        use_stored(initial_value)
    } else {
        initial_value.into_signal()
    }
}
