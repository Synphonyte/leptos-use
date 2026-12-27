#![cfg(target_arch = "wasm32")]

use codee::string::FromToStringCodec;
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos_use_core::ConnectionReadyState;
use leptos_use_core::ReconnectLimit;
use leptos_use_websocket::{UseWebSocketOptions, UseWebSocketReturn, use_websocket_with_options};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

/// Nothing listens on this port, so every connection attempt fails right away
/// and drives the reconnect logic without needing a server.
const UNREACHABLE: &str = "ws://127.0.0.1:49517/";

const MOCK_WEBSOCKET_JS: &str = r#"
(() => {
    if (globalThis.__wsMock) {
        return;
    }

    const RealWebSocket = globalThis.WebSocket;
    let behavior = "manual";
    const sockets = [];

    class MockWebSocket {
        static CONNECTING = 0;
        static OPEN = 1;
        static CLOSING = 2;
        static CLOSED = 3;

        constructor(url, protocols) {
            this.url = url;
            this.protocols = protocols;
            this.readyState = 0;
            this.binaryType = "blob";
            this.onopen = null;
            this.onmessage = null;
            this.onerror = null;
            this.onclose = null;
            this.sent = [];
            this._closeDispatched = false;
            sockets.push(this);

            if (behavior === "accept-then-close") {
                queueMicrotask(() => {
                    if (this.readyState !== 0) return;
                    this.readyState = 1;
                    if (this.onopen) this.onopen(new Event("open"));
                    queueMicrotask(() => this.serverClose());
                });
            }
        }

        send(data) {
            this.sent.push(data);
        }

        close() {
            if (this.readyState >= 2) return;
            this.readyState = 2;
            queueMicrotask(() => this.serverClose());
        }

        serverClose() {
            if (this._closeDispatched) return;
            this.readyState = 3;
            this._closeDispatched = true;
            if (this.onclose) this.onclose(new CloseEvent("close"));
        }
    }

    globalThis.__wsMock = {
        install(mode) {
            behavior = mode;
            sockets.length = 0;
            Object.defineProperty(globalThis, "WebSocket", {
                configurable: true,
                writable: true,
                value: MockWebSocket,
            });
        },
        restore() {
            Object.defineProperty(globalThis, "WebSocket", {
                configurable: true,
                writable: true,
                value: RealWebSocket,
            });
        },
        count() {
            return sockets.length;
        },
        open(i) {
            const socket = sockets[i];
            socket.readyState = 1;
            if (socket.onopen) socket.onopen(new Event("open"));
        },
        serverError(i) {
            const socket = sockets[i];
            socket.readyState = 3;
            if (socket.onerror) socket.onerror(new Event("error"));
        },
        serverClose(i) {
            sockets[i].serverClose();
        },
        sentCount(i) {
            return sockets[i].sent.length;
        },
        sent(i, j) {
            return sockets[i].sent[j];
        },
    };
})();
"#;

fn install_mock(mode: &str) {
    js_sys::eval(MOCK_WEBSOCKET_JS).unwrap();
    js_sys::eval(&format!("globalThis.__wsMock.install(\"{mode}\")")).unwrap();
}

fn restore_mock() {
    js_sys::eval("globalThis.__wsMock.restore()").unwrap();
}

fn mock_count() -> u32 {
    js_sys::eval("globalThis.__wsMock.count()")
        .unwrap()
        .as_f64()
        .unwrap() as u32
}

fn mock_open(index: u32) {
    js_sys::eval(&format!("globalThis.__wsMock.open({index})")).unwrap();
}

fn mock_server_error(index: u32) {
    js_sys::eval(&format!("globalThis.__wsMock.serverError({index})")).unwrap();
}

fn mock_server_close(index: u32) {
    js_sys::eval(&format!("globalThis.__wsMock.serverClose({index})")).unwrap();
}

fn mock_sent_count(index: u32) -> u32 {
    js_sys::eval(&format!("globalThis.__wsMock.sentCount({index})"))
        .unwrap()
        .as_f64()
        .unwrap() as u32
}

fn mock_sent(index: u32, message_index: u32) -> String {
    js_sys::eval(&format!(
        "globalThis.__wsMock.sent({index}, {message_index})"
    ))
    .unwrap()
    .as_string()
    .unwrap()
}

type CallbackSlot = Arc<Mutex<Option<Box<dyn Fn() + Send + Sync>>>>;

