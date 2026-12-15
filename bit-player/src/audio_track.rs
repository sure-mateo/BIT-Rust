//! Audio Track Management

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::player_trait::AudioTrack;

/// Audio track manager
pub struct AudioTrackManager {
    tracks: Arc<RwLock<HashMap<String, AudioTrack>>>,
    selected_track: Arc<RwLock<Option<String>>>,
}

impl AudioTrackManager {
    /// Create new audio track manager
    pub fn new() -> Self {
        Self {
            tracks: Arc::new(RwLock::new(HashMap::new())),
            selected_track: Arc::new(RwLock::new(None)),
        }
    }

    /// Add track
    pub fn add_track(&self, track: AudioTrack) {
        self.tracks.write().insert(track.id.clone(), track);
    }

    /// Add multiple tracks
    pub fn add_tracks(&self, tracks: Vec<AudioTrack>) {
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
    pub fn tracks(&self) -> Vec<AudioTrack> {
        self.tracks.read().values().cloned().collect()
    }

    /// Get track by ID
    pub fn get_track(&self, track_id: &str) -> Option<AudioTrack> {
        self.tracks.read().get(track_id).cloned()
    }

    /// Select track
    pub fn select_track(&self, track_id: &str) {
        *self.selected_track.write() = Some(track_id.to_string());
    }

    /// Get selected track
    pub fn selected_track(&self) -> Option<String> {
        self.selected_track.read().clone()
    }

    /// Get selected track object
    pub fn selected_track_obj(&self) -> Option<AudioTrack> {
        self.selected_track
            .read()
            .as_ref()
            .and_then(|id| self.tracks.read().get(id).cloned())
    }

    /// Find track by language
    pub fn find_by_language(&self, language: &str) -> Option<AudioTrack> {
        self.tracks
            .read()
            .values()
            .find(|t| t.language.eq_ignore_ascii_case(language))
            .cloned()
    }

    /// Find track by codec
    pub fn find_by_codec(&self, codec: &str) -> Option<AudioTrack> {
        self.tracks
            .read()
            .values()
            .find(|t| t.codec.eq_ignore_ascii_case(codec))
            .cloned()
    }

    /// Get preferred track (based on language preference)
    pub fn preferred_track(&self, preferred_languages: &[String]) -> Option<AudioTrack> {
        let tracks = self.tracks.read();
        for lang in preferred_languages {
            if let Some(track) = tracks
                .values()
                .find(|t| t.language.eq_ignore_ascii_case(lang))
            {
                return Some(track.clone());
            }
        }
        // Fallback to first track
        tracks.values().next().cloned()
    }
}

impl Default for AudioTrackManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Audio track info (extended)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioTrackInfo {
    #[serde(flatten)]
    pub track: AudioTrack,
    pub layout: Option<String>,        // e.g., "5.1", "7.1", "stereo"
    pub sample_format: Option<String>, // e.g., "fltp", "s16p"
    pub bit_depth: Option<i32>,
    pub is_default: bool,
    pub is_forced: bool,
    pub is_hearing_impaired: bool,
    pub is_visual_impaired: bool,
    pub is_original: bool,
    pub is_commentary: bool,
    pub is_dub: bool,
}

impl AudioTrackInfo {
    /// Create from basic track
    pub fn from_track(track: AudioTrack) -> Self {
        Self {
            track,
            layout: None,
            sample_format: None,
            bit_depth: None,
            is_default: false,
            is_forced: false,
            is_hearing_impaired: false,
            is_visual_impaired: false,
            is_original: false,
            is_commentary: false,
            is_dub: false,
        }
    }

    /// Get display name
    pub fn display_name(&self) -> String {
        let mut parts = Vec::new();

        if self.track.name != self.track.language {
            parts.push(self.track.name.clone());
        }

        parts.push(self.track.language.to_uppercase());

        if let Some(layout) = &self.layout {
            parts.push(layout.clone());
        }

        if self.is_dub {
            parts.push("Dub".to_string());
        }

        if self.is_commentary {
            parts.push("Commentary".to_string());
        }

        if self.is_hearing_impaired {
            parts.push("HI".to_string());
        }

        parts.join(" • ")
    }
}

/// Audio language utilities
pub mod languages {
    /// Get language name from ISO 639-1 code
    pub fn language_name(code: &str) -> String {
        match code.to_lowercase().as_str() {
            "ar" => "Arabic".to_string(),
            "en" => "English".to_string(),
            "fr" => "French".to_string(),
            "es" => "Spanish".to_string(),
            "de" => "German".to_string(),
            "it" => "Italian".to_string(),
            "pt" => "Portuguese".to_string(),
            "ru" => "Russian".to_string(),
            "ja" => "Japanese".to_string(),
            "ko" => "Korean".to_string(),
            "zh" => "Chinese".to_string(),
            "hi" => "Hindi".to_string(),
            "tr" => "Turkish".to_string(),
            "nl" => "Dutch".to_string(),
            "pl" => "Polish".to_string(),
            "sv" => "Swedish".to_string(),
            "da" => "Danish".to_string(),
            "no" => "Norwegian".to_string(),
            "fi" => "Finnish".to_string(),
            "cs" => "Czech".to_string(),
            "hu" => "Hungarian".to_string(),
            "ro" => "Romanian".to_string(),
            "bg" => "Bulgarian".to_string(),
            "hr" => "Croatian".to_string(),
            "sk" => "Slovak".to_string(),
            "sl" => "Slovenian".to_string(),
            "et" => "Estonian".to_string(),
            "lv" => "Latvian".to_string(),
            "lt" => "Lithuanian".to_string(),
            "el" => "Greek".to_string(),
            "he" => "Hebrew".to_string(),
            "th" => "Thai".to_string(),
            "vi" => "Vietnamese".to_string(),
            "id" => "Indonesian".to_string(),
            "ms" => "Malay".to_string(),
            "tl" => "Tagalog".to_string(),
            "fa" => "Persian".to_string(),
            "ur" => "Urdu".to_string(),
            "bn" => "Bengali".to_string(),
            "ta" => "Tamil".to_string(),
            "te" => "Telugu".to_string(),
            "mr" => "Marathi".to_string(),
            "gu" => "Gujarati".to_string(),
            "kn" => "Kannada".to_string(),
            "ml" => "Malayalam".to_string(),
            "pa" => "Punjabi".to_string(),
            "or" => "Odia".to_string(),
            "as" => "Assamese".to_string(),
            _ => code.to_uppercase(),
        }
    }

