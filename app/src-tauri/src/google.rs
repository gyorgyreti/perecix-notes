//! Google sign-in (OAuth desktop client, PKCE, callback to 127.0.0.1) and Drive's hidden app folder
//! (`drive.appdata`): the app sees nothing else of the Drive. The merge is in
//! `notes_core::sync`. The desktop app and the phone both use this: what differs is in `platform::Host`.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use notes_core::extras;
use notes_core::sync::{sync_extras, sync_once, Drive, Outcome, RemoteFile, FILE_NAME};
use parking_lot::Mutex;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::Notify;

use crate::platform::{keyring, Host, HostExt};
use crate::state::notes_changed;

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const FILES: &str = "https://www.googleapis.com/drive/v3/files";
const UPLOAD: &str = "https://www.googleapis.com/upload/drive/v3/files";
const SCOPE_DRIVE: &str = "https://www.googleapis.com/auth/drive.appdata";
const KEYRING: (&str, &str) = ("Perecix Notes", "google-refresh-token");
/// Without changes it checks this often whether the file on Drive was modified; after a change more often at first,
/// so that work continued on the other computer gets over soon.
const IDLE: u64 = 10;
const BURST: [u64; 14] = [1, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 5, 8];

#[derive(Clone, Debug, Default, Serialize)]
pub struct Status {
    pub available: bool,
    pub signed_in: bool,
    pub need_relogin: bool,
    pub email: String,
    pub busy: bool,
    /// A text key (see `i18n`), empty if there is no error.
    pub error: String,
    /// Unix time in seconds, 0 if there has been none since this start.
    pub last_sync: f64,
}

#[derive(Default)]
pub struct Sync {
    notify: Notify,
    status: Mutex<Status>,
    access: Mutex<Option<(String, Instant)>>,
    dirty: AtomicBool,
    /// Syncing, signing in and signing out can't run at the same time.
    gate: tokio::sync::Mutex<()>,
}

impl Sync {
    pub fn local_changed(&self) {
        self.dirty.store(true, Ordering::SeqCst);
        self.notify.notify_one();
    }
    pub fn kick(&self) {
        self.notify.notify_one();
    }
    /// After a failed round: the local change still has to be uploaded.
    #[cfg_attr(desktop, allow(dead_code))]
    pub fn retry_later(&self) {
        self.dirty.store(true, Ordering::SeqCst);
    }
    pub fn status(&self) -> Status {
        self.status.lock().clone()
    }
}

#[derive(Debug)]
pub enum Error {
    Offline,
    Auth,
    Http(u16),
}

impl From<reqwest::Error> for Error {
    fn from(_: reqwest::Error) -> Self {
        Error::Offline
    }
}

// --- client and keychain ---

#[derive(Clone, Deserialize)]
struct Client {
    client_id: String,
    client_secret: String,
}

fn parse_client(raw: &str) -> Option<Client> {
    #[derive(Deserialize)]
    struct File {
        installed: Client,
    }
    serde_json::from_str::<File>(raw).ok().map(|f| f.installed)
}

/// A `google_client.json` put into the data folder comes before the built-in one: a sign-in taken over from the
/// old program belongs to the client it was made with.
fn client(app: &Host) -> Option<Client> {
    let own = std::fs::read_to_string(app.st().data_dir.join("google_client.json")).ok();
    own.as_deref().and_then(parse_client).or_else(|| option_env!("GOOGLE_CLIENT_JSON").and_then(parse_client))
}

fn entry() -> Option<keyring::Entry> {
    keyring::Entry::new(KEYRING.0, KEYRING.1).ok()
}

fn refresh_token() -> Option<String> {
    entry()?.get_password().ok()
}

pub fn save_refresh_token(t: &str) -> bool {
    entry().is_some_and(|e| e.set_password(t).is_ok() && e.get_password().is_ok_and(|v| v == t))
}

fn http() -> reqwest::Client {
    reqwest::Client::builder().timeout(Duration::from_secs(25)).user_agent("PerecixNotes/1").build().expect("HTTP client")
}

