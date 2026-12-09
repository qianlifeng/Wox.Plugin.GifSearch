use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};
use wox_plugin::{
    export_wox_plugin, Context, CopyParams, GridLayout, HttpFetchErrorCode, HttpFetchOption,
    InitParams, LogLevel, PluginResult, Query, QueryLayout, QueryResponse, QueryResult,
    QueryResultRestore, QueryResultTail, ReadCacheOption, RefreshQueryParam,
    RestoreQueryResultRequest, SetSettingOption, ShowToastMsgOption, WoxApi, WoxImage, WoxPlugin,
    WoxPreview, WoxPreviewTag, WriteCacheOption,
};

const COPY_FILE_ICON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="var(--wox-theme-icon-color)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2" ry="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>"#;
const COPY_LINK_ICON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="var(--wox-theme-icon-color)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/></svg>"#;
const FAV_ADD_ICON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="var(--wox-theme-icon-color)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>"#;
const FAV_REMOVE_ICON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="var(--wox-theme-icon-color)" stroke="var(--wox-theme-icon-color)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>"#;

// Authored colored row icons carried over from the original plugin.
const FAV_ROW_ICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><rect width="48" height="48" rx="12" fill="#f59e0b"/><path d="M24 12l3.4 8.8H37l-7.3 5.4 2.8 8.8L24 29.4l-8.5 5.6 2.8-8.8L11 20.8h9.6z" fill="#fef3c7"/></svg>"##;
const WARN_ROW_ICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><rect width="48" height="48" rx="12" fill="#f59e0b"/><path d="M24 12l14 24H10z" fill="#fde68a"/><path d="M24 22v8" stroke="#92400e" stroke-width="2.8" stroke-linecap="round"/><circle cx="24" cy="33.2" r="1.6" fill="#92400e"/></svg>"##;
const GIPHY_ROW_ICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><rect width="48" height="48" rx="12" fill="#111827"/><rect x="8" y="10" width="6" height="28" fill="#22c55e"/><rect x="16" y="10" width="6" height="28" fill="#38bdf8"/><rect x="24" y="10" width="6" height="28" fill="#a855f7"/><rect x="32" y="10" width="8" height="28" fill="#f59e0b"/></svg>"##;
const FINER_ROW_ICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><rect width="48" height="48" rx="12" fill="#0f766e"/><rect x="10" y="14" width="28" height="20" rx="3" fill="#ccfbf1"/><rect x="12" y="16" width="3" height="3" rx=".6" fill="#14b8a6"/><rect x="12" y="22" width="3" height="3" rx=".6" fill="#0d9488"/><rect x="12" y="28" width="3" height="3" rx=".6" fill="#14b8a6"/><polygon points="21,18 21,30 32,24" fill="#f43f5e"/></svg>"##;

const USER_AGENT: &str = "Wox.Plugin.GifSearch/3.0";
const CACHE_TTL_SECONDS: u64 = 90;
const CACHE_SCHEMA: i64 = 2;
const MAX_FAVORITES: usize = 80;
const FAVORITES_SETTING_KEY: &str = "favorites";
const MAX_RESULTS: usize = 50;
const GROUP_SEARCH: i64 = 10;
const GROUP_FAV: i64 = 100;
const GIPHY_DEMO_KEY: &str = "sXpGFDGZs0Dv1mmNFvYaGUvYwKX0PWIh";
const FINER_MEDIA: &str = "https://media.thefinergifs.club/";
const REMOTE_SOURCES: [&str; 3] = ["giphy", "clips", "finer"];

const ACTION_COPY_FILE: &str = "gif-copy-file";
const ACTION_COPY_URL: &str = "copy-to-clipboard";
const ACTION_TOGGLE_FAV: &str = "gif-toggle-fav";

/// A GIF entry. Every field is a string so favorites stay compatible with the legacy JSON format.
#[derive(Debug, Clone, Default, PartialEq)]
struct GifItem {
    id: String,
    title: String,
    source: String,
    url: String,
    gif_url: String,
    download_url: String,
    preview: String,
    download_name: String,
    width: String,
    height: String,
    size: String,
}

impl GifItem {
    /// Stable identity used for favorites and de-duplication.
    fn key(&self) -> String {
        format!("{}:{}", self.source, self.id)
    }

    fn to_map(&self) -> HashMap<String, String> {
        HashMap::from([
            ("id".to_string(), self.id.clone()),
            ("title".to_string(), self.title.clone()),
            ("source".to_string(), self.source.clone()),
            ("url".to_string(), self.url.clone()),
            ("gif_url".to_string(), self.gif_url.clone()),
            ("download_url".to_string(), self.download_url.clone()),
            ("preview".to_string(), self.preview.clone()),
            ("download_name".to_string(), self.download_name.clone()),
            ("width".to_string(), self.width.clone()),
            ("height".to_string(), self.height.clone()),
            ("size".to_string(), self.size.clone()),
        ])
    }

    fn from_map(map: &HashMap<String, String>) -> Self {
        let get = |k: &str| map.get(k).cloned().unwrap_or_default();
        Self {
            id: get("id"),
            title: get("title"),
            source: get("source"),
            url: get("url"),
            gif_url: get("gif_url"),
            download_url: get("download_url"),
            preview: get("preview"),
            download_name: get("download_name"),
            width: get("width"),
            height: get("height"),
            size: get("size"),
        }
    }

