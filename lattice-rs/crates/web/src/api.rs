//! Browser-side YAML transport, localStorage persistence & date helpers.

use gloo_net::http::Request;
use wasm_bindgen::JsCast;
use web_sys::Storage;

pub fn local_storage() -> Option<Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub fn load_local_yaml(key: &str) -> Option<String> {
    local_storage()?.get_item(key).ok().flatten()
}

pub fn save_local_yaml(key: &str, yaml: &str) {
    if let Some(ls) = local_storage() {
        let _ = ls.set_item(key, yaml);
    }
}

pub fn remove_local_yaml(key: &str) {
    if let Some(ls) = local_storage() {
        let _ = ls.remove_item(key);
    }
}

#[derive(Clone, Debug, serde::Deserialize, Default)]
pub struct YamlError {
    #[serde(default)]
    pub error: String,
}

#[derive(Clone, Debug)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

/// Raw YAML HTTP request: network errors are `Err`, while any HTTP status is
/// returned in `HttpResponse` so sync callers can handle 409 conflicts.
pub async fn api_request_yaml(
    method: &str,
    path: &str,
    body: Option<&str>,
) -> Result<HttpResponse, String> {
    let resp = match (method.eq_ignore_ascii_case("GET"), body) {
        (true, _) => Request::get(path)
            .header("Accept", "application/yaml")
            .send()
            .await
            .map_err(|e| format!("network: {e}"))?,
        (false, Some(text)) => Request::post(path)
            .header("Content-Type", "application/yaml")
            .header("Accept", "application/yaml")
            .body(text.to_string())
            .map_err(|e| format!("request: {e}"))?
            .send()
            .await
            .map_err(|e| format!("network: {e}"))?,
        (false, None) => Request::post(path)
            .header("Content-Type", "application/yaml")
            .header("Accept", "application/yaml")
            .send()
            .await
            .map_err(|e| format!("network: {e}"))?,
    };
    let status = resp.status();
    let body = resp.text().await.map_err(|e| format!("read: {e}"))?;
    Ok(HttpResponse { status, body })
}

pub async fn api_get_yaml(path: &str) -> Result<String, String> {
    let resp = api_request_yaml("GET", path, None).await?;
    if !(200..300).contains(&resp.status) {
        return Err(format!(
            "HTTP {}: {}",
            resp.status,
            resp.body.lines().take(3).collect::<Vec<_>>().join(" ")
        ));
    }
    Ok(resp.body)
}

pub async fn api_post_yaml(path: &str, body: &str) -> Result<String, String> {
    let resp = api_request_yaml("POST", path, Some(body)).await?;
    if !(200..300).contains(&resp.status) {
        return Err(format!(
            "HTTP {}: {}",
            resp.status,
            resp.body.lines().take(3).collect::<Vec<_>>().join(" ")
        ));
    }
    Ok(resp.body)
}

/// Listen to cross-tab localStorage changes (used for YAML save multi-tab sync).
pub fn on_storage_change<F: FnMut(Option<String>, Option<String>) + 'static>(mut f: F) {
    let Some(win) = web_sys::window() else {
        return;
    };
    let closure = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::StorageEvent)>::new(
        move |event: web_sys::StorageEvent| {
            f(event.key(), event.new_value());
        },
    );
    let _ = win.add_event_listener_with_callback("storage", closure.as_ref().unchecked_ref());
    closure.forget();
}

pub fn today_string() -> String {
    let d = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        d.get_full_year(),
        d.get_month() + 1,
        d.get_date()
    )
}

pub fn now_ms() -> f64 {
    js_sys::Date::now()
}

pub fn set_focus_mode(active: bool) {
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Some(body) = doc.body() {
                let cl = body.class_list();
                if active {
                    let _ = cl.add_1("focus-mode");
                } else {
                    let _ = cl.remove_1("focus-mode");
                }
            }
            if let Some(el) = doc.document_element() {
                let _ = el.set_attribute("data-theme", &crate::state::current_theme());
            }
        }
    }
}

pub fn scroll_top() {
    if let Some(win) = web_sys::window() {
        win.scroll_to_with_x_and_y(0.0, 0.0);
    }
}

pub fn set_document_theme(theme: &str) {
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Some(el) = doc.document_element() {
                let _ = el.set_attribute("data-theme", theme);
            }
        }
    }
}

pub fn copy_to_clipboard(text: &str) -> bool {
    let Some(win) = web_sys::window() else {
        return false;
    };
    let nav = win.navigator();
    let clip = nav.clipboard();
    let _ = clip.write_text(text);
    true
}

pub fn on_hashchange<F: FnMut() + 'static>(f: F) {
    let Some(win) = web_sys::window() else {
        return;
    };
    let closure = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(f);
    let _ = win.add_event_listener_with_callback("hashchange", closure.as_ref().unchecked_ref());
    closure.forget();
}
