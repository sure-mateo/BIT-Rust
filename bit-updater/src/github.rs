//! GitHub Releases API Client

use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::github::Release;

/// GitHub Releases client
pub struct GitHubReleases {
    http: Client,
    repo: String,
    base_url: String,
    token: Option<String>,
}

impl GitHubReleases {
    /// Create new GitHub releases client
    pub fn new(repo: String) -> Result<Self> {
        let http = Client::builder().user_agent("BIT-Live-Updater").build()?;

        Ok(Self {
            http,
            repo: repo.clone(),
            base_url: format!("https://api.github.com/repos/{}", repo),
            token: None,
        })
    }

    /// Set authentication token
    pub fn with_token(mut self, token: String) -> Self {
        self.token = Some(token);
        self
    }

    /// Get all releases
    pub async fn get_releases(&self, include_prereleases: bool) -> Result<Vec<Release>> {
        let url = format!("{}/releases", self.base_url);
        let mut request = self.http.get(&url);

        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("GitHub API error: {}", response.status()));
        }

        let releases: Vec<GitHubRelease> = response.json().await?;

        let mut result = Vec::new();
        for rel in releases {
            if rel.draft {
                continue;
            }
            if rel.prerelease && !include_prereleases {
                continue;
            }

            result.push(Release {
                version: semver::Version::parse(&rel.tag_name.trim_start_matches('v'))?,
                name: rel.name,
                body: rel.body,
                published_at: rel.published_at,
                draft: rel.draft,
                prerelease: rel.prerelease,
                assets: rel.assets.into_iter().map(Into::into).collect(),
                tags: Vec::new(),
                signature: None,
            });
        }

        // Sort by version descending
        result.sort_by(|a, b| b.version.cmp(&a.version));

        Ok(result)
    }

    /// Get latest release
    pub async fn get_latest_release(&self) -> Result<Option<Release>> {
        let url = format!("{}/releases/latest", self.base_url);
        let mut request = self.http.get(&url);

        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }

        let response = request.send().await?;

        if response.status() == 404 {
            return Ok(None);
        }

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("GitHub API error: {}", response.status()));
        }

        let rel: GitHubRelease = response.json().await?;

        if rel.draft || rel.prerelease {
            return Ok(None);
        }

        Ok(Some(Release {
            version: semver::Version::parse(&rel.tag_name.trim_start_matches('v'))?,
            name: rel.name,
            body: rel.body,
            published_at: rel.published_at,
            draft: rel.draft,
            prerelease: rel.prerelease,
            assets: rel.assets.into_iter().map(Into::into).collect(),
            tags: Vec::new(),
            signature: None,
        }))
    }

    /// Get release by tag
    pub async fn get_release_by_tag(&self, tag: &str) -> Result<Option<Release>> {
        let url = format!("{}/releases/tags/{}", self.base_url, tag);
        let mut request = self.http.get(&url);

        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }

        let response = request.send().await?;

        if response.status() == 404 {
            return Ok(None);
        }

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("GitHub API error: {}", response.status()));
        }

        let rel: GitHubRelease = response.json().await?;

        Ok(Some(Release {
            version: semver::Version::parse(&rel.tag_name.trim_start_matches('v'))?,
            name: rel.name,
            body: rel.body,
            published_at: rel.published_at,
            draft: rel.draft,
            prerelease: rel.prerelease,
            assets: rel.assets.into_iter().map(Into::into).collect(),
            tags: Vec::new(),
            signature: None,
        }))
    }
}

/// GitHub release response
#[derive(Debug, Clone, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    published_at: Option<chrono::DateTime<chrono::Utc>>,
    draft: bool,
    prerelease: bool,
    assets: Vec<GitHubAsset>,
}

/// GitHub asset response
#[derive(Debug, Clone, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
    content_type: String,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

/// Release information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Release {
    pub version: semver::Version,
    pub name: Option<String>,
    pub body: Option<String>,
    pub published_at: Option<chrono::DateTime<chrono::Utc>>,
    pub draft: bool,
    pub prerelease: bool,
    pub assets: Vec<Asset>,
    pub tags: Vec<String>,
    pub signature: Option<String>,
}

/// Release asset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    pub name: String,
    pub download_url: String,
    pub size: u64,
    pub content_type: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub signature: Option<String>,
    pub path: Option<std::path::PathBuf>,
}

impl From<GitHubAsset> for Asset {
    fn from(asset: GitHubAsset) -> Self {
        Self {
            name: asset.name,
            download_url: asset.browser_download_url,
            size: asset.size,
            content_type: asset.content_type,
            created_at: asset.created_at,
            updated_at: asset.updated_at,
            signature: None,
            path: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_github_releases_creation() {
        let client = GitHubReleases::new("owner/repo".to_string());
        assert!(client.is_ok());
    }
}
