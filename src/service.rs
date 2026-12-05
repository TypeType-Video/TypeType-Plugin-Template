//! The example service. Replace the fake catalog with calls to the site the plugin reads.

use crate::protocol::{BAD_INPUT, NOT_FOUND, Report, SearchPage, Streams, Video, VideoItem};

pub const HOST: &str = "videos.example.org";
const PAGE_SIZE: usize = 2;

fn catalog() -> Vec<VideoItem> {
    (1..=3)
        .map(|n| VideoItem {
            url: format!("https://{HOST}/watch/{n}"),
            title: format!("Example video {n}"),
            thumbnail_url: format!("https://{HOST}/thumbnails/{n}.jpg"),
            uploader_name: "Example channel".into(),
            uploader_url: format!("https://{HOST}/channel/example"),
            duration_seconds: 60 * n,
            view_count: 100 * n,
            ..Default::default()
        })
        .collect()
}

pub fn search(query: &str, page: &str) -> Result<SearchPage, Report> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Err(Report::new(BAD_INPUT, "empty query"));
    }
    let start = match page {
        "" => 0,
        p => p
            .parse::<usize>()
            .map_err(|_| Report::new(BAD_INPUT, format!("page {p:?}")))?,
    };
    let found: Vec<VideoItem> = catalog()
        .into_iter()
        .filter(|v| v.title.to_lowercase().contains(&query))
        .collect();
    let next = start + PAGE_SIZE;
    Ok(SearchPage {
        items: found.iter().skip(start).take(PAGE_SIZE).cloned().collect(),
        next_page: if next < found.len() {
            next.to_string()
        } else {
            String::new()
        },
    })
}

pub fn video(url: &str) -> Result<Video, Report> {
    let item = catalog()
        .into_iter()
        .find(|v| v.url == url)
        .ok_or_else(|| Report::new(NOT_FOUND, url.to_string()))?;
    let id = url.rsplit('/').next().unwrap_or_default();
    Ok(Video {
        description: format!("The description of {}.", item.title),
        streams: Streams {
            hls: format!("https://{HOST}/streams/{id}/master.m3u8"),
            ..Default::default()
        },
        item,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_pages_through_the_matches() {
        let first = search("Example", "").unwrap();
        assert_eq!(first.items.len(), 2);
        assert_eq!(first.next_page, "2");
        let last = search("example", &first.next_page).unwrap();
        assert_eq!(last.items[0].title, "Example video 3");
        assert!(last.next_page.is_empty());
    }

    #[test]
    fn search_reports_bad_input() {
        assert_eq!(search("  ", "").unwrap_err().code, BAD_INPUT);
        assert_eq!(search("example", "two").unwrap_err().code, BAD_INPUT);
    }

    #[test]
    fn video_returns_its_stream_or_not_found() {
        let v = video("https://videos.example.org/watch/2").unwrap();
        assert_eq!(v.item.title, "Example video 2");
        assert_eq!(v.streams.hls, "https://videos.example.org/streams/2/master.m3u8");
        assert_eq!(video("https://videos.example.org/watch/9").unwrap_err().code, NOT_FOUND);
    }

    #[test]
    fn manifest_declares_what_the_plugin_exports() {
        let m = crate::manifest();
        assert_eq!(m["capabilities"], serde_json::json!(["search", "video"]));
        assert_eq!(m["version"], env!("CARGO_PKG_VERSION"));
    }
}