// `close()` records that the socket was closed on purpose, and that flag gates
// every future automatic reconnect. It was never cleared again, so after a
// deliberate close the hook still reconnected on demand via `open()` but then
// refused to recover from any later unintentional drop for the rest of its
// life.
#[wasm_bindgen_test]
async fn reopening_restores_automatic_reconnects() {
    let _ = any_spawner::Executor::init_wasm_bindgen();

    let owner = Owner::new();
    owner.set();

    let closes = Arc::new(AtomicU32::new(0));

    let UseWebSocketReturn {
        open,
        close,
        ready_state,
        ..
    } = {
        let closes = Arc::clone(&closes);

        use_websocket_with_options::<String, String, FromToStringCodec, _, _>(
            UNREACHABLE,
            UseWebSocketOptions::default()
                .immediate(false)
                .reconnect_interval(200)
                .reconnect_limit(ReconnectLimit::Limited(10))
                .on_close(move |_| {
                    closes.fetch_add(1, Ordering::SeqCst);
                }),
        )
    };

    // Open, let the attempt fail, then close deliberately.
    open();
    for _ in 0..40 {
        TimeoutFuture::new(25).await;
        if closes.load(Ordering::SeqCst) > 0 {
            break;
        }
    }
    close();
    TimeoutFuture::new(400).await;

    let before_reopen = closes.load(Ordering::SeqCst);

    // Reopen. This attempt fails too, and because the user did not close it
    // this time the hook has to retry on its own.
    open();
    TimeoutFuture::new(1200).await;

    assert!(
        closes.load(Ordering::SeqCst) >= before_reopen + 2,
        "after reopening, a dropped connection must be retried automatically; \
         saw {} close events, {before_reopen} of them before reopening",
        closes.load(Ordering::SeqCst)
    );
    assert_ne!(ready_state.get_untracked(), ConnectionReadyState::Open);
}

#[wasm_bindgen_test]
async fn reconnect_limit_stops_immediate_open_close_loops() {
    let _ = any_spawner::Executor::init_wasm_bindgen();
    let owner = Owner::new();
    owner.set();
    install_mock("accept-then-close");

    let UseWebSocketReturn { open, close, .. } =
        use_websocket_with_options::<String, String, FromToStringCodec, _, _>(
            "ws://mock.test/",
            UseWebSocketOptions::default()
                .immediate(false)
                .reconnect_interval(40)
                .reconnect_limit(ReconnectLimit::Limited(3)),
        );

    open();
    TimeoutFuture::new(300).await;

    assert_eq!(
        mock_count(),
        4,
        "the initial connection plus three reconnect attempts should be tried"
    );

    close();
    TimeoutFuture::new(20).await;
    restore_mock();
}

#[wasm_bindgen_test]
async fn stable_connection_resets_reconnect_limit() {
    let _ = any_spawner::Executor::init_wasm_bindgen();
    let owner = Owner::new();
    owner.set();
    install_mock("manual");

    let UseWebSocketReturn { open, close, .. } =
        use_websocket_with_options::<String, String, FromToStringCodec, _, _>(
            "ws://mock.test/",
            UseWebSocketOptions::default()
                .immediate(false)
                .reconnect_interval(50)
                .reconnect_limit(ReconnectLimit::Limited(1)),
        );

    open();
    mock_open(0);
    TimeoutFuture::new(1100).await;
    mock_server_close(0);
    TimeoutFuture::new(80).await;
    assert_eq!(mock_count(), 2);

    mock_open(1);
    TimeoutFuture::new(1100).await;
    mock_server_close(1);
    TimeoutFuture::new(80).await;
    assert_eq!(
        mock_count(),
        3,
        "a connection that stayed open long enough must reset the reconnect limit"
    );

    close();
    TimeoutFuture::new(20).await;
    restore_mock();
}

#[wasm_bindgen_test]
async fn reconnect_limit_applies_to_short_reconnect_intervals() {
    let _ = any_spawner::Executor::init_wasm_bindgen();
    let owner = Owner::new();
    owner.set();
    install_mock("manual");

    let UseWebSocketReturn { open, close, .. } =
        use_websocket_with_options::<String, String, FromToStringCodec, _, _>(
            "ws://mock.test/",
            UseWebSocketOptions::default()
                .immediate(false)
                .reconnect_interval(10)
                .reconnect_limit(ReconnectLimit::Limited(2)),
        );

    open();
    for index in 0..3 {
        assert_eq!(mock_count(), index + 1);
        // stays open longer than the reconnect interval, but not long enough to be stable
        mock_open(index);
        TimeoutFuture::new(60).await;
        mock_server_close(index);
        TimeoutFuture::new(60).await;
    }

    assert_eq!(
        mock_count(),
        3,
        "the initial connection plus two reconnect attempts should be tried"
    );

    close();
    TimeoutFuture::new(20).await;
    restore_mock();
}

