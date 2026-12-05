//! An example TypeType plugin: fake videos from videos.example.org, to replace with the service you want to add.

pub mod protocol;
pub mod service;

#[cfg(target_arch = "wasm32")]
mod exports {
    use crate::protocol::{Envelope, SearchPage, SearchRequest, UrlRequest, Video};
    use extism_pdk::{FnResult, Json, plugin_fn};
    use serde_json::Value;

    #[plugin_fn]
    pub fn info() -> FnResult<Json<Envelope<Value>>> {
        Ok(Json(Envelope::Ok(crate::manifest())))
    }

    #[plugin_fn]
    pub fn search(Json(req): Json<SearchRequest>) -> FnResult<Json<Envelope<SearchPage>>> {
        Ok(Json(crate::service::search(&req.query, &req.page).into()))
    }

    #[plugin_fn]
    pub fn video(Json(req): Json<UrlRequest>) -> FnResult<Json<Envelope<Video>>> {
        Ok(Json(crate::service::video(&req.url).into()))
    }
}

/// The manifest the server reads before it runs anything else.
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