fn set_status(app: &Host, f: impl FnOnce(&mut Status)) {
    let st = app.st();
    let s = {
        let mut s = st.sync.status.lock();
        f(&mut s);
        s.clone()
    };
    app.send("sync", s);
}

/// At start: the notes of the last account are shown, even if the sign-in has expired meanwhile.
pub fn init(app: &Host) {
    let st = app.st();
    let account = st.settings.lock().account.clone();
    {
        let mut s = st.store.lock();
        s.author = account.clone();
        s.use_account(&account);
    }
    let available = client(app).is_some();
    let token = !account.is_empty() && refresh_token().is_some();
    set_status(app, |s| {
        s.available = available;
        s.signed_in = token;
        s.need_relogin = !account.is_empty() && !token;
        s.email = account;
    });
    st.sync.dirty.store(true, Ordering::SeqCst);
}

// --- sign-in ---

fn random_urlsafe(n: usize) -> String {
    let mut b = vec![0u8; n];
    rand::rngs::OsRng.fill_bytes(&mut b);
    URL_SAFE_NO_PAD.encode(b)
}

#[derive(Deserialize)]
struct TokenResp {
    access_token: String,
    #[serde(default)]
    expires_in: u64,
    refresh_token: Option<String>,
    #[serde(default)]
    scope: String,
    id_token: Option<String>,
}

/// The id_token comes directly from Google over TLS, so it is enough to read the address from it.
fn email_of(t: &TokenResp) -> Option<String> {
    let payload = t.id_token.as_deref()?.split('.').nth(1)?;
    let v: serde_json::Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(payload.trim_end_matches('=')).ok()?).ok()?;
    Some(v.get("email")?.as_str()?.to_lowercase())
}

fn has_drive_scope(t: &TokenResp) -> bool {
    t.scope.split_whitespace().any(|s| s == SCOPE_DRIVE)
}

/// The code is good for one try, so only a request that never got out is sent again: right after the browser, Android
/// may still keep the app off the network for a moment.
async fn send_code(form: &[(&str, &str)]) -> Result<reqwest::Response, reqwest::Error> {
    let until = Instant::now() + Duration::from_secs(if cfg!(mobile) { 60 } else { 0 });
    loop {
        match http().post(TOKEN_URL).form(form).send().await {
            Err(e) if e.is_connect() && Instant::now() < until => tokio::time::sleep(Duration::from_secs(1)).await,
            r => return r,
        }
    }
}

/// An Android link that opens the app; if the browser does not follow it by itself, it goes on to `fallback`.
fn return_link(scheme: &str, fallback: Option<&str>) -> String {
    let fallback = fallback.map(|f| format!("S.browser_fallback_url={};", url::form_urlencoded::byte_serialize(f.as_bytes()).collect::<String>())).unwrap_or_default();
    format!("intent://signed-in#Intent;scheme={scheme};{fallback}end")
}

fn html(body: &str) -> String {
    format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
}

/// Shows the page with the button back to the app, if the browser did not go back to it by itself.
async fn serve_page(listener: tokio::net::TcpListener, page: String) {
    let _ = tokio::time::timeout(Duration::from_secs(120), async {
        while let Ok((mut sock, _)) = listener.accept().await {
            let mut buf = vec![0u8; 8192];
            if let Ok(Ok(_)) = tokio::time::timeout(Duration::from_secs(5), sock.read(&mut buf)).await {
                let _ = sock.write_all(page.as_bytes()).await;
                let _ = sock.shutdown().await;
            }
        }
    })
    .await;
}