#[wasm_bindgen_test]
async fn on_open_sees_open_state_and_can_send() {
    let _ = any_spawner::Executor::init_wasm_bindgen();
    let owner = Owner::new();
    owner.set();
    install_mock("manual");

    let observed_open = Arc::new(AtomicBool::new(false));
    let hook: CallbackSlot = Arc::new(Mutex::new(None));

    let result = {
        let hook = Arc::clone(&hook);

        use_websocket_with_options::<String, String, FromToStringCodec, _, _>(
            "ws://mock.test/",
            UseWebSocketOptions::default()
                .immediate(false)
                .on_open(move |_| {
                    if let Some(callback) = hook.lock().unwrap().as_ref() {
                        callback();
                    }
                }),
        )
    };

    {
        let ready_state = result.ready_state;
        let send = result.send.clone();
        let observed_open = Arc::clone(&observed_open);

        *hook.lock().unwrap() = Some(Box::new(move || {
            observed_open.store(
                ready_state.get_untracked() == ConnectionReadyState::Open,
                Ordering::SeqCst,
            );
            send(&"hello".to_string());
        }));
    }

    (result.open)();
    mock_open(0);

    assert!(observed_open.load(Ordering::SeqCst));
    assert_eq!(mock_sent_count(0), 1);
    assert_eq!(mock_sent(0, 0), "hello");

    *hook.lock().unwrap() = None;
    (result.close)();
    TimeoutFuture::new(20).await;
    restore_mock();
}

#[wasm_bindgen_test]
async fn on_close_sees_closed_state_and_can_replace_socket() {
    let _ = any_spawner::Executor::init_wasm_bindgen();
    let owner = Owner::new();
    owner.set();
    install_mock("manual");

    let observed_closed = Arc::new(AtomicBool::new(false));
    let closes = Arc::new(AtomicU32::new(0));
    let hook: CallbackSlot = Arc::new(Mutex::new(None));

    let result = {
        let hook = Arc::clone(&hook);
        let closes = Arc::clone(&closes);

        use_websocket_with_options::<String, String, FromToStringCodec, _, _>(
            "ws://mock.test/",
            UseWebSocketOptions::default()
                .immediate(false)
                .reconnect_interval(40)
                .reconnect_limit(ReconnectLimit::Limited(10))
                .on_close(move |_| {
                    closes.fetch_add(1, Ordering::SeqCst);
                    if let Some(callback) = hook.lock().unwrap().as_ref() {
                        callback();
                    }
                }),
        )
    };

    {
        let ready_state = result.ready_state;
        let open = result.open.clone();
        let observed_closed = Arc::clone(&observed_closed);

        *hook.lock().unwrap() = Some(Box::new(move || {
            observed_closed.store(
                ready_state.get_untracked() == ConnectionReadyState::Closed,
                Ordering::SeqCst,
            );
            open();
        }));
    }

    (result.open)();
    mock_open(0);
    mock_server_close(0);
    TimeoutFuture::new(150).await;

    assert!(observed_closed.load(Ordering::SeqCst));
    assert_eq!(closes.load(Ordering::SeqCst), 1);
    assert_eq!(
        mock_count(),
        2,
        "opening a new socket from on_close must not be followed by a reconnect"
    );

    *hook.lock().unwrap() = None;
    (result.close)();
    TimeoutFuture::new(20).await;
    restore_mock();
}

#[wasm_bindgen_test]
async fn on_error_sees_closed_state_and_can_replace_socket() {
    let _ = any_spawner::Executor::init_wasm_bindgen();
    let owner = Owner::new();
    owner.set();
    install_mock("manual");

    let observed_closed = Arc::new(AtomicBool::new(false));
    let errors = Arc::new(AtomicU32::new(0));
    let hook: CallbackSlot = Arc::new(Mutex::new(None));

    let result = {
        let hook = Arc::clone(&hook);
        let errors = Arc::clone(&errors);

        use_websocket_with_options::<String, String, FromToStringCodec, _, _>(
            "ws://mock.test/",
            UseWebSocketOptions::default()
                .immediate(false)
                .reconnect_interval(40)
                .reconnect_limit(ReconnectLimit::Limited(10))
                .on_error(move |_| {
                    errors.fetch_add(1, Ordering::SeqCst);
                    if let Some(callback) = hook.lock().unwrap().as_ref() {
                        callback();
                    }
                }),
        )
    };

    {
        let ready_state = result.ready_state;
        let open = result.open.clone();
        let observed_closed = Arc::clone(&observed_closed);

        *hook.lock().unwrap() = Some(Box::new(move || {
            observed_closed.store(
                ready_state.get_untracked() == ConnectionReadyState::Closed,
                Ordering::SeqCst,
            );
            open();
        }));
    }

    (result.open)();
    mock_open(0);
    mock_server_error(0);
    TimeoutFuture::new(150).await;

    assert!(observed_closed.load(Ordering::SeqCst));
    assert_eq!(errors.load(Ordering::SeqCst), 1);
    assert_eq!(
        mock_count(),
        2,
        "opening a new socket from on_error must not be followed by a reconnect"
    );

    *hook.lock().unwrap() = None;
    (result.close)();
    TimeoutFuture::new(20).await;
    restore_mock();
}
