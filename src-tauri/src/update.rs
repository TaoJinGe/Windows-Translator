use std::time::Duration;

use semver::Version;
use serde::{Deserialize, Serialize};

const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/TaoJinGe/Windows-Translator/releases/latest";
const RELEASE_PAGE_PREFIX: &str = "/TaoJinGe/Windows-Translator/releases/";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
}

#[derive(Debug, Deserialize)]
struct LatestRelease {
    tag_name: String,
    html_url: String,
}

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub async fn check_for_updates(client: &reqwest::Client) -> Result<UpdateInfo, String> {
    let release = fetch_latest_release(client).await?;
    build_update_info(current_version(), &release.tag_name, &release.html_url)
}

async fn fetch_latest_release(client: &reqwest::Client) -> Result<LatestRelease, String> {
    let response = client
        .get(LATEST_RELEASE_API)
        .header(
            reqwest::header::USER_AGENT,
            format!("Windows-Translator/{}", current_version()),
        )
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
        .map_err(|_| "无法连接 GitHub，请检查网络后重试".to_string())?;

    let status = response.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err("暂未找到正式发布版本".to_string());
    }
    if status == reqwest::StatusCode::FORBIDDEN
        || status == reqwest::StatusCode::TOO_MANY_REQUESTS
    {
        return Err("GitHub API 请求受限，请稍后重试".to_string());
    }
    if !status.is_success() {
        return Err(format!("检查更新失败（HTTP {}）", status.as_u16()));
    }

    response
        .json::<LatestRelease>()
        .await
        .map_err(|_| "GitHub 发布信息格式无效".to_string())
}

fn build_update_info(
    current_version: &str,
    tag_name: &str,
    release_url: &str,
) -> Result<UpdateInfo, String> {
    let current = Version::parse(current_version).map_err(|_| "当前版本号格式无效".to_string())?;
    let latest = Version::parse(tag_name.trim_start_matches('v'))
        .map_err(|_| "最新发布版本号格式无效".to_string())?;

    validate_release_url(release_url)?;

    Ok(UpdateInfo {
        current_version: current_version.to_string(),
        latest_version: latest.to_string(),
        update_available: latest > current,
        release_url: release_url.to_string(),
    })
}

pub fn validate_release_url(url: &str) -> Result<(), String> {
    let parsed = reqwest::Url::parse(url).map_err(|_| "发布页面地址无效".to_string())?;
    let trusted_path =
        parsed.path().starts_with(RELEASE_PAGE_PREFIX) && !parsed.path().contains("..");

    if parsed.scheme() != "https" || parsed.host_str() != Some("github.com") || !trusted_path {
        return Err("发布页面地址无效".to_string());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RELEASE_URL: &str =
        "https://github.com/TaoJinGe/Windows-Translator/releases/tag/v0.2.0";

    #[test]
    fn newer_release_is_an_update() {
        let info = build_update_info("0.1.0", "v0.2.0", RELEASE_URL).unwrap();
        assert!(info.update_available);
        assert_eq!(info.current_version, "0.1.0");
        assert_eq!(info.latest_version, "0.2.0");
    }

    #[test]
    fn same_or_older_release_is_not_an_update() {
        let same = build_update_info("0.2.0", "v0.2.0", RELEASE_URL).unwrap();
        let older = build_update_info("0.3.0", "v0.2.0", RELEASE_URL).unwrap();
        assert!(!same.update_available);
        assert!(!older.update_available);
    }

    #[test]
    fn invalid_versions_are_rejected() {
        assert!(build_update_info("0.1.0", "latest", RELEASE_URL).is_err());
    }

    #[test]
    fn release_url_must_belong_to_this_repository() {
        assert!(validate_release_url(RELEASE_URL).is_ok());
        assert!(validate_release_url(
            "https://github.com/TaoJinGe/Windows-Translator/releases"
        )
        .is_err());
        assert!(validate_release_url(
            "https://example.com/TaoJinGe/Windows-Translator/releases/"
        )
        .is_err());
        assert!(validate_release_url(
            "http://github.com/TaoJinGe/Windows-Translator/releases/tag/v0.2.0"
        )
        .is_err());
        assert!(validate_release_url("https://github.com/other/repo/releases/tag/v0.2.0").is_err());
    }

    #[test]
    #[ignore = "requires network access and a published GitHub Release"]
    fn fetches_latest_release_from_github() {
        let client = reqwest::Client::new();
        let result = tauri::async_runtime::block_on(check_for_updates(&client))
            .expect("GitHub Releases check should succeed after publishing");
        assert!(!result.latest_version.is_empty());
        assert!(validate_release_url(&result.release_url).is_ok());
    }
}