    fn to_json(&self) -> Value {
        let mut obj = serde_json::Map::new();
        for (k, v) in self.to_map() {
            obj.insert(k, Value::String(v));
        }
        Value::Object(obj)
    }

    fn from_json(value: &Value) -> Option<Self> {
        let obj = value.as_object()?;
        let map: HashMap<String, String> = obj
            .iter()
            .map(|(k, v)| {
                let s = match v {
                    Value::String(s) => s.clone(),
                    Value::Null => String::new(),
                    other => other.to_string(),
                };
                (k.clone(), s)
            })
            .collect();
        Some(Self::from_map(&map))
    }
}

/// Translated labels needed while building results.
struct Labels {
    giphy: String,
    clips: String,
    finer: String,
    size: String,
}

impl Labels {
    fn source(&self, source: &str) -> String {
        match source {
            "giphy" => self.giphy.clone(),
            "clips" => self.clips.clone(),
            "finer" => self.finer.clone(),
            other => other.to_string(),
        }
    }
}

fn translate_or(ctx: &Context, api: &WoxApi, key: &str, fallback: &str) -> String {
    let v = api.get_translation(ctx, key);
    if v.is_empty() || v == key {
        fallback.to_string()
    } else {
        v
    }
}

fn load_labels(ctx: &Context, api: &WoxApi) -> Labels {
    Labels {
        giphy: translate_or(ctx, api, "source.giphy", "GIPHY GIFs"),
        clips: translate_or(ctx, api, "source.clips", "GIPHY Clips"),
        finer: translate_or(ctx, api, "source.finer", "Finer Gifs Club"),
        size: translate_or(ctx, api, "label.size", "Size"),
    }
}

/// Mirrors the original plugin: GIPHY lang follows the UI language, detected via plugin_name.
fn giphy_lang(plugin_name: &str) -> &'static str {
    if plugin_name == "GIF 搜索" {
        "zh-CN"
    } else {
        "en"
    }
}

fn row_icon(source: &str) -> WoxImage {
    match source {
        "giphy" | "clips" => WoxImage::svg(GIPHY_ROW_ICON_SVG),
        "finer" => WoxImage::svg(FINER_ROW_ICON_SVG),
        "fav" => WoxImage::svg(FAV_ROW_ICON_SVG),
        _ => WoxImage::relative_path("images/app.png"),
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Lowercase slug used for download file names.
fn slugify(title: &str) -> String {
    let lowered = title.trim().to_lowercase();
    let kept: String = lowered
        .chars()
        .filter(|c| is_word_char(*c) || c.is_whitespace() || *c == '-')
        .collect();
    let mut out = String::new();
    let mut pending_sep = false;
    for c in kept.chars() {
        if c.is_whitespace() || c == '_' || c == '-' {
            pending_sep = true;
        } else {
            if pending_sep && !out.is_empty() {
                out.push('-');
            }
            pending_sep = false;
            out.push(c);
        }
    }
    if out.is_empty() {
        "gif".to_string()
    } else {
        out
    }
}

/// Drops the query string and fragment so links stay clean.
fn strip_query(url: &str) -> String {
    match url.find(['?', '#']) {
        Some(i) => url[..i].to_string(),
        None => url.to_string(),
    }
}

fn clean_text(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn as_int(value: &Value) -> i64 {
    match value {
        Value::Number(n) => n.as_f64().map(|f| f as i64).unwrap_or(0),
        Value::String(s) => s.trim().parse::<f64>().map(|f| f as i64).unwrap_or(0),
        _ => 0,
    }
}

fn str_of(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(s)) => s.clone(),
        _ => String::new(),
    }
}

fn format_bytes(size: i64) -> String {
    if size <= 0 {
        String::new()
    } else if size < 1024 {
        format!("{size} B")
    } else if size < 1024 * 1024 {
        format!("{:.1} KB", size as f64 / 1024.0)
    } else {
        format!("{:.1} MB", size as f64 / (1024.0 * 1024.0))
    }
}

/// Form-style URL encoding (space becomes `+`).
fn url_encode(input: &str) -> String {
    let mut out = String::new();
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn build_query_string(params: &[(&str, String)]) -> String {
    params
        .iter()
        .map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v)))
        .collect::<Vec<_>>()
        .join("&")
}

fn sanitize_key(raw: &str, max: usize) -> String {
    raw.chars()
        .map(|c| if is_word_char(c) || c == '.' || c == '-' { c } else { '_' })
        .take(max)
        .collect()
}

fn is_mp4_url(url: &str) -> bool {
    let lower = url.to_lowercase();
    lower
        .match_indices(".mp4")
        .any(|(i, m)| matches!(lower[i + m.len()..].chars().next(), None | Some('?')))
}

/// Parses the favorites setting; tolerant of invalid JSON and non-object entries.
fn parse_favorites(raw: &str) -> Vec<GifItem> {
    if raw.trim().is_empty() {
        return Vec::new();
    }
    match serde_json::from_str::<Value>(raw) {
        Ok(Value::Array(items)) => items.iter().filter_map(GifItem::from_json).collect(),
        _ => Vec::new(),
    }
}

fn serialize_favorites(items: &[GifItem]) -> String {
    Value::Array(items.iter().map(GifItem::to_json).collect()).to_string()
}

fn upsert_front(items: &[GifItem], item: &GifItem, limit: usize) -> Vec<GifItem> {
    let key = item.key();
    let mut next: Vec<GifItem> = items.iter().filter(|i| i.key() != key).cloned().collect();
    next.insert(0, item.clone());
    next.truncate(limit);
    next
}

