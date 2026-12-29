use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use crate::api::auth::{GOOGLE_CLIENT_ID, OAUTH_AUTHORIZE_URL, get_oauth_redirect_uri, DEFAULT_OAUTH_SCOPES};

#[component]
pub fn LoginPage() -> impl IntoView {
    let navigate = use_navigate();

    let handle_login = move |_| {
        let auth_url = format!(
            "{}?client_id={}&redirect_uri={}&response_type=token&scope={}&prompt=select_account",
            OAUTH_AUTHORIZE_URL,
            encode_uri(GOOGLE_CLIENT_ID),
            encode_uri(&get_oauth_redirect_uri()),
            encode_uri(DEFAULT_OAUTH_SCOPES)
        );

        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.remove_item("google_client_secret");
            }
            let _ = window.location().set_href(&auth_url);
        }
    };

    let bypass_login = move |_| {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.set_item("user_email", "local@user.com");
                let _ = storage.set_item("user_name", "Local User");
            }
        }
        navigate("/", Default::default());
    };

    view! {
        <div class="login-page">
            <div class="login-container">
                <h2>"Majeh's TODO LIST"</h2>
                <p>"Sign in with Google to sync your tasks across devices."</p>

                <button
                    class="google-login-btn"
                    on:click=handle_login
                >
                    "Login with Google"
                </button>
                <button
                    class="nav-item"
                    style="justify-content: center; background: var(--bg-hover);"
                    on:click=bypass_login
                >
                    "Continue in Local Mode"
                </button>
            </div>
        </div>
    }
}

fn encode_uri(s: &str) -> String {
    js_sys::encode_uri_component(s).as_string().unwrap_or_else(|| s.to_string())
}
