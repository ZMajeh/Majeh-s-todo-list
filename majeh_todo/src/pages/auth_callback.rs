use std::collections::HashMap;
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_query_map};
use gloo_net::http::Request;

#[component]
pub fn AuthCallbackPage() -> impl IntoView {
    let navigate = use_navigate();
    let query = use_query_map();
    let status_message = signal("Completing sign-in with Google...".to_string());

    Effect::new(move |_| {
        let query_params = query.get();
        let navigate_c = navigate.clone();
        let status_message_c = status_message.1;

        let window = match web_sys::window() {
            Some(w) => w,
            None => {
                navigate_c("/login", Default::default());
                return;
            }
        };

        let raw_hash = window.location().hash().unwrap_or_default();
        let hash_params = parse_fragment_params(&raw_hash);

        // Remove access token from URL bar / browser history immediately.
        if !raw_hash.is_empty() {
            if let Ok(history) = window.history() {
                let _ = history.replace_state_with_url(
                    &wasm_bindgen::JsValue::NULL,
                    "",
                    Some("/auth/callback/google"),
                );
            }
        }

        if let Some(access_token) = hash_params.get("access_token").cloned() {
            let expires_in = hash_params.get("expires_in").and_then(|v| v.parse::<f64>().ok());

            wasm_bindgen_futures::spawn_local(async move {
                let storage = window.local_storage().ok().flatten();
                if let Some(ref s) = storage {
                    let _ = s.set_item("google_access_token", &access_token);
                    let _ = s.remove_item("google_client_secret");
                    if let Some(secs) = expires_in {
                        let expires_at = js_sys::Date::now() + secs * 1000.0;
                        let _ = s.set_item("google_token_expires_at", &format!("{:.0}", expires_at));
                    }
                }

                status_message_c.set("Fetching user profile...".to_string());

                let userinfo_res = Request::get("https://www.googleapis.com/oauth2/v3/userinfo")
                    .header("Authorization", &format!("Bearer {}", access_token))
                    .send()
                    .await;

                match userinfo_res {
                    Ok(ui_resp) if ui_resp.ok() => {
                        if let Ok(ui_json) = ui_resp.json::<serde_json::Value>().await {
                            if let Some(email) = ui_json.get("email").and_then(|v| v.as_str()) {
                                if let Some(ref s) = storage {
                                    let _ = s.set_item("user_email", email);
                                }
                            }
                            if let Some(name) = ui_json.get("name").and_then(|v| v.as_str()) {
                                if let Some(ref s) = storage {
                                    let _ = s.set_item("user_name", name);
                                }
                            } else if let Some(email) = ui_json.get("email").and_then(|v| v.as_str()) {
                                let username = derive_username_from_email(email);
                                if let Some(ref s) = storage {
                                    let _ = s.set_item("user_name", &username);
                                }
                            }
                        }
                    }
                    Ok(ui_resp) => {
                        web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(&format!(
                            "Google userinfo HTTP {}",
                            ui_resp.status()
                        )));
                    }
                    Err(e) => {
                        web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(&format!(
                            "Google userinfo error: {}",
                            e
                        )));
                    }
                }

                navigate_c("/", Default::default());
            });
        } else {
            let err = hash_params
                .get("error")
                .cloned()
                .or_else(|| query_params.get("error"));
            let msg = match err {
                Some(e) => format!("Google sign-in failed ({}). Redirecting to login...", e),
                None => "No access token received from Google. Redirecting to login...".to_string(),
            };
            web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(&msg));
            status_message_c.set(msg);

            wasm_bindgen_futures::spawn_local(async move {
                gloo_timers::future::TimeoutFuture::new(2000).await;
                navigate_c("/login", Default::default());
            });
        }
    });

    view! {
        <div class="login-page">
            <div class="login-container">
                <h2>"Authenticating..."</h2>
                <p>{move || status_message.0.get()}</p>
                <div class="loading-spinner"></div>
            </div>
        </div>
    }
}

fn parse_fragment_params(hash: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let trimmed = hash.trim_start_matches('#');
    if trimmed.is_empty() {
        return map;
    }
    for pair in trimmed.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            let key = percent_decode(k);
            let val = percent_decode(v);
            if !key.is_empty() {
                map.insert(key, val);
            }
        }
    }
    map
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push((h << 4) | l);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn derive_username_from_email(email: &str) -> String {
    let parts: Vec<&str> = email.split('@').collect();
    if let Some(local_part) = parts.first() {
        let cleaned = local_part.replace(['.', '_', '-'], " ");
        let capitalized: String = cleaned
            .split_whitespace()
            .map(|word| {
                let mut c = word.chars();
                match c.next() {
                    None => String::new(),
                    Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                }
            })
            .collect::<Vec<String>>()
            .join(" ");
        if !capitalized.is_empty() {
            return capitalized;
        }
    }
    "Google User".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_fragment_params_token() {
        let params = parse_fragment_params("#access_token=abc%20123&token_type=Bearer&expires_in=3599");
        assert_eq!(params.get("access_token").map(String::as_str), Some("abc 123"));
        assert_eq!(params.get("token_type").map(String::as_str), Some("Bearer"));
        assert_eq!(params.get("expires_in").map(String::as_str), Some("3599"));
    }

    #[test]
    fn test_parse_fragment_params_error_and_empty() {
        assert!(parse_fragment_params("").is_empty());
        assert!(parse_fragment_params("#").is_empty());
        let params = parse_fragment_params("#error=access_denied&error_description=User+denied");
        assert_eq!(params.get("error").map(String::as_str), Some("access_denied"));
        assert_eq!(params.get("error_description").map(String::as_str), Some("User denied"));
    }
}
