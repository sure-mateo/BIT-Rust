//! Quality Management

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::player_trait::Quality;

/// Quality manager for handling multiple quality options
pub struct QualityManager {
    qualities: Arc<RwLock<HashMap<String, Quality>>>,
    selected_quality: Arc<RwLock<Option<String>>>,
    auto_quality: Arc<RwLock<bool>>,
    bandwidth_history: Arc<RwLock<Vec<BandwidthSample>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BandwidthSample {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub bandwidth: u64, // bits per second
    pub quality: String,
}

impl QualityManager {
    /// Create new quality manager
    pub fn new() -> Self {
        Self {
            qualities: Arc::new(RwLock::new(HashMap::new())),
            selected_quality: Arc::new(RwLock::new(None)),
            auto_quality: Arc::new(RwLock::new(true)),
            bandwidth_history: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Add quality option
    pub fn add_quality(&self, quality: Quality) {
        self.qualities.write().insert(quality.id.clone(), quality);
    }

    /// Add multiple qualities
    pub fn add_qualities(&self, qualities: Vec<Quality>) {
        let mut map = self.qualities.write();
        for q in qualities {
            map.insert(q.id.clone(), q);
        }
    }

    /// Remove quality
    pub fn remove_quality(&self, quality_id: &str) {
        self.qualities.write().remove(quality_id);
        if self.selected_quality.read().as_ref() == Some(&quality_id.to_string()) {
            *self.selected_quality.write() = None;
        }
    }

    /// Clear all qualities
    pub fn clear_qualities(&self) {
        self.qualities.write().clear();
        *self.selected_quality.write() = None;
    }

    /// Get all qualities
    pub fn qualities(&self) -> Vec<Quality> {
        let mut qualities: Vec<_> = self.qualities.read().values().cloned().collect();
        qualities.sort_by(|a, b| {
            // Sort by height descending (highest quality first)
            b.height.cmp(&a.height)
        });
        qualities
    }

    /// Get quality by ID
    pub fn get_quality(&self, quality_id: &str) -> Option<Quality> {
        self.qualities.read().get(quality_id).cloned()
    }

    /// Select quality
    pub fn select_quality(&self, quality_id: &str) {
        *self.selected_quality.write() = Some(quality_id.to_string());
        *self.auto_quality.write() = false;
    }

    /// Get selected quality
    pub fn selected_quality(&self) -> Option<String> {
        self.selected_quality.read().clone()
    }

    /// Get selected quality object
    pub fn selected_quality_obj(&self) -> Option<Quality> {
        self.selected_quality
            .read()
            .as_ref()
            .and_then(|id| self.qualities.read().get(id).cloned())
    }

    /// Enable auto quality
    pub fn set_auto_quality(&self, enabled: bool) {
        *self.auto_quality.write() = enabled;
    }

    /// Check if auto quality enabled
    pub fn is_auto_quality(&self) -> bool {
        *self.auto_quality.read()
    }

    /// Record bandwidth sample
    pub fn record_bandwidth(&self, bandwidth: u64, quality: &str) {
        let mut history = self.bandwidth_history.write();
        history.push(BandwidthSample {
            timestamp: chrono::Utc::now(),
            bandwidth,
            quality: quality.to_string(),
        });

        // Keep last 100 samples
        if history.len() > 100 {
            history.drain(0..history.len() - 100);
        }
    }

    /// Get recommended quality based on bandwidth
    pub fn recommended_quality(&self, available_bandwidth: u64) -> Option<Quality> {
        let qualities = self.qualities();
        if qualities.is_empty() {
            return None;
        }

        // Estimate required bandwidth per quality
        // Rule of thumb: height * width * fps * bits_per_pixel / compression_ratio
        for quality in &qualities {
            let required = Self::estimate_bandwidth(quality);
            if available_bandwidth >= required {
                return Some(quality.clone());
            }
        }

        // Return lowest quality if none match
        qualities.last().cloned()
    }

    /// Estimate required bandwidth for quality
    fn estimate_bandwidth(quality: &Quality) -> u64 {
        let width = if quality.width > 0 {
            quality.width
        } else {
            1920
        };
        let height = if quality.height > 0 {
            quality.height
        } else {
            1080
        };
        let fps = 30.0;
        let bpp = 0.1; // bits per pixel (compressed)

        let raw_bitrate = (width as f64 * height as f64 * fps * bpp * 8.0) as u64;

        // Use explicit bitrate if available
        if let Some(bitrate) = quality.bitrate {
            return (bitrate as u64 * 1000).max(raw_bitrate);
        }

        raw_bitrate
    }

    /// Get quality by label (e.g., "1080p", "4K")
    pub fn get_by_label(&self, label: &str) -> Option<Quality> {
        self.qualities
            .read()
            .values()
            .find(|q| q.label.eq_ignore_ascii_case(label))
            .cloned()
    }

    /// Get quality by height
    pub fn get_by_height(&self, height: i32) -> Option<Quality> {
        self.qualities
            .read()
            .values()
            .find(|q| q.height == height)
            .cloned()
    }

    /// Get highest quality
    pub fn highest(&self) -> Option<Quality> {
        self.qualities().first().cloned()
    }

    /// Get lowest quality
    pub fn lowest(&self) -> Option<Quality> {
        self.qualities().last().cloned()
    }

    /// Parse quality from stream URL or metadata
    pub fn parse_from_url(url: &str) -> Option<Quality> {
        let url_lower = url.to_lowercase();

        // Common quality patterns in URLs
        let patterns = [
            ("2160p", 3840, 2160),
            ("4k", 3840, 2160),
            ("1440p", 2560, 1440),
            ("1080p", 1920, 1080),
            ("1080i", 1920, 1080),
            ("720p", 1280, 720),
            ("720i", 1280, 720),
            ("576p", 720, 576),
            ("480p", 854, 480),
            ("480i", 854, 480),
            ("360p", 640, 360),
            ("240p", 426, 240),
            ("144p", 256, 144),
        ];

        for (label, width, height) in patterns {
            if url_lower.contains(label) {
                return Some(Quality {
                    id: label.to_string(),
                    label: label.to_uppercase(),
                    width,
                    height,
                    bitrate: None,
                    codec: None,
                    selected: false,
                });
            }
        }

        None
    }

    /// Parse qualities from HLS master playlist
    pub fn parse_hls_master(content: &str) -> Vec<Quality> {
        let mut qualities = Vec::new();
        let lines: Vec<&str> = content.lines().collect();

        for (i, line) in lines.iter().enumerate() {
            if line.starts_with("#EXT-X-STREAM-INF:") {
                // Parse attributes
                let attrs = Self::parse_hls_attributes(line);
                let resolution = attrs.get("RESOLUTION").unwrap_or("");
                let bandwidth = attrs.get("BANDWIDTH").and_then(|b| b.parse::<u64>().ok());
                let codecs = attrs.get("CODECS").cloned();
                let name = attrs.get("NAME").cloned();

                // Next line should be the URI
                let uri = if i + 1 < lines.len() {
                    lines[i + 1]
                } else {
                    ""
                };

                // Parse resolution (WIDTHxHEIGHT)
                let (width, height) = if let Some(idx) = resolution.find('x') {
                    let w = resolution[..idx].parse().unwrap_or(0);
                    let h = resolution[idx + 1..].parse().unwrap_or(0);
                    (w, h)
                } else {
                    (0, 0)
                };

                let label = name.unwrap_or_else(|| {
                    if height > 0 {
                        format!("{}p", height)
                    } else if bandwidth.is_some() {
                        format!("{}k", bandwidth.unwrap() / 1000)
                    } else {
                        "Auto".to_string()
                    }
                });

                qualities.push(Quality {
                    id: uri.to_string(),
                    label,
                    width,
                    height,
                    bitrate: bandwidth.map(|b| (b / 1000) as i32),
                    codec: codecs,
                    selected: false,
                });
            }
        }

        qualities
    }

    /// Parse HLS attributes line
    fn parse_hls_attributes(line: &str) -> HashMap<String, String> {
        let mut attrs = HashMap::new();
        let content = line.strip_prefix("#EXT-X-STREAM-INF:").unwrap_or(line);

        // Simple attribute parser
        let mut current_key = String::new();
        let mut current_value = String::new();
        let mut in_value = false;
        let mut in_quotes = false;

        for ch in content.chars() {
            match ch {
                '=' if !in_quotes => {
                    in_value = true;
                }
                '"' if in_value => {
                    in_quotes = !in_quotes;
                    if !in_quotes {
                        attrs.insert(
                            current_key.trim().to_string(),
                            current_value.trim().to_string(),
                        );
                        current_key.clear();
                        current_value.clear();
                        in_value = false;
                    }
                }
                ',' if !in_quotes && !in_value => {
                    // Shouldn't happen in well-formed HLS
                }
                _ if in_value => {
                    current_value.push(ch);
                }
                _ => {
                    current_key.push(ch);
                }
            }
        }

        attrs
    }

    /// Get bandwidth history
    pub fn bandwidth_history(&self) -> Vec<BandwidthSample> {
        self.bandwidth_history.read().clone()
    }

    /// Get average bandwidth
    pub fn average_bandwidth(&self) -> Option<u64> {
        let history = self.bandwidth_history.read();
        if history.is_empty() {
            return None;
        }

        let sum: u64 = history.iter().map(|s| s.bandwidth).sum();
        Some(sum / history.len() as u64)
    }

    /// Clear bandwidth history
    pub fn clear_bandwidth_history(&self) {
        self.bandwidth_history.write().clear();
    }
}

impl Default for QualityManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Quality preset definitions
pub mod presets {
    use super::Quality;

    /// Standard quality presets
    pub fn standard_presets() -> Vec<Quality> {
        vec![
            Quality {
                id: "auto".to_string(),
                label: "Auto".to_string(),
                width: 0,
                height: 0,
                bitrate: None,
                codec: None,
                selected: true,
            },
            Quality {
                id: "4k".to_string(),
                label: "4K".to_string(),
                width: 3840,
                height: 2160,
                bitrate: Some(25000),
                codec: Some("hevc".to_string()),
                selected: false,
            },
            Quality {
                id: "1440p".to_string(),
                label: "1440p".to_string(),
                width: 2560,
                height: 1440,
                bitrate: Some(12000),
                codec: Some("hevc".to_string()),
                selected: false,
            },
            Quality {
                id: "1080p".to_string(),
                label: "1080p".to_string(),
                width: 1920,
                height: 1080,
                bitrate: Some(8000),
                codec: Some("h264".to_string()),
                selected: false,
            },
            Quality {
                id: "720p".to_string(),
                label: "720p".to_string(),
                width: 1280,
                height: 720,
                bitrate: Some(4000),
                codec: Some("h264".to_string()),
                selected: false,
            },
            Quality {
                id: "480p".to_string(),
                label: "480p".to_string(),
                width: 854,
                height: 480,
                bitrate: Some(1500),
                codec: Some("h264".to_string()),
                selected: false,
            },
            Quality {
                id: "360p".to_string(),
                label: "360p".to_string(),
                width: 640,
                height: 360,
                bitrate: Some(800),
                codec: Some("h264".to_string()),
                selected: false,
            },
        ]
    }

    /// Get preset by ID
    pub fn get_preset(id: &str) -> Option<Quality> {
        standard_presets().into_iter().find(|q| q.id == id)
    }

    /// Get preset by height
    pub fn get_by_height(height: i32) -> Option<Quality> {
        standard_presets().into_iter().find(|q| q.height == height)
    }
}

/// Adaptive bitrate logic
pub mod adaptive {
    use super::*;

    /// Adaptive bitrate controller
    pub struct AdaptiveBitrateController {
        quality_manager: Arc<QualityManager>,
        target_buffer: f64, // seconds
        min_buffer: f64,
        max_buffer: f64,
        bandwidth_ewma: f64, // Exponentially weighted moving average
        alpha: f64,          // Smoothing factor
    }

    impl AdaptiveBitrateController {
        pub fn new(quality_manager: Arc<QualityManager>) -> Self {
            Self {
                quality_manager,
                target_buffer: 30.0,
                min_buffer: 10.0,
                max_buffer: 120.0,
                bandwidth_ewma: 0.0,
                alpha: 0.3,
            }
        }

        /// Update bandwidth estimate
        pub fn update_bandwidth(&mut self, measured_bandwidth: u64) {
            if self.bandwidth_ewma == 0.0 {
                self.bandwidth_ewma = measured_bandwidth as f64;
            } else {
                self.bandwidth_ewma = self.alpha * measured_bandwidth as f64
                    + (1.0 - self.alpha) * self.bandwidth_ewma;
            }

            self.quality_manager
                .record_bandwidth(measured_bandwidth, "adaptive");
        }

        /// Get recommended quality for current conditions
        pub fn recommend(&self, current_buffer: f64) -> Option<Quality> {
            // If buffer is low, reduce quality
            if current_buffer < self.min_buffer && self.bandwidth_ewma > 0.0 {
                return self
                    .quality_manager
                    .recommended_quality((self.bandwidth_ewma * 0.8) as u64);
            }

            // If buffer is high, can increase quality
            if current_buffer > self.target_buffer && self.bandwidth_ewma > 0.0 {
                return self
                    .quality_manager
                    .recommended_quality((self.bandwidth_ewma * 1.2) as u64);
            }

            // Default: use current bandwidth estimate
            if self.bandwidth_ewma > 0.0 {
                return self
                    .quality_manager
                    .recommended_quality(self.bandwidth_ewma as u64);
            }

            None
        }

        /// Check if should switch quality
        pub fn should_switch(
            &self,
            current_quality: &Quality,
            current_buffer: f64,
        ) -> Option<Quality> {
            let recommended = self.recommend(current_buffer)?;
            if recommended.id != current_quality.id {
                Some(recommended)
            } else {
                None
            }
        }

        /// Get current bandwidth estimate
        pub fn estimated_bandwidth(&self) -> u64 {
            self.bandwidth_ewma as u64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quality_manager() {
        let manager = QualityManager::new();
        let q = Quality {
            id: "1080p".to_string(),
            label: "1080p".to_string(),
            width: 1920,
            height: 1080,
            bitrate: Some(8000),
            codec: Some("h264".to_string()),
            selected: false,
        };
        manager.add_quality(q);
        assert_eq!(manager.qualities().len(), 1);
    }

    #[test]
    fn test_parse_hls_master() {
        let m3u8 = r#"
#EXTM3U
#EXT-X-STREAM-INF:BANDWIDTH=8000000,RESOLUTION=1920x1080,CODECS="avc1.4d401f,mp4a.40.2",NAME="1080p"
stream_1080p.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=4000000,RESOLUTION=1280x720,CODECS="avc1.4d401f,mp4a.40.2",NAME="720p"
stream_720p.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=1500000,RESOLUTION=854x480,CODECS="avc1.4d401f,mp4a.40.2",NAME="480p"
stream_480p.m3u8
        "#;
        let qualities = QualityManager::parse_hls_master(m3u8);
        assert_eq!(qualities.len(), 3);
        assert_eq!(qualities[0].height, 1080);
        assert_eq!(qualities[1].height, 720);
        assert_eq!(qualities[2].height, 480);
    }

    #[test]
    fn test_estimate_bandwidth() {
        let q = Quality {
            id: "1080p".to_string(),
            label: "1080p".to_string(),
            width: 1920,
            height: 1080,
            bitrate: Some(8000),
            codec: None,
            selected: false,
        };
        let bw = QualityManager::estimate_bandwidth(&q);
        assert!(bw > 0);
    }

    #[test]
    fn test_standard_presets() {
        let presets = presets::standard_presets();
        assert!(!presets.is_empty());
        assert!(presets.iter().any(|q| q.id == "auto"));
        assert!(presets.iter().any(|q| q.id == "1080p"));
    }
}