/// Returns the favorites list after toggling `item`, and whether it is now a favorite.
fn toggle_favorite(items: &[GifItem], item: &GifItem) -> (Vec<GifItem>, bool) {
    let key = item.key();
    if items.iter().any(|i| i.key() == key) {
        (items.iter().filter(|i| i.key() != key).cloned().collect(), false)
    } else {
        (upsert_front(items, item, MAX_FAVORITES), true)
    }
}

fn filter_local(items: &[GifItem], keyword: &str) -> Vec<GifItem> {
    let needle = keyword.trim().to_lowercase();
    if needle.is_empty() {
        return items.to_vec();
    }
    items
        .iter()
        .filter(|i| {
            format!("{} {} {}", i.title, i.source, i.url)
                .to_lowercase()
                .contains(&needle)
        })
        .cloned()
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn gif_item(
    gif_id: &str,
    title: &str,
    source: &str,
    url: &str,
    gif_url: &str,
    download_url: &str,
    preview: &str,
    width: i64,
    height: i64,
    size: i64,
) -> GifItem {
    let title = {
        let t = clean_text(title);
        if t.is_empty() {
            "GIF".to_string()
        } else {
            t
        }
    };
    let gif_url = if gif_url.is_empty() { download_url } else { gif_url }.to_string();
    let download_url = if download_url.is_empty() { gif_url.clone() } else { download_url.to_string() };
    let preview = if preview.is_empty() { gif_url.clone() } else { preview.to_string() };
    let ext = if is_mp4_url(&download_url) { ".mp4" } else { ".gif" };
    let nonzero = |v: i64| if v == 0 { String::new() } else { v.to_string() };
    GifItem {
        id: gif_id.to_string(),
        download_name: format!("{}{ext}", slugify(&title)),
        title,
        source: source.to_string(),
        url: url.to_string(),
        gif_url,
        download_url,
        preview,
        width: nonzero(width),
        height: nonzero(height),
        size: nonzero(size),
    }
}

fn pick_giphy_image<'a>(images: &'a Value, names: &[&str]) -> Option<&'a Value> {
    names.iter().find_map(|name| {
        let v = images.get(*name)?;
        let has = |k: &str| matches!(v.get(k), Some(Value::String(s)) if !s.is_empty());
        if v.is_object() && (has("url") || has("mp4")) {
            Some(v)
        } else {
            None
        }
    })
}

fn map_giphy(raw: &Value, source: &str) -> Option<GifItem> {
    let gif_id = match raw.get("id") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    };
    if gif_id.is_empty() {
        return None;
    }
    let empty = Value::Null;
    let images = raw.get("images").unwrap_or(&empty);
    let original = pick_giphy_image(images, &["original", "downsized", "fixed_height"]);
    let preview = pick_giphy_image(
        images,
        &["fixed_height_small", "preview_gif", "downsized_small", "original"],
    );
    let assets = raw.get("video").and_then(|v| v.get("assets"));
    let mut download_url = String::new();
    if let Some(assets) = assets {
        for quality in ["720p", "360p", "1080p", "480p"] {
            let url = str_of(assets.get(quality).and_then(|a| a.get("url")));
            if !url.is_empty() {
                download_url = url;
                break;
            }
        }
    }
    let original_url = original.map(|o| str_of(o.get("url"))).unwrap_or_default();
    let gif_url = if !original_url.is_empty() { original_url } else { download_url.clone() };
    if download_url.is_empty() {
        download_url = gif_url.clone();
    }
    let title = [str_of(raw.get("title")), str_of(raw.get("slug"))]
        .into_iter()
        .find(|s| !s.is_empty())
        .unwrap_or_else(|| gif_id.clone());
    let page_url = [str_of(raw.get("url")), str_of(raw.get("bitly_url"))]
        .into_iter()
        .find(|s| !s.is_empty())
        .unwrap_or_default();
    let preview_url = preview.map(|p| str_of(p.get("url"))).unwrap_or_default();
    let preview_url = if preview_url.is_empty() { gif_url.clone() } else { preview_url };
    let num = |k: &str| original.and_then(|o| o.get(k)).map(as_int).unwrap_or(0);
    Some(gif_item(
        &gif_id,
        &title,
        source,
        &page_url,
        &gif_url,
        &download_url,
        &preview_url,
        num("width"),
        num("height"),
        num("size"),
    ))
}

fn map_finer(raw: &Value) -> Option<GifItem> {
    let fields = raw.get("fields").unwrap_or(&Value::Null).clone();
    let pick = |v: Option<&Value>| match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    };
    let file_id = [pick(fields.get("fileid")), pick(raw.get("id"))]
        .into_iter()
        .find(|s| !s.is_empty())
        .unwrap_or_default();
    if file_id.is_empty() {
        return None;
    }
    let title = [pick(fields.get("text")), pick(fields.get("name"))]
        .into_iter()
        .find(|s| !s.is_empty())
        .unwrap_or_else(|| file_id.clone());
    let gif_url = format!("{FINER_MEDIA}{file_id}.gif");
    Some(gif_item(
        &file_id, &title, "finer", &gif_url, &gif_url, &gif_url, &gif_url, 0, 0, 0,
    ))
}

fn parse_giphy_items(body: &Value, source: &str) -> Vec<GifItem> {
    body.get("data")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(|r| map_giphy(r, source)).collect())
        .unwrap_or_default()
}

