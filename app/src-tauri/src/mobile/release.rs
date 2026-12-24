//! Whether the GitHub release has a newer APK than the current one. A separate file, so that its tests run on a computer too.

use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct UpdateInfo {
    pub version: String,
    pub url: String,
}

fn parse(v: &str) -> Vec<u64> {
    v.trim_start_matches('v').split(['.', '-']).take(3).map(|p| p.parse().unwrap_or(0)).collect()
}

/// The release's APK, if it is newer than the current one. A release may have only desktop installers.
pub fn newer_apk(release: &serde_json::Value, current: &str) -> Option<UpdateInfo> {
    let version = release["tag_name"].as_str()?.trim_start_matches('v').to_string();
    let apk = release["assets"].as_array()?.iter().find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(".apk")))?;
    let url = apk["browser_download_url"].as_str()?.to_string();
    (parse(&version) > parse(current)).then_some(UpdateInfo { version, url })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_a_newer_release_with_an_apk_counts() {
        let rel = |tag: &str, name: &str| json!({ "tag_name": tag, "assets": [{ "name": name, "browser_download_url": "https://x/y" }] });
        assert_eq!(newer_apk(&rel("v1.10.0", "perecix-notes-1.10.0.apk"), "1.9.9").map(|u| (u.version, u.url)), Some(("1.10.0".into(), "https://x/y".into())));
        assert!(newer_apk(&rel("v1.1.0", "a.apk"), "1.1.0").is_none());
        assert!(newer_apk(&rel("v1.0.9", "a.apk"), "1.1.0").is_none());
        assert!(newer_apk(&rel("v2.0.0", "setup.exe"), "1.1.0").is_none());
        assert!(newer_apk(&json!({ "message": "rate limit" }), "1.1.0").is_none());
    }
}