    /// Get language native name
    pub fn language_native_name(code: &str) -> String {
        match code.to_lowercase().as_str() {
            "ar" => "العربية".to_string(),
            "en" => "English".to_string(),
            "fr" => "Français".to_string(),
            "es" => "Español".to_string(),
            "de" => "Deutsch".to_string(),
            "it" => "Italiano".to_string(),
            "pt" => "Português".to_string(),
            "ru" => "Русский".to_string(),
            "ja" => "日本語".to_string(),
            "ko" => "한국어".to_string(),
            "zh" => "中文".to_string(),
            "hi" => "हिन्दी".to_string(),
            "tr" => "Türkçe".to_string(),
            "nl" => "Nederlands".to_string(),
            "pl" => "Polski".to_string(),
            "sv" => "Svenska".to_string(),
            "da" => "Dansk".to_string(),
            "no" => "Norsk".to_string(),
            "fi" => "Suomi".to_string(),
            "cs" => "Čeština".to_string(),
            "hu" => "Magyar".to_string(),
            "ro" => "Română".to_string(),
            "bg" => "Български".to_string(),
            "hr" => "Hrvatski".to_string(),
            "sk" => "Slovenčina".to_string(),
            "sl" => "Slovenščina".to_string(),
            "et" => "Eesti".to_string(),
            "lv" => "Latviešu".to_string(),
            "lt" => "Lietuvių".to_string(),
            "el" => "Ελληνικά".to_string(),
            "he" => "עברית".to_string(),
            "th" => "ไทย".to_string(),
            "vi" => "Tiếng Việt".to_string(),
            "id" => "Bahasa Indonesia".to_string(),
            "ms" => "Bahasa Melayu".to_string(),
            "tl" => "Tagalog".to_string(),
            "fa" => "فارسی".to_string(),
            "ur" => "اردو".to_string(),
            "bn" => "বাংলা".to_string(),
            "ta" => "தமிழ்".to_string(),
            "te" => "తెలుగు".to_string(),
            "mr" => "मराठी".to_string(),
            "gu" => "ગુજરાતી".to_string(),
            "kn" => "ಕನ್ನಡ".to_string(),
            "ml" => "മലയാളം".to_string(),
            "pa" => "ਪੰਜਾਬੀ".to_string(),
            "or" => "ଓଡ଼ିଆ".to_string(),
            "as" => "অসমীয়া".to_string(),
            _ => code.to_uppercase(),
        }
    }
}

/// Audio codec utilities
pub mod codecs {
    /// Get codec display name
    pub fn codec_name(codec: &str) -> String {
        match codec.to_lowercase().as_str() {
            "aac" => "AAC".to_string(),
            "ac3" => "Dolby Digital (AC3)".to_string(),
            "eac3" => "Dolby Digital Plus (E-AC3)".to_string(),
            "truehd" => "Dolby TrueHD".to_string(),
            "dts" => "DTS".to_string(),
            "dts-hd" => "DTS-HD".to_string(),
            "dts-hd-ma" => "DTS-HD Master Audio".to_string(),
            "dts:x" => "DTS:X".to_string(),
            "mp3" => "MP3".to_string(),
            "flac" => "FLAC".to_string(),
            "opus" => "Opus".to_string(),
            "vorbis" => "Vorbis".to_string(),
            "pcm" => "PCM".to_string(),
            "alac" => "ALAC".to_string(),
            "wav" => "WAV".to_string(),
            "wma" => "WMA".to_string(),
            _ => codec.to_uppercase(),
        }
    }

    /// Check if codec is lossless
    pub fn is_lossless(codec: &str) -> bool {
        matches!(
            codec.to_lowercase().as_str(),
            "flac" | "alac" | "pcm" | "wav" | "truehd" | "dts-hd-ma"
        )
    }

    /// Check if codec is surround
    pub fn is_surround(codec: &str) -> bool {
        matches!(
            codec.to_lowercase().as_str(),
            "ac3" | "eac3" | "truehd" | "dts" | "dts-hd" | "dts-hd-ma" | "dts:x"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_track_manager() {
        let manager = AudioTrackManager::new();
        let track = AudioTrack {
            id: "track1".to_string(),
            name: "English".to_string(),
            language: "en".to_string(),
            codec: "aac".to_string(),
            channels: 2,
            sample_rate: 48000,
            bitrate: Some(128000),
            selected: false,
            external: false,
        };
        manager.add_track(track);
        assert_eq!(manager.tracks().len(), 1);
    }

    #[test]
    fn test_language_name() {
        assert_eq!(languages::language_name("en"), "English");
        assert_eq!(languages::language_name("ar"), "Arabic");
        assert_eq!(languages::language_name("xx"), "XX");
    }

    #[test]
    fn test_codec_name() {
        assert_eq!(codecs::codec_name("aac"), "AAC");
        assert_eq!(codecs::codec_name("eac3"), "Dolby Digital Plus (E-AC3)");
        assert_eq!(codecs::codec_name("unknown"), "UNKNOWN");
    }
}
