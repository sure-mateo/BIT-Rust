//! Slider Component

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;

/// Slider component
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Slider {
    pub theme: Arc<ThemeManager>,
    pub id: String,
    pub label: Option<String>,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub disabled: bool,
    pub show_value: bool,
    pub show_ticks: bool,
    pub ticks: Vec<f64>,
    pub on_change: Option<String>,
    pub on_release: Option<String>,
}

impl Slider {
    /// Create new slider
    pub fn new(theme: Arc<ThemeManager>, id: String) -> Self {
        Self {
            theme,
            id,
            label: None,
            value: 0.0,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            disabled: false,
            show_value: true,
            show_ticks: false,
            ticks: Vec::new(),
            on_change: None,
            on_release: None,
        }
    }

    /// Set label
    pub fn with_label(mut self, label: String) -> Self {
        self.label = Some(label);
        self
    }

    /// Set value
    pub fn with_value(mut self, value: f64) -> Self {
        self.value = value.clamp(self.min, self.max);
        self
    }

    /// Set range
    pub fn with_range(mut self, min: f64, max: f64, step: f64) -> Self {
        self.min = min;
        self.max = max;
        self.step = step;
        self.value = self.value.clamp(min, max);
        self
    }

    /// Set disabled
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set show value
    pub fn with_show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// Set show ticks
    pub fn with_show_ticks(mut self, show: bool) -> Self {
        self.show_ticks = show;
        self
    }

    /// Set ticks
    pub fn with_ticks(mut self, ticks: Vec<f64>) -> Self {
        self.ticks = ticks;
        self
    }

    /// Set change handler
    pub fn on_change(mut self, action: String) -> Self {
        self.on_change = Some(action);
        self
    }

    /// Set release handler
    pub fn on_release(mut self, action: String) -> Self {
        self.on_release = Some(action);
        self
    }

    /// Get percentage (0-100)
    pub fn percentage(&self) -> f64 {
        if self.max == self.min {
            0.0
        } else {
            ((self.value - self.min) / (self.max - self.min)) * 100.0
        }
    }

    /// Get CSS classes
    pub fn classes(&self) -> Vec<String> {
        let mut classes = vec!["slider".to_string()];
        if self.disabled {
            classes.push("slider-disabled".to_string());
        }
        if self.show_ticks {
            classes.push("slider-with-ticks".to_string());
        }
        classes
    }

    /// Render
    pub fn render(&self) -> SliderRenderData {
        SliderRenderData {
            id: self.id.clone(),
            label: self.label.clone(),
            value: self.value,
            min: self.min,
            max: self.max,
            step: self.step,
            percentage: self.percentage(),
            disabled: self.disabled,
            show_value: self.show_value,
            show_ticks: self.show_ticks,
            ticks: self.ticks.clone(),
            on_change: self.on_change.clone(),
            on_release: self.on_release.clone(),
            classes: self.classes(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Slider render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SliderRenderData {
    pub id: String,
    pub label: Option<String>,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub percentage: f64,
    pub disabled: bool,
    pub show_value: bool,
    pub show_ticks: bool,
    pub ticks: Vec<f64>,
    pub on_change: Option<String>,
    pub on_release: Option<String>,
    pub classes: Vec<String>,
    pub theme: crate::theme::SlintTheme,
}

/// Range slider (two handles)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RangeSlider {
    pub theme: Arc<ThemeManager>,
    pub id: String,
    pub label: Option<String>,
    pub min_value: f64,
    pub max_value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub disabled: bool,
    pub show_values: bool,
    pub on_change: Option<String>,
    pub on_release: Option<String>,
}

impl RangeSlider {
    pub fn new(theme: Arc<ThemeManager>, id: String) -> Self {
        Self {
            theme,
            id,
            label: None,
            min_value: 0.0,
            max_value: 100.0,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            disabled: false,
            show_values: true,
            on_change: None,
            on_release: None,
        }
    }

    pub fn with_label(mut self, label: String) -> Self {
        self.label = Some(label);
        self
    }

    pub fn with_values(mut self, min_value: f64, max_value: f64) -> Self {
        self.min_value = min_value.clamp(self.min, self.max);
        self.max_value = max_value.clamp(self.min, self.max);
        if self.min_value > self.max_value {
            std::mem::swap(&mut self.min_value, &mut self.max_value);
        }
        self
    }

    pub fn with_range(mut self, min: f64, max: f64, step: f64) -> Self {
        self.min = min;
        self.max = max;
        self.step = step;
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, action: String) -> Self {
        self.on_change = Some(action);
        self
    }

    pub fn on_release(mut self, action: String) -> Self {
        self.on_release = Some(action);
        self
    }

    pub fn min_percentage(&self) -> f64 {
        if self.max == self.min {
            0.0
        } else {
            ((self.min_value - self.min) / (self.max - self.min)) * 100.0
        }
    }

    pub fn max_percentage(&self) -> f64 {
        if self.max == self.min {
            0.0
        } else {
            ((self.max_value - self.min) / (self.max - self.min)) * 100.0
        }
    }

    pub fn render(&self) -> RangeSliderRenderData {
        RangeSliderRenderData {
            id: self.id.clone(),
            label: self.label.clone(),
            min_value: self.min_value,
            max_value: self.max_value,
            min: self.min,
            max: self.max,
            step: self.step,
            min_percentage: self.min_percentage(),
            max_percentage: self.max_percentage(),
            disabled: self.disabled,
            show_values: self.show_values,
            on_change: self.on_change.clone(),
            on_release: self.on_release.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// Range slider render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RangeSliderRenderData {
    pub id: String,
    pub label: Option<String>,
    pub min_value: f64,
    pub max_value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub min_percentage: f64,
    pub max_percentage: f64,
    pub disabled: bool,
    pub show_values: bool,
    pub on_change: Option<String>,
    pub on_release: Option<String>,
    pub theme: crate::theme::SlintTheme,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slider() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let slider = Slider::new(theme, "volume".to_string())
            .with_label("Volume".to_string())
            .with_value(50.0)
            .with_range(0.0, 100.0, 1.0);

        assert_eq!(slider.value, 50.0);
        assert_eq!(slider.percentage(), 50.0);
    }

    #[test]
    fn test_range_slider() {
        let theme = Arc::new(crate::theme::ThemeManager::new(crate::theme::Theme::dark()));
        let slider = RangeSlider::new(theme, "price".to_string())
            .with_values(20.0, 80.0)
            .with_range(0.0, 100.0, 1.0);

        assert_eq!(slider.min_value, 20.0);
        assert_eq!(slider.max_value, 80.0);
    }
}