fn parse_finer_items(body: &Value) -> Vec<GifItem> {
    body.get("results")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(map_finer).collect())
        .unwrap_or_default()
}

fn giphy_url(source: &str, query: &str, limit: usize, lang: &str) -> String {
    let kind = if source == "clips" { "clips" } else { "gifs" };
    let endpoint = if query.is_empty() { "trending" } else { "search" };
    let mut params = vec![
        ("api_key", GIPHY_DEMO_KEY.to_string()),
        ("limit", limit.to_string()),
        ("rating", "g".to_string()),
        ("lang", lang.to_string()),
    ];
    if !query.is_empty() {
        params.push(("q", query.to_string()));
    }
    format!("https://api.giphy.com/v1/{kind}/{endpoint}?{}", build_query_string(&params))
}

fn finer_url(query: &str, limit: usize) -> String {
    let params = [
        ("q", query.to_string()),
        ("q.parser", "simple".to_string()),
        ("sort", "_score desc".to_string()),
        ("size", limit.to_string()),
    ];
    format!("https://api.thefinergifs.club/search?{}", build_query_string(&params))
}

fn search_cache_key(source: &str, query: &str, limit: usize) -> String {
    let safe = sanitize_key(&format!("{source}-{}-{limit}", query.to_lowercase()), 80);
    format!("search_{}", if safe.is_empty() { "q".to_string() } else { safe })
}

fn encode_cache(items: &[GifItem], fetched_at: u64) -> String {
    json!({
        "schema": CACHE_SCHEMA,
        "fetched_at": fetched_at,
        "items": items.iter().map(GifItem::to_json).collect::<Vec<_>>(),
    })
    .to_string()
}

/// Returns cached items only when the schema matches and the entry is younger than the TTL.
fn decode_cache(data: &str, now: u64) -> Option<Vec<GifItem>> {
    let value: Value = serde_json::from_str(data).ok()?;
    if value.get("schema")?.as_i64()? != CACHE_SCHEMA {
        return None;
    }
    let fetched_at = value.get("fetched_at")?.as_u64()?;
    if now.saturating_sub(fetched_at) > CACHE_TTL_SECONDS {
        return None;
    }
    let items = value.get("items")?.as_array()?;
    Some(items.iter().filter_map(GifItem::from_json).collect())
}

/// Splits the query into (is_favorites, keyword), honoring the `fav` command or leading alias.
fn normalize_query(command: &str, search: &str) -> (bool, String) {
    let is_alias = |s: &str| matches!(s.to_lowercase().as_str(), "fav" | "favorite" | "favorites");
    let mut fav = is_alias(command.trim());
    let mut search = search.trim().to_string();
    if !fav && !search.is_empty() {
        let mut parts = search.splitn(2, char::is_whitespace);
        let first = parts.next().unwrap_or("");
        if is_alias(first) {
            fav = true;
            search = parts.next().unwrap_or("").trim_start().to_string();
        }
    }
    (fav, search)
}

fn normalize_source(raw: &str) -> String {
    let s = raw.trim().to_lowercase();
    if REMOTE_SOURCES.contains(&s.as_str()) {
        s
    } else {
        "giphy".to_string()
    }
}

/// Subtitle parts: source label, WxH and size.
fn subtitle_parts(item: &GifItem, labels: &Labels) -> Vec<String> {
    let source = if REMOTE_SOURCES.contains(&item.source.as_str()) {
        labels.source(&item.source)
    } else {
        item.source.clone()
    };
    let mut parts = vec![source];
    if !item.width.is_empty() && !item.height.is_empty() {
        parts.push(format!("{}×{}", item.width, item.height));
    }
    let size = format_bytes(item.size.parse::<f64>().map(|f| f as i64).unwrap_or(0));
    if !size.is_empty() {
        parts.push(size);
    }
    parts
}

fn item_preview(item: &GifItem, labels: &Labels) -> WoxPreview {
    let title = if item.title.is_empty() { "GIF" } else { &item.title };
    let gif_url = strip_query(if item.gif_url.is_empty() { &item.download_url } else { &item.gif_url });
    let source = labels.source(if item.source.is_empty() { "giphy" } else { &item.source });
    let preview_url = if gif_url.is_empty() { item.preview.clone() } else { gif_url.clone() };
    let mut tags = vec![WoxPreviewTag {
        label: source,
        ..Default::default()
    }];
    if !item.width.is_empty() && !item.height.is_empty() {
        tags.push(WoxPreviewTag {
            label: format!("{}×{}", item.width, item.height),
            tooltip: labels.size.clone(),
        });
    }
    let size = format_bytes(item.size.parse::<f64>().map(|f| f as i64).unwrap_or(0));
    if !size.is_empty() {
        tags.push(WoxPreviewTag {
            label: size,
            ..Default::default()
        });
    }
    if preview_url.starts_with("http") {
        return WoxPreview::image(WoxImage::url(preview_url)).with_tags(tags);
    }
    let tag_line = tags.iter().map(|t| t.label.clone()).collect::<Vec<_>>().join(" · ");
    WoxPreview::markdown(format!("![{title}]({gif_url})\n\n**{title}**\n\n{tag_line}")).with_tags(tags)
}

fn item_icon(item: &GifItem) -> WoxImage {
    let preview = if item.preview.is_empty() { &item.gif_url } else { &item.preview };
    if preview.starts_with("http") {
        WoxImage::url(preview.clone())
    } else {
        row_icon(&item.source)
    }
}

