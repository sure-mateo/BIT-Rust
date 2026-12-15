//! Recommendation Provider for Android TV

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use bit_core::models::MediaInfo;

/// Recommendation provider for Android TV home screen
pub struct RecommendationProvider {
    recommendations: Vec<Recommendation>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Recommendation {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub image: Option<String>,
    pub content_type: RecommendationType,
    pub action: String,
    pub priority: i32,
    pub genres: Vec<String>,
    pub maturity_rating: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecommendationType {
    ContinueWatching,
    Trending,
    NewRelease,
    BecauseYouWatched,
    TopRated,
    Popular,
    Live,
    Personalized,
}

impl RecommendationProvider {
    /// Create new recommendation provider
    pub fn new() -> Self {
        Self {
            recommendations: Vec::new(),
        }
    }

    /// Build recommendations from media data
    pub fn build_recommendations(
        &mut self,
        media: Vec<MediaInfo>,
        rec_type: RecommendationType,
    ) -> Result<()> {
        for (i, item) in media.into_iter().enumerate() {
            let priority = 1000 - (i as i32 * 10);

            self.recommendations.push(Recommendation {
                id: format!("rec_{}_{}", rec_type as u8, i),
                title: item.title,
                description: item.description,
                image: item.poster,
                content_type: match item.type_ {
                    bit_core::models::MediaType::Movie => RecommendationType::Trending,
                    bit_core::models::MediaType::Series => RecommendationType::Trending,
                    bit_core::models::MediaType::Live => RecommendationType::Live,
                    bit_core::models::MediaType::Channel => RecommendationType::Live,
                },
                action: format!("play_{}", item.id),
                priority,
                genres: item.genre,
                maturity_rating: None,
            });
        }

        // Sort by priority
        self.recommendations
            .sort_by(|a, b| b.priority.cmp(&a.priority));

        Ok(())
    }

    /// Add continue watching recommendations
    pub fn add_continue_watching(
        &mut self,
        progress: Vec<bit_core::models::WatchProgress>,
    ) -> Result<()> {
        for (i, p) in progress.into_iter().enumerate() {
            let percentage = if p.duration > 0.0 {
                ((p.current_time / p.duration) * 100.0) as i32
            } else {
                0
            };

            self.recommendations.push(Recommendation {
                id: format!("continue_{}", i),
                title: p.title,
                description: Some(format!("Episode {} • {}%", p.episode, percentage)),
                image: p.poster,
                content_type: RecommendationType::ContinueWatching,
                action: format!("play_continue_{}", p.tmdb_id),
                priority: 10000 - (i as i32),
                genres: vec![],
                maturity_rating: None,
            });
        }

        Ok(())
    }

    /// Get all recommendations
    pub fn get_recommendations(&self) -> &[Recommendation] {
        &self.recommendations
    }

    /// Get recommendations by type
    pub fn get_by_type(&self, rec_type: RecommendationType) -> Vec<&Recommendation> {
        self.recommendations
            .iter()
            .filter(|r| r.content_type == rec_type)
            .collect()
    }

    /// Get top N recommendations
    pub fn get_top(&self, count: usize) -> Vec<&Recommendation> {
        self.recommendations.iter().take(count).collect()
    }

    /// Clear all recommendations
    pub fn clear(&mut self) {
        self.recommendations.clear();
    }
}

impl Default for RecommendationProvider {
    fn default() -> Self {
        Self::new()
    }
}

/// Android TV recommendation service
pub struct RecommendationService {
    provider: Arc<RecommendationProvider>,
}

impl RecommendationService {
    pub fn new(provider: Arc<RecommendationProvider>) -> Self {
        Self { provider }
    }

    /// Update recommendations (called periodically)
    pub async fn update_recommendations(&self) -> Result<()> {
        // This would be called by a background task
        // to refresh recommendations from server/local data
        Ok(())
    }

    /// Publish recommendations to Android TV home screen
    #[cfg(target_os = "android")]
    pub async fn publish_to_android(&self, env: &mut jni::JNIEnv) -> Result<()> {
        // Would use Android's RecommendationExtender API
        // to publish recommendations to the home screen
        Ok(())
    }

    /// Get recommendations for UI
    pub fn get_recommendations(&self) -> Vec<Recommendation> {
        self.provider.get_recommendations().to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recommendation_provider() {
        let mut provider = RecommendationProvider::new();
        assert!(provider.get_recommendations().is_empty());
    }
}
