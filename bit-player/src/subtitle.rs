//! Subtitle Management

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use anyhow::Result;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use tracing::debug;
use uuid::Uuid;

use super::player_trait::SubtitleTrack;

/// Subtitle manager for handling external and internal subtitles
pub struct SubtitleManager {
    tracks: Arc<RwLock<HashMap<String, SubtitleTrack>>>,
    external_subtitles: Arc<RwLock<HashMap<String, ExternalSubtitle>>>,
    selected_track: Arc<RwLock<Option<String>>>,
    visible: Arc<RwLock<bool>>,
    font_config: FontConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalSubtitle {
    pub id: String,
    pub url: String,
    pub format: SubtitleFormat,
    pub language: String,
    pub name: String,
    pub hearing_impaired: bool,
    pub content: Option<String>, // Cached content
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SubtitleFormat {
    Srt,
    Vtt,
    Ass,
    Ssa,
    Sub,
    Txt,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontConfig {
    pub family: String,
    pub size: f32,
    pub color: String,
    pub outline_color: String,
    pub outline_width: f32,
    pub shadow_offset: f32,
    pub shadow_color: String,
    pub background: bool,
    pub background_color: String,
    pub background_opacity: f32,
}

impl Default for FontConfig {
    fn default() -> Self {
        Self {
            family: "Noto Sans".to_string(),
            size: 22.0,
            color: "#FFFFFF".to_string(),
            outline_color: "#000000".to_string(),
            outline_width: 2.0,
            shadow_offset: 1.0,
            shadow_color: "#000000".to_string(),
            background: true,
            background_color: "#000000".to_string(),
            background_opacity: 0.7,
        }
    }
}

impl SubtitleManager {
    /// Create new subtitle manager
    pub fn new() -> Self {
        Self {
            tracks: Arc::new(RwLock::new(HashMap::new())),
            external_subtitles: Arc::new(RwLock::new(HashMap::new())),
            selected_track: Arc::new(RwLock::new(None)),
            visible: Arc::new(RwLock::new(false)),
            font_config: FontConfig::default(),
        }
    }

    /// Add internal track (from media)
    pub fn add_track(&self, track: SubtitleTrack) {
        self.tracks.write().insert(track.id.clone(), track);
    }

    /// Add multiple tracks
    pub fn add_tracks(&self, tracks: Vec<SubtitleTrack>) {
        let mut map = self.tracks.write();
        for track in tracks {
            map.insert(track.id.clone(), track);
        }
    }

    /// Remove track
    pub fn remove_track(&self, track_id: &str) {
        self.tracks.write().remove(track_id);
        if self.selected_track.read().as_ref() == Some(&track_id.to_string()) {
            *self.selected_track.write() = None;
        }
    }

    /// Clear all tracks
    pub fn clear_tracks(&self) {
        self.tracks.write().clear();
        *self.selected_track.write() = None;
    }

    /// Get all tracks
    pub fn tracks(&self) -> Vec<SubtitleTrack> {
        self.tracks.read().values().cloned().collect()
    }

    /// Get track by ID
    pub fn get_track(&self, track_id: &str) -> Option<SubtitleTrack> {
        self.tracks.read().get(track_id).cloned()
    }

    /// Select track
    pub fn select_track(&self, track_id: Option<&str>) {
        *self.selected_track.write() = track_id.map(|s| s.to_string());
        if track_id.is_some() {
            *self.visible.write() = true;
        }
    }

    /// Get selected track
    pub fn selected_track(&self) -> Option<String> {
        self.selected_track.read().clone()
    }

    /// Get selected track object
    pub fn selected_track_obj(&self) -> Option<SubtitleTrack> {
        self.selected_track
            .read()
            .as_ref()
            .and_then(|id| self.tracks.read().get(id).cloned())
    }

    /// Set visibility
    pub fn set_visible(&self, visible: bool) {
        *self.visible.write() = visible;
        if !visible {
            *self.selected_track.write() = None;
        }
    }

    /// Toggle visibility
    pub fn toggle_visible(&self) -> bool {
        let mut visible = self.visible.write();
        *visible = !*visible;
        if !*visible {
            *self.selected_track.write() = None;
        }
        *visible
    }

    /// Check if visible
    pub fn is_visible(&self) -> bool {
        *self.visible.read()
    }

    /// Add external subtitle
    pub async fn add_external(
        &self,
        url: &str,
        language: &str,
        name: &str,
    ) -> Result<SubtitleTrack> {
        let format = Self::detect_format(url);
        let ext = ExternalSubtitle {
            id: format!("ext_{}", Uuid::now_v7()),
            url: url.to_string(),
            format,
            language: language.to_string(),
            name: name.to_string(),
            hearing_impaired: false,
            content: None,
        };

        let track = SubtitleTrack {
            id: ext.id.clone(),
            name: ext.name.clone(),
            language: ext.language.clone(),
            codec: format!("{:?}", ext.format),
            hearing_impaired: ext.hearing_impaired,
            selected: true,
            external: true,
            url: Some(ext.url.clone()),
        };

        self.external_subtitles.write().insert(ext.id.clone(), ext);
        self.tracks.write().insert(track.id.clone(), track.clone());

        // Auto-select if none selected
        if self.selected_track.read().is_none() {
            self.select_track(Some(&track.id));
        }

        Ok(track)
    }

    /// Remove external subtitle
    pub fn remove_external(&self, track_id: &str) {
        self.external_subtitles.write().remove(track_id);
        self.remove_track(track_id);
    }

    /// Download and cache external subtitle
    pub async fn cache_external(&self, track_id: &str) -> Result<String> {
        let mut ext_map = self.external_subtitles.write();
        if let Some(ext) = ext_map.get_mut(track_id) {
            if ext.content.is_some() {
                return Ok(ext.content.as_ref().unwrap().clone());
            }

            // Download
            let content = reqwest::get(&ext.url).await?.text().await?;
            ext.content = Some(content.clone());
            Ok(content)
        } else {
            Err(anyhow::anyhow!("External subtitle not found"))
        }
    }

    /// Parse subtitle content to cues
    pub fn parse_subtitle(
        &self,
        content: &str,
        format: SubtitleFormat,
    ) -> Result<Vec<SubtitleCue>> {
        match format {
            SubtitleFormat::Srt => Self::parse_srt(content),
            SubtitleFormat::Vtt => Self::parse_vtt(content),
            SubtitleFormat::Ass => Self::parse_ass(content),
            _ => Err(anyhow::anyhow!("Unsupported subtitle format")),
        }
    }

    /// Parse SRT format
    fn parse_srt(content: &str) -> Result<Vec<SubtitleCue>> {
        let mut cues = Vec::new();
        let blocks: Vec<&str> = content.split("\n\n").collect();

        for block in blocks {
            let lines: Vec<&str> = block.lines().collect();
            if lines.len() < 3 {
                continue;
            }

            // Parse timestamp line (line 1)
            let time_line = lines[1];
            let times: Vec<&str> = time_line.split(" --> ").collect();
            if times.len() != 2 {
                continue;
            }

            let start = Self::parse_srt_time(times[0].trim())?;
            let end = Self::parse_srt_time(times[1].trim())?;

            // Text lines (line 2+)
            let text = lines[2..].join("\n");

            cues.push(SubtitleCue {
                start,
                end,
                text,
                style: None,
            });
        }

        Ok(cues)
    }

    /// Parse VTT format
    fn parse_vtt(content: &str) -> Result<Vec<SubtitleCue>> {
        let mut cues = Vec::new();
        let lines: Vec<&str> = content.lines().collect();
        let mut i = 0;

        while i < lines.len() {
            let line = lines[i].trim();
            if line.contains(" --> ") {
                let times: Vec<&str> = line.split(" --> ").collect();
                if times.len() == 2 {
                    let start = Self::parse_vtt_time(times[0].trim())?;
                    let end = Self::parse_vtt_time(times[1].trim())?;

                    i += 1;
                    let mut text = String::new();
                    while i < lines.len() && !lines[i].trim().is_empty() {
                        if !text.is_empty() {
                            text.push('\n');
                        }
                        text.push_str(lines[i].trim());
                        i += 1;
                    }

                    cues.push(SubtitleCue {
                        start,
                        end,
                        text,
                        style: None,
                    });
                }
            }
            i += 1;
        }

        Ok(cues)
    }

    /// Parse ASS format (simplified)
    fn parse_ass(content: &str) -> Result<Vec<SubtitleCue>> {
        let mut cues = Vec::new();
        let lines: Vec<&str> = content.lines().collect();
        let mut in_events = false;

        for line in lines {
            if line.starts_with("[Events]") {
                in_events = true;
                continue;
            }

            if in_events && line.starts_with("Dialogue:") {
                // Format: Dialogue: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
                let parts: Vec<&str> = line[9..].splitn(10, ',').collect();
                if parts.len() >= 10 {
                    let start = Self::parse_ass_time(parts[1].trim())?;
                    let end = Self::parse_ass_time(parts[2].trim())?;
                    let text = parts[9].replace("\\N", "\n");

                    cues.push(SubtitleCue {
                        start,
                        end,
                        text,
                        style: Some(parts[3].trim().to_string()),
                    });
                }
            }
        }

        Ok(cues)
    }

    /// Parse SRT time format (HH:MM:SS,mmm)
    fn parse_srt_time(time: &str) -> Result<f64> {
        let time = time.replace(',', ".");
        let parts: Vec<&str> = time.split(':').collect();
        if parts.len() != 3 {
            return Err(anyhow::anyhow!("Invalid SRT time format"));
        }

        let hours: f64 = parts[0].parse()?;
        let minutes: f64 = parts[1].parse()?;
        let seconds: f64 = parts[2].parse()?;

        Ok(hours * 3600.0 + minutes * 60.0 + seconds)
    }

    /// Parse VTT time format (HH:MM:SS.mmm)
    fn parse_vtt_time(time: &str) -> Result<f64> {
        let parts: Vec<&str> = time.split(':').collect();
        if parts.len() != 3 {
            return Err(anyhow::anyhow!("Invalid VTT time format"));
        }

        let hours: f64 = parts[0].parse()?;
        let minutes: f64 = parts[1].parse()?;
        let seconds: f64 = parts[2].parse()?;

        Ok(hours * 3600.0 + minutes * 60.0 + seconds)
    }

    /// Parse ASS time format (H:MM:SS.cc)
    fn parse_ass_time(time: &str) -> Result<f64> {
        let parts: Vec<&str> = time.split(':').collect();
        if parts.len() != 3 {
            return Err(anyhow::anyhow!("Invalid ASS time format"));
        }

        let hours: f64 = parts[0].parse()?;
        let minutes: f64 = parts[1].parse()?;
        let seconds: f64 = parts[2].parse()?;

        Ok(hours * 3600.0 + minutes * 60.0 + seconds)
    }

    /// Detect subtitle format from URL
    fn detect_format(url: &str) -> SubtitleFormat {
        let ext = url.split('.').last().unwrap_or("").to_lowercase();
        match ext.as_str() {
            "srt" => SubtitleFormat::Srt,
            "vtt" => SubtitleFormat::Vtt,
            "ass" => SubtitleFormat::Ass,
            "ssa" => SubtitleFormat::Ssa,
            "sub" => SubtitleFormat::Sub,
            _ => SubtitleFormat::Srt,
        }
    }

    /// Get font config
    pub fn font_config(&self) -> &FontConfig {
        &self.font_config
    }

    /// Set font config
    pub fn set_font_config(&mut self, config: FontConfig) {
        self.font_config = config;
    }

    /// Get current subtitle cue at position
    pub fn get_cue_at(&self, position: f64, format: SubtitleFormat) -> Option<SubtitleCue> {
        if let Some(track_id) = self.selected_track.read().as_ref() {
            if let Some(ext) = self.external_subtitles.read().get(track_id) {
                if let Some(content) = &ext.content {
                    if let Ok(cues) = self.parse_subtitle(content, format) {
                        return cues
                            .into_iter()
                            .find(|c| c.start <= position && c.end >= position);
                    }
                }
            }
        }
        None
    }
}

/// Subtitle cue (single subtitle entry)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleCue {
    pub start: f64,
    pub end: f64,
    pub text: String,
    pub style: Option<String>,
}

impl Default for SubtitleManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_srt_time() {
        assert_eq!(
            SubtitleManager::parse_srt_time("00:00:01,500").unwrap(),
            1.5
        );
        assert_eq!(
            SubtitleManager::parse_srt_time("00:01:30,000").unwrap(),
            90.0
        );
        assert_eq!(
            SubtitleManager::parse_srt_time("01:00:00,000").unwrap(),
            3600.0
        );
    }

    #[test]
    fn test_parse_srt() {
        let srt = "1\n00:00:01,000 --> 00:00:04,000\nHello World\n\n2\n00:00:05,000 --> 00:00:08,000\nSecond line";
        let cues = SubtitleManager::parse_srt(srt).unwrap();
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].start, 1.0);
        assert_eq!(cues[0].end, 4.0);
        assert_eq!(cues[0].text, "Hello World");
    }

    #[test]
    fn test_detect_format() {
        assert_eq!(
            SubtitleManager::detect_format("sub.srt"),
            SubtitleFormat::Srt
        );
        assert_eq!(
            SubtitleManager::detect_format("sub.vtt"),
            SubtitleFormat::Vtt
        );
        assert_eq!(
            SubtitleManager::detect_format("sub.ass"),
            SubtitleFormat::Ass
        );
    }
}