/// Context shared by all rows of a single response.
struct RowBuilder<'a> {
    ctx: &'a Context,
    api: &'a WoxApi,
    labels: &'a Labels,
    fav_keys: HashSet<String>,
    copy_url_hotkey: &'static str,
}

impl RowBuilder<'_> {
    fn gif_actions(&self, item: &GifItem) -> Vec<wox_plugin::QueryResultAction> {
        let favorited = self.fav_keys.contains(&item.key());

        let copy_item = item.clone();
        let copy_file = self
            .api
            .action_with_id(self.ctx, ACTION_COPY_FILE, "i18n:action.copy_file", move |c, api, _| {
                copy_gif_file(c, api, &copy_item);
            })
            .with_icon(WoxImage::svg(COPY_FILE_ICON_SVG))
            .with_default(true);

        let link = strip_query(&item.gif_url);
        let copy_url = self
            .api
            .action_with_id(self.ctx, ACTION_COPY_URL, "i18n:action.copy_url", move |c, api, _| {
                if !link.is_empty() {
                    api.copy(c, CopyParams::text(&link));
                }
            })
            .with_icon(WoxImage::svg(COPY_LINK_ICON_SVG))
            .with_hotkey(self.copy_url_hotkey);

        let fav_item = item.clone();
        let (fav_name, fav_icon) = if favorited {
            ("i18n:action.fav_remove", FAV_REMOVE_ICON_SVG)
        } else {
            ("i18n:action.fav_add", FAV_ADD_ICON_SVG)
        };
        let toggle = self
            .api
            .action_with_id(self.ctx, ACTION_TOGGLE_FAV, fav_name, move |c, api, _| {
                // Reload from settings so concurrent edits are not overwritten by stale state.
                let current = parse_favorites(&api.get_setting(c, FAVORITES_SETTING_KEY));
                let (next, _) = toggle_favorite(&current, &fav_item);
                let res = api.set_setting(
                    c,
                    SetSettingOption::new(FAVORITES_SETTING_KEY, serialize_favorites(&next)),
                );
                if !res.success {
                    api.log(c, LogLevel::Error, format!("save favorites failed: {}", res.err_msg));
                }
                api.refresh_query(c, RefreshQueryParam::default().preserve_selected_index(true));
            })
            .with_icon(WoxImage::svg(fav_icon))
            .with_prevent_hide(true);

        vec![copy_file, copy_url, toggle]
    }

    fn gif_result(
        &self,
        item: &GifItem,
        rank: i64,
        searching: bool,
        group: Option<(String, i64)>,
    ) -> QueryResult {
        let parts = subtitle_parts(item, self.labels);
        let mut tails = vec![QueryResultTail::text(parts[0].clone())];
        if parts.len() > 1 && !item.width.is_empty() && !item.height.is_empty() {
            tails.push(QueryResultTail::text(format!("{}×{}", item.width, item.height)));
        }
        let title = if item.title.is_empty() { "GIF" } else { &item.title };
        let mut result = QueryResult::new(title)
            .with_subtitle(parts.join(" · "))
            .with_icon(item_icon(item))
            .with_preview(item_preview(item, self.labels))
            .with_score(if searching { 220 } else { 300 - rank })
            .with_tails(tails)
            .with_actions(self.gif_actions(item))
            .with_identity_key(format!("gifsearch:{}", item.key()))
            .with_restore(QueryResultRestore::new().with_data(item.to_map()));
        if let Some((name, score)) = group {
            result = result.with_group(name, score);
        }
        result
    }

    fn favorite_group(&self, items: &[GifItem]) -> Vec<QueryResult> {
        items
            .iter()
            .enumerate()
            .map(|(i, item)| self.gif_result(item, i as i64, false, Some(("i18n:source.fav".into(), GROUP_FAV))))
            .collect()
    }
}

fn info_row(title: &str, subtitle: &str, icon: WoxImage, score: i64) -> QueryResult {
    QueryResult::new(title)
        .with_subtitle(subtitle)
        .with_icon(icon)
        .with_score(score)
}

/// Downloads the GIF into Wox's cache and puts the image on the clipboard.
fn copy_gif_file(ctx: &Context, api: &WoxApi, item: &GifItem) {
    let url = if item.download_url.is_empty() { &item.gif_url } else { &item.download_url };
    let ext = if is_mp4_url(url) { "mp4" } else { "gif" };
    let cache_key = format!("gif_{}.{ext}", sanitize_key(&item.key(), 80));
    let res = api.http_fetch(
        ctx,
        HttpFetchOption::new(url.clone())
            .header("User-Agent", USER_AGENT)
            .save_to_cache(true)
            .cache_key(cache_key)
            .timeout_ms(15_000),
    );
    if res.success && !res.cached_file_path.is_empty() {
        api.copy(ctx, CopyParams::image(WoxImage::absolute_path(res.cached_file_path)));
        return;
    }
    let message = format!("copy GIF file failed: {}", fetch_error_text(&res));
    api.log(ctx, LogLevel::Error, message.clone());
    let _ = api.show_toast_msg(ctx, ShowToastMsgOption::new(message));
}

