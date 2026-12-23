//! Login settings that differ between the applications using this crate.

use std::fmt;
use std::sync::Arc;

use url::Url;

use crate::error::AuthError;

/// Receives the login URL before the browser is opened.
pub type LoginUrlHook = Arc<dyn Fn(&Url) + Send + Sync>;

/// How an application presents itself during the login. The defaults are
/// those of the OpenCloud sync client.
#[derive(Clone)]
pub struct LoginOptions {
    /// Application name: title of the callback pages and the device name in
    /// the user's Nextcloud security settings (sent as `User-Agent`).
    /// Inserted into HTML as is.
    pub app_name: String,
    /// OAuth client id for OpenCloud.
    pub client_id: String,
    /// Called with the login URL, so the application can show it. With a
    /// hook, a browser that cannot be opened does not abort the login.
    pub on_login_url: Option<LoginUrlHook>,
}

impl Default for LoginOptions {
    fn default() -> Self {
        Self {
            app_name: crate::NEXTCLOUD_DEVICE_NAME.to_owned(),
            client_id: crate::DEFAULT_CLIENT_ID.to_owned(),
            on_login_url: None,
        }
    }
}

impl fmt::Debug for LoginOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoginOptions")
            .field("app_name", &self.app_name)
            .field("client_id", &self.client_id)
            .finish_non_exhaustive()
    }
}

impl LoginOptions {
    /// Hands the login URL to the hook and opens the browser if wanted.
    pub(crate) fn present(&self, url: &Url, open_browser: bool) -> Result<(), AuthError> {
        if let Some(hook) = &self.on_login_url {
            hook(url);
        }
        if open_browser
            && let Err(error) = webbrowser::open(url.as_str())
            && self.on_login_url.is_none()
        {
            return Err(AuthError::Browser(error.to_string()));
        }
        Ok(())
    }
}