async fn authorize(app: &Host, c: &Client, hint: Option<&str>) -> Result<TokenResp, String> {
    let tr = |k: &str| app.st().tr(k);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.map_err(|e| e.to_string())?;
    let redirect = format!("http://127.0.0.1:{}", listener.local_addr().map_err(|e| e.to_string())?.port());
    let verifier = random_urlsafe(48);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state = random_urlsafe(18);
    let mut url = url::Url::parse(AUTH_URL).expect("constant address");
    url.query_pairs_mut()
        .append_pair("client_id", &c.client_id)
        .append_pair("redirect_uri", &redirect)
        .append_pair("response_type", "code")
        .append_pair("scope", &format!("openid email {SCOPE_DRIVE}"))
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", &state)
        .append_pair("access_type", "offline")
        .append_pair("include_granted_scopes", "true")
        .append_pair("prompt", if hint.is_some() { "consent" } else { "consent select_account" });
    if let Some(h) = hint {
        url.query_pairs_mut().append_pair("login_hint", h);
    }
    if hint.is_some() {
        // Android opens the browser only for an app in front, and the app is just coming back from the first round.
        for _ in 0..50 {
            if app.active() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }
    app.open_url(url.as_str()).map_err(|_| tr("e_browser"))?;
    let code = tokio::time::timeout(Duration::from_secs(300), wait_for_code(app, listener, &state)).await.map_err(|_| tr("e_timeout"))??;
    let form = [
        ("code", code.as_str()),
        ("client_id", c.client_id.as_str()),
        ("client_secret", c.client_secret.as_str()),
        ("redirect_uri", redirect.as_str()),
        ("grant_type", "authorization_code"),
        ("code_verifier", verifier.as_str()),
    ];
    let resp = send_code(&form).await.map_err(|_| tr("e_offline"))?;
    if !resp.status().is_success() {
        return Err(tr("e_login"));
    }
    resp.json().await.map_err(|_| tr("e_login"))
}

pub async fn login(app: &Host) -> Result<(), String> {
    /// A sign-in left behind and started again: the last one to end lets the app sleep.
    static OPEN: AtomicUsize = AtomicUsize::new(0);
    OPEN.fetch_add(1, Ordering::SeqCst);
    app.signing_in(true);
    let result = sign_in(app).await;
    if OPEN.fetch_sub(1, Ordering::SeqCst) == 1 {
        app.signing_in(false);
    }
    result
}

async fn sign_in(app: &Host) -> Result<(), String> {
    let st = app.st();
    let c = client(app).ok_or_else(|| st.tr("e_no_client"))?;
    let mut tok = authorize(app, &c, None).await?;
    if !has_drive_scope(&tok) {
        // When the account is switched, Google sometimes gives only the identification at first: we ask the same account once more.
        let email = email_of(&tok).unwrap_or_default();
        tok = authorize(app, &c, Some(&email)).await?;
    }
    if !has_drive_scope(&tok) {
        return Err(st.tr("e_scope"));
    }
    let (Some(email), Some(refresh)) = (email_of(&tok), tok.refresh_token.clone()) else { return Err(st.tr("e_login")) };
    let _gate = st.sync.gate.lock().await;
    if !save_refresh_token(&refresh) {
        return Err(st.tr("e_keystore"));
    }
    *st.sync.access.lock() = Some((tok.access_token, Instant::now() + Duration::from_secs(tok.expires_in.saturating_sub(60))));
    switch_account(app, &email);
    set_status(app, |s| *s = Status { available: true, signed_in: true, email, ..Status::default() });
    st.sync.local_changed();
    Ok(())
}

/// Signs out on this computer. We do not revoke the access at Google, because that would stop syncing on the
/// account's other computers too.
pub async fn logout(app: &Host) {
    let st = app.st();
    let _gate = st.sync.gate.lock().await;
    if let Some(e) = entry() {
        let _ = e.delete_credential();
    }
    *st.sync.access.lock() = None;
    switch_account(app, "");
    set_status(app, |s| *s = Status { available: s.available, ..Status::default() });
}

fn switch_account(app: &Host, email: &str) {
    let st = app.st();
    st.settings.lock().account = email.into();
    st.save_settings();
    let ids = {
        let mut s = st.store.lock();
        s.author = email.into();
        s.use_account(email)
    };
    notes_changed(app, ids);
    crate::state::info_changed(app);
}

/// The callback's parameters: (code or error), if the request is ours (the `state` is right).
fn callback(request: &str, expected_state: &str) -> Option<Result<String, String>> {
    let path = request.split_whitespace().nth(1)?;
    let url = url::Url::parse(&format!("http://127.0.0.1{path}")).ok()?;
    let q = |k: &str| url.query_pairs().find(|(a, _)| a == k).map(|(_, v)| v.to_string());
    if q("state")? != expected_state {
        return None;
    }
    q("code").map(Ok).or_else(|| q("error").map(Err))
}

async fn wait_for_code(app: &Host, listener: tokio::net::TcpListener, state: &str) -> Result<String, String> {
    let st = app.st();
    let here = listener.local_addr().map_err(|e| e.to_string())?;
    loop {
        let (mut sock, _) = listener.accept().await.map_err(|e| e.to_string())?;
        let mut buf = vec![0u8; 8192];
        let Ok(Ok(n)) = tokio::time::timeout(Duration::from_secs(5), sock.read(&mut buf)).await else { continue };
        let Some(result) = callback(&String::from_utf8_lossy(&buf[..n]), state) else {
            let _ = sock.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
            continue;
        };
        let msg = st.tr(if result.is_ok() { "web_ok" } else { "web_fail" });
        let lang = st.lang().code();
        let button = app.return_scheme().map(|s| format!("<p style=\"margin-top:28px\"><a href=\"{}\" style=\"display:inline-block;padding:12px 20px;border-radius:12px;background:#1fa971;color:#fff;text-decoration:none\">{}</a></p>", return_link(s, None), st.tr("web_back"))).unwrap_or_default();
        let body = format!(
            "<!doctype html><html lang={lang}><meta charset=utf-8><meta name=viewport content=\"width=device-width\"><meta name=color-scheme content=\"light dark\"><title>Perecix Notes</title>\
             <body style=\"font:17px/1.5 system-ui;max-width:34em;margin:18vh auto;padding:0 24px\"><p style=\"font-size:22px\"><b>Perecix</b> Notes</p><p>{msg}</p>{button}</body></html>"
        );
        let page = html(&body);
        if let Some(scheme) = app.return_scheme() {
            let link = return_link(scheme, Some(&format!("http://{here}/signed-in")));
            let _ = sock.write_all(format!("HTTP/1.1 302 Found\r\nLocation: {link}\r\nCache-Control: no-store\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes()).await;
            let _ = sock.shutdown().await;
            tauri::async_runtime::spawn(serve_page(listener, page));
        } else {
            let _ = sock.write_all(page.as_bytes()).await;
            let _ = sock.shutdown().await;
        }
        return result.map_err(|e| st.tr(if e == "access_denied" { "e_denied" } else { "e_login" }));
    }
}

// --- Drive ---

/// One file of the app's hidden folder.
struct GoogleDrive {
    name: &'static str,
    http: reqwest::Client,
    token: String,
}

async fn check(r: reqwest::RequestBuilder) -> Result<reqwest::Response, Error> {
    let resp = r.send().await?;
    match resp.status().as_u16() {
        200..=299 => Ok(resp),
        code => Err(Error::Http(code)),
    }
}

async fn file_from(resp: reqwest::Response) -> Result<RemoteFile, Error> {
    Ok(remote_file(&resp.json().await?))
}

fn remote_file(v: &serde_json::Value) -> RemoteFile {
    RemoteFile { id: v["id"].as_str().unwrap_or_default().into(), version: v["version"].as_str().map(String::from) }
}

impl GoogleDrive {
    async fn create(&self, body: Vec<u8>) -> Result<RemoteFile, Error> {
        let boundary = format!("perecix{}", random_urlsafe(12).replace(['-', '_'], "x"));
        let meta = serde_json::json!({ "name": self.name, "parents": ["appDataFolder"], "mimeType": "application/json" });
        let mut data = format!("--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{meta}\r\n--{boundary}\r\nContent-Type: application/json\r\n\r\n").into_bytes();
        data.extend(body);
        data.extend(format!("\r\n--{boundary}--\r\n").bytes());
        let r = self.http.post(UPLOAD).query(&[("uploadType", "multipart"), ("fields", "id,version")]);
        file_from(check(r.bearer_auth(&self.token).header("Content-Type", format!("multipart/related; boundary={boundary}")).body(data)).await?).await
    }
}

impl Drive for GoogleDrive {
    type Error = Error;

    async fn list(&self) -> Result<Vec<RemoteFile>, Error> {
        let q = format!("name='{}' and trashed=false", self.name);
        let r = self.http.get(FILES).query(&[("spaces", "appDataFolder"), ("orderBy", "createdTime"), ("q", &q), ("fields", "files(id,version)")]);
        let v: serde_json::Value = check(r.bearer_auth(&self.token)).await?.json().await?;
        Ok(v["files"].as_array().map(|a| a.iter().map(remote_file).collect()).unwrap_or_default())
    }

    async fn download(&self, id: &str) -> Result<Vec<u8>, Error> {
        let r = self.http.get(format!("{FILES}/{id}")).query(&[("alt", "media")]);
        Ok(check(r.bearer_auth(&self.token)).await?.bytes().await?.to_vec())
    }

    async fn upload(&self, id: Option<&str>, body: Vec<u8>) -> Result<RemoteFile, Error> {
        let Some(id) = id else { return self.create(body).await };
        let r = self.http.patch(format!("{UPLOAD}/{id}")).query(&[("uploadType", "media"), ("fields", "id,version")]);
        match check(r.bearer_auth(&self.token).header("Content-Type", "application/json").body(body.clone())).await {
            Ok(resp) => file_from(resp).await,
            Err(Error::Http(404)) => self.create(body).await, // deleted meanwhile
            Err(e) => Err(e),
        }
    }

    async fn delete(&self, id: &str) -> Result<(), Error> {
        check(self.http.delete(format!("{FILES}/{id}")).bearer_auth(&self.token)).await.map(|_| ())
    }
}

async fn access_token(app: &Host) -> Result<String, Error> {
    let st = app.st();
    if let Some((t, until)) = st.sync.access.lock().clone() {
        if Instant::now() < until {
            return Ok(t);
        }
    }
    let c = client(app).ok_or(Error::Auth)?;
    let rt = refresh_token().ok_or(Error::Auth)?;
    let form = [("client_id", c.client_id.as_str()), ("client_secret", c.client_secret.as_str()), ("refresh_token", rt.as_str()), ("grant_type", "refresh_token")];
    let resp = http().post(TOKEN_URL).form(&form).send().await?;
    match resp.status().as_u16() {
        200..=299 => {}
        400 | 401 => return Err(Error::Auth),
        code => return Err(Error::Http(code)),
    }
    let tok: TokenResp = resp.json().await?;
    *st.sync.access.lock() = Some((tok.access_token.clone(), Instant::now() + Duration::from_secs(tok.expires_in.saturating_sub(60))));
    Ok(tok.access_token)
}

async fn sync_files(app: &Host, token: &str, host: &str) -> Result<Outcome, Error> {
    let st = app.st();
    let file = |name| GoogleDrive { name, http: http(), token: token.into() };
    let extras = sync_extras(&file(extras::FILE_NAME), &st.store).await?;
    if !extras.refresh.is_empty() || extras.changed {
        notes_changed(app, extras.refresh);
    }
    let notes = sync_once(&file(FILE_NAME), &st.store, &st.sync.dirty, host).await?;
    Ok(Outcome { changed: extras.changed || notes.changed, refresh: notes.refresh })
}

/// One round of syncing; the answer: whether anything changed, here or on Drive.
pub async fn run_once(app: &Host) -> Result<bool, Error> {
    let st = app.st();
    let _gate = st.sync.gate.lock().await;
    if !st.sync.status.lock().signed_in {
        return Ok(false);
    }
    let host = app.device_name();
    let token = access_token(app).await?;
    let out = match sync_files(app, &token, &host).await {
        Err(Error::Http(401)) => {
            // Access expired early: we ask for a new one once.
            *st.sync.access.lock() = None;
            st.sync.dirty.store(true, Ordering::SeqCst);
            let token = access_token(app).await?;
            sync_files(app, &token, &host).await?
        }
        r => r?,
    };
    if !out.refresh.is_empty() {
        notes_changed(app, out.refresh);
    }
    Ok(out.changed)
}

/// The result of a round of syncing in the state.
pub fn finished(app: &Host, result: &Result<bool, Error>) {
    set_status(app, |s| {
        s.busy = false;
        match result {
            // The user may have signed out meanwhile: then there is nothing to report.
            Ok(_) if s.signed_in => {
                s.error.clear();
                s.last_sync = notes_core::now();
            }
            Ok(_) => {}
            Err(Error::Auth) => {
                s.signed_in = false;
                s.need_relogin = true;
            }
            Err(Error::Offline) => s.error = "e_offline".into(),
            Err(Error::Http(_)) => s.error = "e_google".into(),
        }
    });
}

pub fn spawn(app: Host) {
    tauri::async_runtime::spawn(async move {
        let st = app.st();
        let (mut burst, mut backoff) = (BURST.len(), 0u64);
        let mut wait = 1;
        loop {
            let woken = tokio::select! {
                _ = st.sync.notify.notified() => true,
                _ = tokio::time::sleep(Duration::from_secs(wait)) => false,
            };
            if woken {
                // While typing, quick changes one after the other go into one upload.
                tokio::time::sleep(Duration::from_millis(900)).await;
            }
            // On the phone we do not keep asking Drive in the background, the system's scheduled job does that.
            if !st.sync.status.lock().signed_in || !app.active() {
                wait = IDLE;
                continue;
            }
            set_status(&app, |s| s.busy = true);
            let result = run_once(&app).await;
            match &result {
                Ok(changed) => {
                    backoff = 0;
                    burst = if *changed { 0 } else { (burst + 1).min(BURST.len()) };
                    wait = BURST.get(burst).copied().unwrap_or(IDLE);
                }
                Err(_) => {
                    st.sync.dirty.store(true, Ordering::SeqCst);
                    backoff = (backoff * 2).clamp(15, 300);
                    wait = backoff;
                }
            }
            finished(&app, &result);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_desktop_clients_are_accepted() {
        assert!(parse_client(r#"{"installed":{"client_id":"x","client_secret":"y"}}"#).is_some());
        assert!(parse_client(r#"{"web":{"client_id":"x","client_secret":"y"}}"#).is_none());
        assert!(parse_client(r#"{"installed":{"client_id":"x"}}"#).is_none());
    }

    #[test]
    fn callback_needs_our_state() {
        let req = |q: &str| format!("GET /?{q} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
        assert_eq!(callback(&req("state=s&code=4%2Fab"), "s"), Some(Ok("4/ab".into())));
        assert_eq!(callback(&req("state=s&error=access_denied"), "s"), Some(Err("access_denied".into())));
        assert_eq!(callback(&req("state=mas&code=x"), "s"), None);
        assert_eq!(callback(&req("code=x"), "s"), None);
        assert_eq!(callback("GET /favicon.ico HTTP/1.1", "s"), None);
    }

    #[test]
    fn the_link_back_opens_the_app() {
        assert_eq!(return_link("perecix-notes", None), "intent://signed-in#Intent;scheme=perecix-notes;end");
        assert_eq!(
            return_link("perecix-notes", Some("http://127.0.0.1:5/signed-in")),
            "intent://signed-in#Intent;scheme=perecix-notes;S.browser_fallback_url=http%3A%2F%2F127.0.0.1%3A5%2Fsigned-in;end"
        );
    }

    #[test]
    fn email_from_token() {
        let id = format!("x.{}.y", URL_SAFE_NO_PAD.encode(r#"{"email":"New@Example.com"}"#));
        let t = TokenResp { access_token: "a".into(), expires_in: 1, refresh_token: None, scope: format!("openid {SCOPE_DRIVE}"), id_token: Some(id) };
        assert_eq!(email_of(&t).as_deref(), Some("new@example.com"));
        assert!(has_drive_scope(&t));
    }
}