fn fetch_error_text(res: &wox_plugin::HttpFetchResult) -> String {
    if res.err_code == HttpFetchErrorCode::PermissionDenied {
        return format!("network permission denied: {}", res.blocked_host);
    }
    if !res.err_msg.is_empty() {
        return res.err_msg.clone();
    }
    if res.status_code != 0 && !(200..300).contains(&res.status_code) {
        return format!("HTTP {}", res.status_code);
    }
    "network error".to_string()
}

/// GETs JSON with one retry on network errors and 5xx responses (4xx fails immediately).
fn http_get_json(ctx: &Context, api: &WoxApi, url: &str) -> Result<Value, String> {
    let mut last_error = String::from("empty response");
    for _ in 0..2 {
        let res = api.http_fetch(
            ctx,
            HttpFetchOption::new(url)
                .header("User-Agent", USER_AGENT)
                .header("Accept", "application/json")
                .timeout_ms(8_000),
        );
        if res.success && (200..300).contains(&res.status_code) {
            return serde_json::from_str(&res.body).map_err(|e| format!("Invalid JSON response: {e}"));
        }
        last_error = fetch_error_text(&res);
        if res.success && res.status_code < 500 {
            break;
        }
        if res.err_code == HttpFetchErrorCode::PermissionDenied {
            break;
        }
    }
    Err(last_error)
}

/// Fetches a source with a short-lived plugin cache; returns items or an error message.
fn fetch_source(ctx: &Context, api: &WoxApi, source: &str, query: &str, lang: &str) -> Result<Vec<GifItem>, String> {
    let key = search_cache_key(source, query, MAX_RESULTS);
    let cached = api.read_cache(ctx, ReadCacheOption::new(key.clone()));
    if cached.success && cached.found {
        if let Some(items) = decode_cache(&cached.data, now_secs()) {
            return Ok(items);
        }
    }
    let items = match source {
        "giphy" | "clips" => {
            let body = http_get_json(ctx, api, &giphy_url(source, query, MAX_RESULTS, lang))?;
            parse_giphy_items(&body, source)
        }
        "finer" => {
            if query.is_empty() {
                Vec::new()
            } else {
                let body = http_get_json(ctx, api, &finer_url(query, MAX_RESULTS))?;
                parse_finer_items(&body)
            }
        }
        _ => Vec::new(),
    };
    if !items.is_empty() {
        api.write_cache(ctx, WriteCacheOption::new(key, encode_cache(&items, now_secs())));
    }
    Ok(items)
}

fn grid_layout() -> QueryLayout {
    QueryLayout::default().grid(GridLayout::new(6, 1.0).show_title(true).item_padding(8).item_margin(6))
}

#[derive(Default)]
pub struct GifSearchPlugin {
    platform: String,
}

impl GifSearchPlugin {
    fn copy_url_hotkey(&self) -> &'static str {
        if self.platform == "darwin" || self.platform == "macos" {
            "cmd+enter"
        } else {
            "ctrl+enter"
        }
    }

    fn favorite_results(&self, rb: &RowBuilder, favorites: &[GifItem], keyword: &str) -> Vec<QueryResult> {
        let items = filter_local(favorites, keyword);
        if items.is_empty() {
            return vec![info_row("i18n:hint.fav_empty", "i18n:hint.search", row_icon("fav"), 50)
                .with_group("i18n:source.fav", GROUP_FAV)];
        }
        let group = || Some(("i18n:source.fav".to_string(), GROUP_FAV));
        items
            .iter()
            .enumerate()
            .map(|(i, item)| rb.gif_result(item, i as i64, !keyword.is_empty(), group()))
            .collect()
    }

    fn remote_results(
        &self,
        ctx: &Context,
        api: &WoxApi,
        rb: &RowBuilder,
        favorites: &[GifItem],
        source: &str,
        keyword: &str,
        lang: &str,
    ) -> Vec<QueryResult> {
        let mut results = Vec::new();
        let fav_matches = filter_local(favorites, keyword);
        let fav_keys: HashSet<String> = fav_matches.iter().map(GifItem::key).collect();
        let search_group = format!("i18n:source.{source}");

        if source == "finer" && keyword.is_empty() {
            results.push(
                info_row("i18n:hint.finer_empty", "i18n:hint.search", row_icon("finer"), 120)
                    .with_group(search_group, GROUP_SEARCH),
            );
            results.extend(rb.favorite_group(&fav_matches));
            return results;
        }

        let items = match fetch_source(ctx, api, source, keyword, lang) {
            Ok(items) => items,
            Err(err) => {
                api.log(ctx, LogLevel::Error, format!("load GIFs failed: {err}"));
                results.extend(rb.favorite_group(&fav_matches));
                results.push(info_row("i18n:hint.fetch", &err, WoxImage::svg(WARN_ROW_ICON_SVG), 100));
                return results;
            }
        };
        if !keyword.is_empty() && items.is_empty() && fav_matches.is_empty() {
            return vec![info_row("i18n:hint.none", keyword, WoxImage::svg(WARN_ROW_ICON_SVG), 10)];
        }

        results.extend(rb.favorite_group(&fav_matches));
        for (i, item) in items.iter().enumerate() {
            if fav_keys.contains(&item.key()) {
                continue;
            }
            results.push(rb.gif_result(
                item,
                i as i64,
                !keyword.is_empty(),
                Some((search_group.clone(), GROUP_SEARCH)),
            ));
        }
        results
    }
}

impl WoxPlugin for GifSearchPlugin {
    fn init(&mut self, ctx: &Context, api: &WoxApi, params: InitParams) -> PluginResult<()> {
        self.platform = params.platform.to_lowercase();
        api.log(ctx, LogLevel::Info, "Gif Search plugin initialized");
        Ok(())
    }

