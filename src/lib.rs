//! Two example TypeType plugins in one crate: a video service with fake videos from videos.example.org (the default
//! build), and a plugin linked to accounts that shows what a user plays on a status page (`--features account`).
//! Keep the one you need and delete the other.

pub mod account;
pub mod protocol;
pub mod service;

#[cfg(target_arch = "wasm32")]
mod exports {
    use crate::protocol::Envelope;
    use extism_pdk::{FnResult, Json, plugin_fn};
    use serde_json::Value;

    #[plugin_fn]
    pub fn info() -> FnResult<Json<Envelope<Value>>> {
        Ok(Json(Envelope::Ok(crate::manifest())))
    }

    #[cfg(not(feature = "account"))]
    mod service {
        use crate::protocol::{Envelope, SearchPage, SearchRequest, UrlRequest, Video};
        use extism_pdk::{FnResult, Json, plugin_fn};

        #[plugin_fn]
        pub fn search(Json(req): Json<SearchRequest>) -> FnResult<Json<Envelope<SearchPage>>> {
            Ok(Json(crate::service::search(&req.query, &req.page).into()))
        }

        #[plugin_fn]
        pub fn video(Json(req): Json<UrlRequest>) -> FnResult<Json<Envelope<Video>>> {
            Ok(Json(crate::service::video(&req.url).into()))
        }
    }

    #[cfg(feature = "account")]
    mod account {
        use crate::protocol::{Envelope, FetchRequest, FetchResponse, PlaybackRequest, Report, UNAVAILABLE};
        use extism_pdk::{FnResult, Json, host_fn, plugin_fn};
        use serde_json::Value;

        #[host_fn]
        extern "ExtismHost" {
            fn tt_http_fetch(req: Json<FetchRequest>) -> Json<FetchResponse>;
        }

        /// The server calls `playback` for each user who turned the plugin on, one event at a time per user.
        #[plugin_fn]
        pub fn playback(Json(req): Json<PlaybackRequest>) -> FnResult<Json<Envelope<Value>>> {
            let done = crate::account::update(&req.account, &req.event).and_then(|fetch| {
                let Json(resp) = unsafe { tt_http_fetch(Json(fetch)) }
                    .map_err(|_| Report::new(UNAVAILABLE, "tt_http_fetch failed"))?;
                crate::account::outcome(&resp)
            });
            Ok(Json(done.map(|()| serde_json::json!({})).into()))
        }
    }
}

/// The manifest the server reads before it runs anything else.
#[cfg(not(feature = "account"))]
pub fn manifest() -> serde_json::Value {
    serde_json::json!({
        "id": "org.example.videos",
        "version": env!("CARGO_PKG_VERSION"),
        "api": 1,
        "name": "Example videos",
        "description": "Fake videos that show how a plugin answers TypeType.",
        "license": "MIT-0",
        "capabilities": ["search", "video"],
        "network": {"fetch": [], "media": [service::HOST], "urls": [service::HOST]},
        "tests": [
            {"function": "search", "input": {"query": "example"}, "nonEmpty": true}
        ]
    })
}

/// The manifest of the plugin linked to accounts: `account.settings` are the fields each user fills in.
#[cfg(feature = "account")]
pub fn manifest() -> serde_json::Value {
    serde_json::json!({
        "id": "org.example.status",
        "version": env!("CARGO_PKG_VERSION"),
        "api": 1,
        "name": "Example status",
        "description": "Shows what you play on a status page, as an example of a plugin linked to accounts.",
        "license": "MIT-0",
        "capabilities": ["playback"],
        "network": {"fetch": [account::HOST]},
        "account": {"settings": [
            {"key": account::TOKEN, "label": "Status token", "description": "The token your status page gives you.",
             "type": "secret"},
            {"key": account::SHOW_CHANNEL, "label": "Show the channel", "type": "bool", "default": true}
        ]}
    })
}
