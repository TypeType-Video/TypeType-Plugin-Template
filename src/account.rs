//! The example plugin linked to accounts: it shows what the user plays on a status page at status.example.org, with
//! the token the user typed in their settings. Replace it with the site your plugin talks to.

use crate::protocol::{
    AccountRef, BAD_INPUT, BLOCKED, FetchRequest, FetchResponse, PAUSED, PlaybackEvent, Report, STOPPED, UNAVAILABLE,
};
use std::collections::BTreeMap;

pub const HOST: &str = "status.example.org";
pub const TOKEN: &str = "token";
pub const SHOW_CHANNEL: &str = "show_channel";

/// The status line for an event, or `None` to clear the status.
pub fn status(acct: &AccountRef, ev: &PlaybackEvent) -> Option<String> {
    if ev.state == STOPPED || ev.title.is_empty() {
        return None;
    }
    let mut line = ev.title.clone();
    if acct.settings.get(SHOW_CHANNEL).is_none_or(|v| v == "true") && !ev.channel_name.is_empty() {
        line = format!("{line} - {}", ev.channel_name);
    }
    if ev.state == PAUSED {
        line.push_str(" (paused)");
    }
    Some(line)
}

/// The request that sets or clears the status. The token goes in a header and nowhere else.
pub fn update(acct: &AccountRef, ev: &PlaybackEvent) -> Result<FetchRequest, Report> {
    let token = acct
        .secrets
        .get(TOKEN)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| Report::new(BAD_INPUT, "no token in the account settings"))?;
    Ok(FetchRequest {
        method: "PUT".into(),
        url: format!("https://{HOST}/api/status"),
        headers: BTreeMap::from([
            ("Authorization".into(), format!("Bearer {token}")),
            ("Content-Type".into(), "application/json".into()),
        ]),
        body: serde_json::json!({ "text": status(acct, ev) }).to_string(),
        ..Default::default()
    })
}

/// Maps the answer of the status page. The detail names the status, never the request, which holds the token.
pub fn outcome(resp: &FetchResponse) -> Result<(), Report> {
    if let Some(err) = &resp.error {
        return Err(Report::new(UNAVAILABLE, format!("status page: {}", err.code)));
    }
    match resp.status {
        200..=299 => Ok(()),
        401 | 403 => Err(Report::new(
            BLOCKED,
            format!("status page refused the token: {}", resp.status),
        )),
        s => Err(Report::new(UNAVAILABLE, format!("status page answered {s}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{HostError, PLAYING};

    fn account(show_channel: Option<&str>) -> AccountRef {
        let mut acct = AccountRef {
            id: "opaque".into(),
            ..Default::default()
        };
        acct.secrets.insert(TOKEN.into(), "user-token".into());
        if let Some(v) = show_channel {
            acct.settings.insert(SHOW_CHANNEL.into(), v.into());
        }
        acct
    }

    fn event(state: &str) -> PlaybackEvent {
        PlaybackEvent {
            state: state.into(),
            title: "A video".into(),
            channel_name: "A channel".into(),
            ..Default::default()
        }
    }

    #[test]
    fn status_follows_the_state_and_the_settings() {
        assert_eq!(
            status(&account(None), &event(PLAYING)).as_deref(),
            Some("A video - A channel")
        );
        assert_eq!(
            status(&account(Some("false")), &event(PLAYING)).as_deref(),
            Some("A video")
        );
        assert_eq!(
            status(&account(None), &event(PAUSED)).as_deref(),
            Some("A video - A channel (paused)")
        );
        assert_eq!(status(&account(None), &event(STOPPED)), None);
    }

    #[test]
    fn the_token_only_goes_in_the_header() {
        let req = update(&account(None), &event(PLAYING)).unwrap();
        assert_eq!(req.headers["Authorization"], "Bearer user-token");
        assert!(!req.url.contains("user-token") && !req.body.contains("user-token"));
        let cleared = update(&account(None), &event(STOPPED)).unwrap();
        assert_eq!(cleared.body, r#"{"text":null}"#);
        let err = update(&AccountRef::default(), &event(PLAYING)).unwrap_err();
        assert_eq!(err.code, BAD_INPUT);
    }

    #[test]
    fn answers_map_to_reports() {
        let answer = |status| FetchResponse {
            status,
            ..Default::default()
        };
        assert!(outcome(&answer(204)).is_ok());
        assert_eq!(outcome(&answer(401)).unwrap_err().code, BLOCKED);
        assert_eq!(outcome(&answer(503)).unwrap_err().code, UNAVAILABLE);
        let failed = FetchResponse {
            error: Some(HostError {
                code: "timeout".into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert_eq!(outcome(&failed).unwrap_err().code, UNAVAILABLE);
    }
}