    fn query(&mut self, ctx: &Context, api: &WoxApi, query: Query) -> PluginResult<QueryResponse> {
        // Settings are read per query, so favorites and default source changes apply immediately.
        let default_source = normalize_source(&api.get_setting(ctx, "default_source"));
        let favorites = parse_favorites(&api.get_setting(ctx, FAVORITES_SETTING_KEY));
        let lang = giphy_lang(&api.get_translation(ctx, "plugin_name"));
        let labels = load_labels(ctx, api);
        let rb = RowBuilder {
            ctx,
            api,
            labels: &labels,
            fav_keys: favorites.iter().map(GifItem::key).collect(),
            copy_url_hotkey: self.copy_url_hotkey(),
        };

        let (is_fav, keyword) = normalize_query(&query.command, &query.search);
        let results = if is_fav || keyword.is_empty() {
            self.favorite_results(&rb, &favorites, &keyword)
        } else {
            self.remote_results(ctx, api, &rb, &favorites, &default_source, &keyword, lang)
        };
        Ok(QueryResponse::from_results(results).with_layout(grid_layout()))
    }

    fn restore_query_result(
        &mut self,
        ctx: &Context,
        api: &WoxApi,
        request: RestoreQueryResultRequest,
    ) -> PluginResult<Option<QueryResult>> {
        let item = GifItem::from_map(&request.data);
        if item.id.is_empty() && item.gif_url.is_empty() && item.download_url.is_empty() {
            return Ok(None);
        }
        let favorites = parse_favorites(&api.get_setting(ctx, FAVORITES_SETTING_KEY));
        let labels = load_labels(ctx, api);
        let rb = RowBuilder {
            ctx,
            api,
            labels: &labels,
            fav_keys: favorites.iter().map(GifItem::key).collect(),
            copy_url_hotkey: self.copy_url_hotkey(),
        };
        let mut result = rb.gif_result(&item, 0, false, None);
        if !request.title.is_empty() {
            result.title = request.title;
        }
        if !request.sub_title.is_empty() {
            result.sub_title = request.sub_title;
        }
        if !request.identity_key.is_empty() {
            result.identity_key = request.identity_key;
        }
        Ok(Some(result))
    }
}

export_wox_plugin!(GifSearchPlugin);

#[cfg(test)]
mod tests {
    use super::*;

    fn labels() -> Labels {
        Labels {
            giphy: "GIPHY GIFs".into(),
            clips: "GIPHY Clips".into(),
            finer: "Finer Gifs Club".into(),
            size: "Size".into(),
        }
    }

    fn sample(source: &str, id: &str, title: &str) -> GifItem {
        gif_item(id, title, source, "", "https://x/a.gif?cid=1", "", "", 10, 20, 2048)
    }

    #[test]
    fn slugify_and_strip_query() {
        assert_eq!(slugify("  Hello, World_ok -- 你好! "), "hello-world-ok-你好");
        assert_eq!(slugify("!!!"), "gif");
        assert_eq!(strip_query("https://a/b.gif?x=1#f"), "https://a/b.gif");
        assert_eq!(strip_query(""), "");
    }

    #[test]
    fn url_encoding_matches_form_style() {
        assert_eq!(url_encode("cat dog/猫"), "cat+dog%2F%E7%8C%AB");
        let url = giphy_url("clips", "a b", 50, "zh-CN");
        assert!(url.starts_with("https://api.giphy.com/v1/clips/search?api_key="));
        assert!(url.contains("&limit=50&rating=g&lang=zh-CN&q=a+b"));
        assert!(giphy_url("giphy", "", 5, "en").contains("/v1/gifs/trending?"));
        assert!(finer_url("hi there", 3).ends_with("q=hi+there&q.parser=simple&sort=_score+desc&size=3"));
    }

    #[test]
    fn formats_bytes_and_mp4_detection() {
        assert_eq!(format_bytes(0), "");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(3 * 1024 * 1024), "3.0 MB");
        assert!(is_mp4_url("https://a/b.MP4?x=1"));
        assert!(is_mp4_url("https://a/b.mp4"));
        assert!(!is_mp4_url("https://a/b.mp4x"));
        assert!(!is_mp4_url("https://a/b.gif"));
    }

    #[test]
    fn maps_giphy_prefers_video_download() {
        let raw = json!({
            "id": "abc", "title": "  Funny   cat ", "url": "https://giphy.com/gifs/abc",
            "images": {
                "original": {"url": "https://m/o.gif", "width": "480", "height": "270", "size": "12345"},
                "fixed_height_small": {"url": "https://m/s.gif"}
            },
            "video": {"assets": {"360p": {"url": "https://m/360.mp4"}, "720p": {"url": "https://m/720.mp4"}}}
        });
        let item = map_giphy(&raw, "giphy").unwrap();
        assert_eq!(item.title, "Funny cat");
        assert_eq!(item.gif_url, "https://m/o.gif");
        assert_eq!(item.download_url, "https://m/720.mp4");
        assert_eq!(item.preview, "https://m/s.gif");
        assert_eq!((item.width.as_str(), item.height.as_str(), item.size.as_str()), ("480", "270", "12345"));
        assert_eq!(item.download_name, "funny-cat.mp4");
        assert!(map_giphy(&json!({"title": "x"}), "giphy").is_none());
    }

    #[test]
    fn maps_giphy_without_images_falls_back() {
        let raw = json!({"id": 7, "slug": "my-slug", "video": {"assets": {"480p": {"url": "https://m/480.mp4"}}}});
        let item = map_giphy(&raw, "clips").unwrap();
        assert_eq!(item.id, "7");
        assert_eq!(item.title, "my-slug");
        assert_eq!(item.gif_url, "https://m/480.mp4");
        assert_eq!(item.download_url, "https://m/480.mp4");
    }

    #[test]
    fn maps_finer_results() {
        let body = json!({"results": [
            {"id": "x1", "fields": {"fileid": "f1", "text": "Hello"}},
            {"id": "x2", "fields": {}},
            {"fields": {}}
        ]});
        let items = parse_finer_items(&body);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].gif_url, "https://media.thefinergifs.club/f1.gif");
        assert_eq!(items[0].title, "Hello");
        assert_eq!(items[1].title, "x2");
        assert_eq!(items[0].source, "finer");
    }

    #[test]
    fn parses_favorites_tolerantly() {
        assert!(parse_favorites("").is_empty());
        assert!(parse_favorites("not json").is_empty());
        assert!(parse_favorites("{}").is_empty());
        let favs = parse_favorites(r#"[{"id":"1","source":"giphy","width":480,"title":null},"x"]"#);
        assert_eq!(favs.len(), 1);
        assert_eq!(favs[0].width, "480");
        assert_eq!(favs[0].title, "");
        let back = parse_favorites(&serialize_favorites(&favs));
        assert_eq!(back, favs);
    }

    #[test]
    fn toggle_and_limit_favorites() {
        let a = sample("giphy", "1", "a");
        let b = sample("giphy", "2", "b");
        let (list, added) = toggle_favorite(&[], &a);
        assert!(added);
        let (list, _) = toggle_favorite(&list, &b);
        assert_eq!(list[0].id, "2");
        let (list, added) = toggle_favorite(&list, &a);
        assert!(!added);
        assert_eq!(list.len(), 1);

        let many: Vec<GifItem> = (0..100).map(|i| sample("giphy", &i.to_string(), "t")).collect();
        let capped = upsert_front(&many, &sample("giphy", "new", "t"), MAX_FAVORITES);
        assert_eq!(capped.len(), MAX_FAVORITES);
        assert_eq!(capped[0].id, "new");
        // Re-adding an existing item moves it to the front without duplicating.
        let moved = upsert_front(&many, &many[5], MAX_FAVORITES);
        assert_eq!(moved[0].id, "5");
        assert_eq!(moved.iter().filter(|i| i.id == "5").count(), 1);
    }

    #[test]
    fn filters_local_by_title_source_and_url() {
        let items = vec![sample("giphy", "1", "Happy Cat"), sample("finer", "2", "Dog")];
        assert_eq!(filter_local(&items, "  ").len(), 2);
        assert_eq!(filter_local(&items, "cat").len(), 1);
        assert_eq!(filter_local(&items, "FINER").len(), 1);
        let mut with_url = sample("giphy", "3", "t");
        with_url.url = "https://giphy.com/gifs/zebra".into();
        assert_eq!(filter_local(&[with_url], "zebra").len(), 1);
        assert!(filter_local(&items, "zzz").is_empty());
    }

    #[test]
    fn normalizes_queries() {
        assert_eq!(normalize_query("fav", " cat "), (true, "cat".into()));
        assert_eq!(normalize_query("", "favorites cat dog"), (true, "cat dog".into()));
        assert_eq!(normalize_query("", "fav"), (true, "".into()));
        assert_eq!(normalize_query("", "cat fav"), (false, "cat fav".into()));
        assert_eq!(normalize_query("", ""), (false, "".into()));
        assert_eq!(normalize_source(" CLIPS "), "clips");
        assert_eq!(normalize_source("bogus"), "giphy");
        assert_eq!(giphy_lang("GIF 搜索"), "zh-CN");
        assert_eq!(giphy_lang("Gif Search"), "en");
    }

    #[test]
    fn cache_roundtrip_respects_ttl_and_schema() {
        let items = vec![sample("giphy", "1", "a")];
        let data = encode_cache(&items, 1000);
        assert_eq!(decode_cache(&data, 1090).unwrap(), items);
        assert!(decode_cache(&data, 1091).is_none());
        assert!(decode_cache(&data.replace("\"schema\":2", "\"schema\":1"), 1000).is_none());
        assert!(decode_cache("garbage", 1000).is_none());
        assert_eq!(search_cache_key("giphy", "Hello World!", 50), "search_giphy-hello_world_-50");
    }

    #[test]
    fn subtitle_and_preview_include_source_and_size() {
        let item = sample("finer", "1", "t");
        assert_eq!(subtitle_parts(&item, &labels()), vec!["Finer Gifs Club", "10×20", "2.0 KB"]);
        let preview = item_preview(&item, &labels());
        assert_eq!(preview.preview_tags.len(), 3);
        assert_eq!(preview.preview_tags[1].tooltip, "Size");
        assert!(preview.preview_data.contains("https://x/a.gif"));
        assert!(!preview.preview_data.contains("cid=1"));
    }

    #[test]
    fn item_map_roundtrip_for_restore() {
        let item = sample("giphy", "9", "Nine");
        assert_eq!(GifItem::from_map(&item.to_map()), item);
        assert_eq!(item.key(), "giphy:9");
    }
}
