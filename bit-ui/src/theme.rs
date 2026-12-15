//! Theme System - Liquid Glass Implementation
//!
//! Implements iOS 26 Liquid Glass design language with dark mode support

use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::debug;

use super::{ThemeMode, UiDensity};

/// Complete theme definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub mode: ThemeMode,
    pub density: UiDensity,
    pub accent: AccentColor,
    pub colors: ColorScheme,
    pub spacing: SpacingSystem,
    pub typography: TypographySystem,
    pub effects: EffectsSystem,
    pub glass: GlassSystem,
    pub animation: AnimationSystem,
    pub breakpoints: BreakpointSystem,
}

impl Theme {
    /// Create default dark theme
    pub fn dark() -> Self {
        Self {
            name: "Dark".to_string(),
            mode: ThemeMode::Dark,
            density: UiDensity::Full,
            accent: AccentColor::cyan(),
            colors: ColorScheme::dark(),
            spacing: SpacingSystem::default(),
            typography: TypographySystem::default(),
            effects: EffectsSystem::default(),
            glass: GlassSystem::default(),
            animation: AnimationSystem::default(),
            breakpoints: BreakpointSystem::default(),
        }
    }

    /// Create default light theme
    pub fn light() -> Self {
        Self {
            name: "Light".to_string(),
            mode: ThemeMode::Light,
            density: UiDensity::Full,
            accent: AccentColor::cyan(),
            colors: ColorScheme::light(),
            spacing: SpacingSystem::default(),
            typography: TypographySystem::default(),
            effects: EffectsSystem::default(),
            glass: GlassSystem::default(),
            animation: AnimationSystem::default(),
            breakpoints: BreakpointSystem::default(),
        }
    }

    /// Create lite theme (reduced effects)
    pub fn lite() -> Self {
        let mut theme = Self::dark();
        theme.density = UiDensity::Lite;
        theme.effects.reduced_motion = true;
        theme.glass.intensity = 0.3;
        theme.animation.duration_multiplier = 0.5;
        theme
    }

    /// Get CSS variables for web/slint
    pub fn to_css_vars(&self) -> String {
        format!(
            r#"
:root {{
    /* Colors */
    --color-bg-primary: {};
    --color-bg-secondary: {};
    --color-bg-tertiary: {};
    --color-bg-hover: {};
    --color-bg-active: {};
    --color-text-primary: {};
    --color-text-secondary: {};
    --color-text-tertiary: {};
    --color-text-inverse: {};
    --color-border-primary: {};
    --color-border-secondary: {};
    --color-border-focus: {};
    --color-accent: {};
    --color-accent-hover: {};
    --color-accent-light: {};
    --color-success: {};
    --color-warning: {};
    --color-error: {};
    --color-info: {};

    /* Glass */
    --glass-bg: {};
    --glass-border: {};
    --glass-shadow: {};
    --glass-blur: {};
    --glass-intensity: {};

    /* Spacing */
    --space-xs: {}px;
    --space-sm: {}px;
    --space-md: {}px;
    --space-lg: {}px;
    --space-xl: {}px;
    --space-2xl: {}px;
    --space-3xl: {}px;

    /* Typography */
    --font-family: {};
    --font-size-xs: {}px;
    --font-size-sm: {}px;
    --font-size-md: {}px;
    --font-size-lg: {}px;
    --font-size-xl: {}px;
    --font-size-2xl: {}px;
    --font-size-3xl: {}px;
    --font-size-4xl: {}px;
    --font-weight-normal: {};
    --font-weight-medium: {};
    --font-weight-semibold: {};
    --font-weight-bold: {};

    /* Border Radius */
    --radius-xs: {}px;
    --radius-sm: {}px;
    --radius-md: {}px;
    --radius-lg: {}px;
    --radius-xl: {}px;
    --radius-2xl: {}px;
    --radius-full: 9999px;

    /* Shadows */
    --shadow-xs: {};
    --shadow-sm: {};
    --shadow-md: {};
    --shadow-lg: {};
    --shadow-xl: {};
    --shadow-glass: {};

    /* Transitions */
    --transition-fast: {}ms;
    --transition-normal: {}ms;
    --transition-slow: {}ms;
    --transition-slower: {}ms;
    --easing-standard: {};
    --easing-emphasized: {};
    --easing-decelerate: {};

    /* Z-Index */
    --z-dropdown: 100;
    --z-modal: 200;
    --z-tooltip: 300;
    --z-toast: 400;
    --z-player: 500;
}
"#,
            self.colors.bg_primary,
            self.colors.bg_secondary,
            self.colors.bg_tertiary,
            self.colors.bg_hover,
            self.colors.bg_active,
            self.colors.text_primary,
            self.colors.text_secondary,
            self.colors.text_tertiary,
            self.colors.text_inverse,
            self.colors.border_primary,
            self.colors.border_secondary,
            self.colors.border_focus,
            self.accent.hex,
            self.accent.hover_hex,
            self.accent.light_hex,
            self.colors.success,
            self.colors.warning,
            self.colors.error,
            self.colors.info,
            self.glass.background,
            self.glass.border,
            self.glass.shadow,
            self.glass.blur,
            self.glass.intensity,
            self.spacing.xs,
            self.spacing.sm,
            self.spacing.md,
            self.spacing.lg,
            self.spacing.xl,
            self.spacing.xxl,
            self.spacing.xxxl,
            self.typography.font_family,
            self.typography.size_xs,
            self.typography.size_sm,
            self.typography.size_md,
            self.typography.size_lg,
            self.typography.size_xl,
            self.typography.size_2xl,
            self.typography.size_3xl,
            self.typography.size_4xl,
            self.typography.weight_normal,
            self.typography.weight_medium,
            self.typography.weight_semibold,
            self.typography.weight_bold,
            self.spacing.radius_xs,
            self.spacing.radius_sm,
            self.spacing.radius_md,
            self.spacing.radius_lg,
            self.spacing.radius_xl,
            self.spacing.radius_2xl,
            self.effects.shadow_xs,
            self.effects.shadow_sm,
            self.effects.shadow_md,
            self.effects.shadow_lg,
            self.effects.shadow_xl,
            self.effects.shadow_glass,
            self.animation.fast,
            self.animation.normal,
            self.animation.slow,
            self.animation.slower,
            self.animation.easing_standard,
            self.animation.easing_emphasized,
            self.animation.easing_decelerate
        )
    }

    /// Get Slint-compatible theme
    pub fn to_slint(&self) -> SlintTheme {
        SlintTheme {
            bg_primary: self.colors.bg_primary.clone(),
            bg_secondary: self.colors.bg_secondary.clone(),
            bg_tertiary: self.colors.bg_tertiary.clone(),
            bg_hover: self.colors.bg_hover.clone(),
            bg_active: self.colors.bg_active.clone(),
            text_primary: self.colors.text_primary.clone(),
            text_secondary: self.colors.text_secondary.clone(),
            text_tertiary: self.colors.text_tertiary.clone(),
            text_inverse: self.colors.text_inverse.clone(),
            border_primary: self.colors.border_primary.clone(),
            border_secondary: self.colors.border_secondary.clone(),
            border_focus: self.colors.border_focus.clone(),
            accent: self.accent.hex.clone(),
            accent_hover: self.accent.hover_hex.clone(),
            accent_light: self.accent.light_hex.clone(),
            success: self.colors.success.clone(),
            warning: self.colors.warning.clone(),
            error: self.colors.error.clone(),
            info: self.colors.info.clone(),
            glass_bg: self.glass.background.clone(),
            glass_border: self.glass.border.clone(),
            glass_shadow: self.glass.shadow.clone(),
            glass_blur: self.glass.blur.clone(),
            glass_intensity: self.glass.intensity,
            spacing_xs: self.spacing.xs,
            spacing_sm: self.spacing.sm,
            spacing_md: self.spacing.md,
            spacing_lg: self.spacing.lg,
            spacing_xl: self.spacing.xl,
            spacing_2xl: self.spacing.xxl,
            spacing_3xl: self.spacing.xxxl,
            font_family: self.typography.font_family.clone(),
            font_size_xs: self.typography.size_xs,
            font_size_sm: self.typography.size_sm,
            font_size_md: self.typography.size_md,
            font_size_lg: self.typography.size_lg,
            font_size_xl: self.typography.size_xl,
            font_size_2xl: self.typography.size_2xl,
            font_size_3xl: self.typography.size_3xl,
            font_size_4xl: self.typography.size_4xl,
            font_weight_normal: self.typography.weight_normal,
            font_weight_medium: self.typography.weight_medium,
            font_weight_semibold: self.typography.weight_semibold,
            font_weight_bold: self.typography.weight_bold,
            radius_xs: self.spacing.radius_xs,
            radius_sm: self.spacing.radius_sm,
            radius_md: self.spacing.radius_md,
            radius_lg: self.spacing.radius_lg,
            radius_xl: self.spacing.radius_xl,
            radius_2xl: self.spacing.radius_2xl,
            shadow_xs: self.effects.shadow_xs.clone(),
            shadow_sm: self.effects.shadow_sm.clone(),
            shadow_md: self.effects.shadow_md.clone(),
            shadow_lg: self.effects.shadow_lg.clone(),
            shadow_xl: self.effects.shadow_xl.clone(),
            shadow_glass: self.effects.shadow_glass.clone(),
            transition_fast: self.animation.fast,
            transition_normal: self.animation.normal,
            transition_slow: self.animation.slow,
            transition_slower: self.animation.slower,
            easing_standard: self.animation.easing_standard.clone(),
            easing_emphasized: self.animation.easing_emphasized.clone(),
            easing_decelerate: self.animation.easing_decelerate.clone(),
        }
    }
}

/// Slint-compatible theme struct
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlintTheme {
    pub bg_primary: String,
    pub bg_secondary: String,
    pub bg_tertiary: String,
    pub bg_hover: String,
    pub bg_active: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub text_tertiary: String,
    pub text_inverse: String,
    pub border_primary: String,
    pub border_secondary: String,
    pub border_focus: String,
    pub accent: String,
    pub accent_hover: String,
    pub accent_light: String,
    pub success: String,
    pub warning: String,
    pub error: String,
    pub info: String,
    pub glass_bg: String,
    pub glass_border: String,
    pub glass_shadow: String,
    pub glass_blur: String,
    pub glass_intensity: f32,
    pub spacing_xs: u32,
    pub spacing_sm: u32,
    pub spacing_md: u32,
    pub spacing_lg: u32,
    pub spacing_xl: u32,
    pub spacing_2xl: u32,
    pub spacing_3xl: u32,
    pub font_family: String,
    pub font_size_xs: u32,
    pub font_size_sm: u32,
    pub font_size_md: u32,
    pub font_size_lg: u32,
    pub font_size_xl: u32,
    pub font_size_2xl: u32,
    pub font_size_3xl: u32,
    pub font_size_4xl: u32,
    pub font_weight_normal: u32,
    pub font_weight_medium: u32,
    pub font_weight_semibold: u32,
    pub font_weight_bold: u32,
    pub radius_xs: u32,
    pub radius_sm: u32,
    pub radius_md: u32,
    pub radius_lg: u32,
    pub radius_xl: u32,
    pub radius_2xl: u32,
    pub shadow_xs: String,
    pub shadow_sm: String,
    pub shadow_md: String,
    pub shadow_lg: String,
    pub shadow_xl: String,
    pub shadow_glass: String,
    pub transition_fast: u32,
    pub transition_normal: u32,
    pub transition_slow: u32,
    pub transition_slower: u32,
    pub easing_standard: String,
    pub easing_emphasized: String,
    pub easing_decelerate: String,
}

/// Accent color definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccentColor {
    pub name: String,
    pub hex: String,
    pub hover_hex: String,
    pub light_hex: String,
    pub rgb: (u8, u8, u8),
}

impl AccentColor {
    pub fn cyan() -> Self {
        Self {
            name: "Cyan".to_string(),
            hex: "#00d4ff".to_string(),
            hover_hex: "#00b8e6".to_string(),
            light_hex: "#4de8ff".to_string(),
            rgb: (0, 212, 255),
        }
    }

    pub fn blue() -> Self {
        Self {
            name: "Blue".to_string(),
            hex: "#007aff".to_string(),
            hover_hex: "#0062cc".to_string(),
            light_hex: "#4da3ff".to_string(),
            rgb: (0, 122, 255),
        }
    }

    pub fn purple() -> Self {
        Self {
            name: "Purple".to_string(),
            hex: "#af52de".to_string(),
            hover_hex: "#9933c4".to_string(),
            light_hex: "#c77ef0".to_string(),
            rgb: (175, 82, 222),
        }
    }

    pub fn pink() -> Self {
        Self {
            name: "Pink".to_string(),
            hex: "#ff2d92".to_string(),
            hover_hex: "#e61e7a".to_string(),
            light_hex: "#ff66b2".to_string(),
            rgb: (255, 45, 146),
        }
    }

    pub fn red() -> Self {
        Self {
            name: "Red".to_string(),
            hex: "#ff3b30".to_string(),
            hover_hex: "#e6342b".to_string(),
            light_hex: "#ff6b6b".to_string(),
            rgb: (255, 59, 48),
        }
    }

    pub fn orange() -> Self {
        Self {
            name: "Orange".to_string(),
            hex: "#ff9f0a".to_string(),
            hover_hex: "#e68a00".to_string(),
            light_hex: "#ffb340".to_string(),
            rgb: (255, 159, 10),
        }
    }

    pub fn yellow() -> Self {
        Self {
            name: "Yellow".to_string(),
            hex: "#ffcc00".to_string(),
            hover_hex: "#e6b800".to_string(),
            light_hex: "#ffd633".to_string(),
            rgb: (255, 204, 0),
        }
    }

    pub fn green() -> Self {
        Self {
            name: "Green".to_string(),
            hex: "#34c759".to_string(),
            hover_hex: "#2db54e".to_string(),
            light_hex: "#5cd678".to_string(),
            rgb: (52, 199, 89),
        }
    }

    pub fn mint() -> Self {
        Self {
            name: "Mint".to_string(),
            hex: "#00c7be".to_string(),
            hover_hex: "#00b0a7".to_string(),
            light_hex: "#33d4cc".to_string(),
            rgb: (0, 199, 190),
        }
    }

    pub fn from_hex(hex: &str) -> Self {
        let hex = hex.trim_start_matches('#');
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);

        // Generate hover (darker) and light (lighter) variants
        let hover_r = (r as f32 * 0.8) as u8;
        let hover_g = (g as f32 * 0.8) as u8;
        let hover_b = (b as f32 * 0.8) as u8;

        let light_r = ((r as f32 * 0.3) + 255.0 * 0.7) as u8;
        let light_g = ((g as f32 * 0.3) + 255.0 * 0.7) as u8;
        let light_b = ((b as f32 * 0.3) + 255.0 * 0.7) as u8;

        Self {
            name: "Custom".to_string(),
            hex: format!("#{:02x}{:02x}{:02x}", r, g, b),
            hover_hex: format!("#{:02x}{:02x}{:02x}", hover_r, hover_g, hover_b),
            light_hex: format!("#{:02x}{:02x}{:02x}", light_r, light_g, light_b),
            rgb: (r, g, b),
        }
    }
}

/// Color scheme
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorScheme {
    pub bg_primary: String,
    pub bg_secondary: String,
    pub bg_tertiary: String,
    pub bg_hover: String,
    pub bg_active: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub text_tertiary: String,
    pub text_inverse: String,
    pub border_primary: String,
    pub border_secondary: String,
    pub border_focus: String,
    pub success: String,
    pub warning: String,
    pub error: String,
    pub info: String,
}

impl ColorScheme {
    pub fn dark() -> Self {
        Self {
            bg_primary: "#06070a".to_string(),
            bg_secondary: "#0d0e13".to_string(),
            bg_tertiary: "#14151a".to_string(),
            bg_hover: "#1c1d23".to_string(),
            bg_active: "#24252c".to_string(),
            text_primary: "#ffffff".to_string(),
            text_secondary: "#a8adb5".to_string(),
            text_tertiary: "#6e717a".to_string(),
            text_inverse: "#06070a".to_string(),
            border_primary: "#1c1d23".to_string(),
            border_secondary: "#24252c".to_string(),
            border_focus: "#00d4ff".to_string(),
            success: "#34c759".to_string(),
            warning: "#ff9f0a".to_string(),
            error: "#ff3b30".to_string(),
            info: "#00d4ff".to_string(),
        }
    }

    pub fn light() -> Self {
        Self {
            bg_primary: "#ffffff".to_string(),
            bg_secondary: "#f5f5f7".to_string(),
            bg_tertiary: "#e8e8ed".to_string(),
            bg_hover: "#dcdcde".to_string(),
            bg_active: "#d1d1d6".to_string(),
            text_primary: "#06070a".to_string(),
            text_secondary: "#57585c".to_string(),
            text_tertiary: "#919296".to_string(),
            text_inverse: "#ffffff".to_string(),
            border_primary: "#d1d1d6".to_string(),
            border_secondary: "#c6c6cb".to_string(),
            border_focus: "#007aff".to_string(),
            success: "#30d158".to_string(),
            warning: "#ff9f0a".to_string(),
            error: "#ff453a".to_string(),
            info: "#007aff".to_string(),
        }
    }
}

/// Spacing system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpacingSystem {
    pub xs: u32,
    pub sm: u32,
    pub md: u32,
    pub lg: u32,
    pub xl: u32,
    pub xxl: u32,
    pub xxxl: u32,
    pub radius_xs: u32,
    pub radius_sm: u32,
    pub radius_md: u32,
    pub radius_lg: u32,
    pub radius_xl: u32,
    pub radius_2xl: u32,
}

impl Default for SpacingSystem {
    fn default() -> Self {
        Self {
            xs: 4,
            sm: 8,
            md: 16,
            lg: 24,
            xl: 32,
            xxl: 48,
            xxxl: 64,
            radius_xs: 4,
            radius_sm: 8,
            radius_md: 12,
            radius_lg: 16,
            radius_xl: 24,
            radius_2xl: 32,
        }
    }
}

/// Typography system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypographySystem {
    pub font_family: String,
    pub size_xs: u32,
    pub size_sm: u32,
    pub size_md: u32,
    pub size_lg: u32,
    pub size_xl: u32,
    pub size_2xl: u32,
    pub size_3xl: u32,
    pub size_4xl: u32,
    pub weight_normal: u32,
    pub weight_medium: u32,
    pub weight_semibold: u32,
    pub weight_bold: u32,
    pub line_height_tight: f32,
    pub line_height_normal: f32,
    pub line_height_relaxed: f32,
}

impl Default for TypographySystem {
    fn default() -> Self {
        Self {
            font_family: "SF Pro Display, Inter, Noto Sans, system-ui, sans-serif".to_string(),
            size_xs: 11,
            size_sm: 13,
            size_md: 15,
            size_lg: 17,
            size_xl: 20,
            size_2xl: 24,
            size_3xl: 30,
            size_4xl: 36,
            weight_normal: 400,
            weight_medium: 500,
            weight_semibold: 600,
            weight_bold: 700,
            line_height_tight: 1.2,
            line_height_normal: 1.5,
            line_height_relaxed: 1.7,
        }
    }
}

/// Effects system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectsSystem {
    pub shadow_xs: String,
    pub shadow_sm: String,
    pub shadow_md: String,
    pub shadow_lg: String,
    pub shadow_xl: String,
    pub shadow_glass: String,
    pub reduced_motion: bool,
    pub high_contrast: bool,
}

impl Default for EffectsSystem {
    fn default() -> Self {
        Self {
            shadow_xs: "0 1px 2px rgba(0,0,0,0.3)".to_string(),
            shadow_sm: "0 1px 3px rgba(0,0,0,0.4), 0 1px 2px rgba(0,0,0,0.3)".to_string(),
            shadow_md: "0 4px 6px rgba(0,0,0,0.4), 0 2px 4px rgba(0,0,0,0.3)".to_string(),
            shadow_lg: "0 10px 15px rgba(0,0,0,0.4), 0 4px 6px rgba(0,0,0,0.3)".to_string(),
            shadow_xl: "0 20px 25px rgba(0,0,0,0.5), 0 10px 10px rgba(0,0,0,0.3)".to_string(),
            shadow_glass: "0 8px 32px rgba(0,0,0,0.5), 0 4px 16px rgba(0,0,0,0.3), inset 0 1px 0 rgba(255,255,255,0.1)".to_string(),
            reduced_motion: false,
            high_contrast: false,
        }
    }
}

/// Glass system (Liquid Glass)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlassSystem {
    pub background: String,
    pub border: String,
    pub shadow: String,
    pub blur: String,
    pub intensity: f32,
    pub specular: bool,
    pub refraction: bool,
    pub noise: bool,
}

impl Default for GlassSystem {
    fn default() -> Self {
        Self {
            background: "rgba(13, 14, 19, 0.72)".to_string(),
            border: "rgba(255, 255, 255, 0.08)".to_string(),
            shadow: "0 8px 32px rgba(0,0,0,0.5), 0 4px 16px rgba(0,0,0,0.3), inset 0 1px 0 rgba(255,255,255,0.1)".to_string(),
            blur: "blur(40px) saturate(180%)".to_string(),
            intensity: 0.8,
            specular: true,
            refraction: true,
            noise: true,
        }
    }
}

impl GlassSystem {
    /// Light theme glass
    pub fn light() -> Self {
        Self {
            background: "rgba(255, 255, 255, 0.72)".to_string(),
            border: "rgba(0, 0, 0, 0.08)".to_string(),
            shadow: "0 8px 32px rgba(0,0,0,0.12), 0 4px 16px rgba(0,0,0,0.08), inset 0 1px 0 rgba(255,255,255,0.5)".to_string(),
            blur: "blur(40px) saturate(180%)".to_string(),
            intensity: 0.8,
            specular: true,
            refraction: true,
            noise: true,
        }
    }

    /// Lite glass (reduced effects)
    pub fn lite() -> Self {
        Self {
            background: "rgba(13, 14, 19, 0.85)".to_string(),
            border: "rgba(255, 255, 255, 0.12)".to_string(),
            shadow: "0 4px 16px rgba(0,0,0,0.3)".to_string(),
            blur: "blur(20px)".to_string(),
            intensity: 0.4,
            specular: false,
            refraction: false,
            noise: false,
        }
    }
}

/// Animation system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationSystem {
    pub fast: u32,
    pub normal: u32,
    pub slow: u32,
    pub slower: u32,
    pub easing_standard: String,
    pub easing_emphasized: String,
    pub easing_decelerate: String,
    pub easing_spring: String,
    pub duration_multiplier: f32,
}

impl Default for AnimationSystem {
    fn default() -> Self {
        Self {
            fast: 150,
            normal: 250,
            slow: 350,
            slower: 500,
            easing_standard: "cubic-bezier(0.4, 0.0, 0.2, 1)".to_string(),
            easing_emphasized: "cubic-bezier(0.4, 0.0, 0.6, 1)".to_string(),
            easing_decelerate: "cubic-bezier(0.0, 0.0, 0.2, 1)".to_string(),
            easing_spring: "cubic-bezier(0.34, 1.56, 0.64, 1)".to_string(),
            duration_multiplier: 1.0,
        }
    }
}

/// Breakpoint system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreakpointSystem {
    pub xs: u32,
    pub sm: u32,
    pub md: u32,
    pub lg: u32,
    pub xl: u32,
    pub xxl: u32,
}

impl Default for BreakpointSystem {
    fn default() -> Self {
        Self {
            xs: 320,
            sm: 640,
            md: 768,
            lg: 1024,
            xl: 1280,
            xxl: 1536,
        }
    }
}

/// Liquid Glass effect renderer
pub struct LiquidGlass {
    theme: Arc<RwLock<Theme>>,
}

impl LiquidGlass {
    pub fn new(theme: Arc<RwLock<Theme>>) -> Self {
        Self { theme }
    }

    /// Generate glass CSS for element
    pub fn glass_css(&self, variant: GlassVariant) -> String {
        let theme = self.theme.read();
        let glass = &theme.glass;
        let intensity = glass.intensity;

        match variant {
            GlassVariant::Background => format!(
                "background: {}; backdrop-filter: {}; -webkit-backdrop-filter: {}; border: 1px solid {}; box-shadow: {};",
                glass.background, glass.blur, glass.blur, glass.border, glass.shadow
            ),
            GlassVariant::Card => format!(
                "background: {}; backdrop-filter: {}; -webkit-backdrop-filter: {}; border: 1px solid {}; box-shadow: {}; border-radius: {}px;",
                glass.background,
                glass.blur,
                glass.blur,
                glass.border,
                glass.shadow,
                theme.spacing.radius_lg
            ),
            GlassVariant::Overlay => format!(
                "background: {}; backdrop-filter: {}; -webkit-backdrop-filter: {}; border: 1px solid {}; box-shadow: {};",
                glass.background, glass.blur, glass.blur, glass.border, glass.shadow
            ),
            GlassVariant::Navigation => format!(
                "background: {}; backdrop-filter: {}; -webkit-backdrop-filter: {}; border-bottom: 1px solid {}; box-shadow: {};",
                glass.background,
                glass.blur,
                glass.blur,
                glass.border,
                "0 4px 24px rgba(0,0,0,0.4), inset 0 1px 0 rgba(255,255,255,0.1)"
            ),
            GlassVariant::Player => format!(
                "background: {}; backdrop-filter: {}; -webkit-backdrop-filter: {}; border: 1px solid {}; box-shadow: {};",
                "rgba(0,0,0,0.85)",
                glass.blur,
                glass.blur,
                glass.border,
                "0 16px 48px rgba(0,0,0,0.6), inset 0 1px 0 rgba(255,255,255,0.1)"
            ),
            GlassVariant::Button => format!(
                "background: {}; backdrop-filter: {}; -webkit-backdrop-filter: {}; border: 1px solid {}; box-shadow: {}; border-radius: {}px;",
                glass.background,
                glass.blur,
                glass.blur,
                glass.border,
                "0 2px 8px rgba(0,0,0,0.3), inset 0 1px 0 rgba(255,255,255,0.1)",
                theme.spacing.radius_md
            ),
            GlassVariant::Input => format!(
                "background: {}; backdrop-filter: {}; -webkit-backdrop-filter: {}; border: 1px solid {}; box-shadow: {}; border-radius: {}px;",
                "rgba(255,255,255,0.05)",
                glass.blur,
                glass.blur,
                glass.border,
                "inset 0 2px 4px rgba(0,0,0,0.3)",
                theme.spacing.radius_md
            ),
        }
    }

    /// Generate specular highlight CSS
    pub fn specular_css(&self) -> String {
        let theme = self.theme.read();
        if !theme.glass.specular {
            return String::new();
        }

        r#"
::before {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: linear-gradient(
        135deg,
        rgba(255,255,255,0.15) 0%,
        rgba(255,255,255,0.05) 30%,
        transparent 60%,
        rgba(255,255,255,0.02) 100%
    );
    pointer-events: none;
    z-index: 1;
}"#
        .to_string()
    }

    /// Generate noise texture CSS
    pub fn noise_css(&self) -> String {
        let theme = self.theme.read();
        if !theme.glass.noise {
            return String::new();
        }

        r#"
::after {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background-image: url("data:image/svg+xml,%3Csvg viewBox='0 0 256 256' xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='noise'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='4' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23noise)'/%3E%3C/svg%3E");
    opacity: 0.02;
    pointer-events: none;
    z-index: 2;
}"#.to_string()
    }
}

/// Glass variant
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlassVariant {
    Background,
    Card,
    Overlay,
    Navigation,
    Player,
    Button,
    Input,
}

/// Theme manager for runtime theme switching
pub struct ThemeManager {
    current: Arc<RwLock<Theme>>,
    listeners: Arc<RwLock<Vec<Box<dyn ThemeListener>>>>,
}

#[async_trait::async_trait]
pub trait ThemeListener: Send + Sync {
    async fn on_theme_changed(&self, theme: &Theme);
}

impl ThemeManager {
    pub fn new(theme: Theme) -> Self {
        Self {
            current: Arc::new(RwLock::new(theme)),
            listeners: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub fn current(&self) -> Theme {
        self.current.read().clone()
    }

    pub fn set_theme(&self, theme: Theme) {
        *self.current.write() = theme.clone();
        self.notify_listeners(&theme);
    }

    pub fn set_mode(&self, mode: ThemeMode) {
        let mut theme = self.current.write();
        theme.mode = mode;
        theme.colors = match mode {
            ThemeMode::Dark => ColorScheme::dark(),
            ThemeMode::Light => ColorScheme::light(),
            ThemeMode::System => ColorScheme::dark(), // Would detect system
        };
        theme.glass = match mode {
            ThemeMode::Light => GlassSystem::light(),
            _ => GlassSystem::default(),
        };
        let theme_clone = theme.clone();
        drop(theme);
        self.notify_listeners(&theme_clone);
    }

    pub fn set_density(&self, density: UiDensity) {
        let mut theme = self.current.write();
        theme.density = density;
        if density == UiDensity::Lite {
            theme.effects.reduced_motion = true;
            theme.glass.intensity = 0.3;
            theme.animation.duration_multiplier = 0.5;
        } else {
            theme.effects.reduced_motion = false;
            theme.glass.intensity = 0.8;
            theme.animation.duration_multiplier = 1.0;
        }
        let theme_clone = theme.clone();
        drop(theme);
        self.notify_listeners(&theme_clone);
    }

    pub fn set_accent(&self, accent: AccentColor) {
        let mut theme = self.current.write();
        theme.accent = accent;
        let theme_clone = theme.clone();
        drop(theme);
        self.notify_listeners(&theme_clone);
    }

    pub fn set_rtl(&self, rtl: bool) {
        let mut theme = self.current.write();
        theme.rtl_enabled = rtl;
        let theme_clone = theme.clone();
        drop(theme);
        self.notify_listeners(&theme_clone);
    }

    pub fn add_listener(&self, listener: Box<dyn ThemeListener>) {
        self.listeners.write().push(listener);
    }

    fn notify_listeners(&self, theme: &Theme) {
        let listeners = self.listeners.read().clone();
        for listener in listeners {
            let theme = theme.clone();
            tokio::spawn(async move {
                listener.on_theme_changed(&theme).await;
            });
        }
    }

    pub fn liquid_glass(&self) -> LiquidGlass {
        LiquidGlass::new(self.current.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_creation() {
        let theme = Theme::dark();
        assert_eq!(theme.mode, ThemeMode::Dark);
        assert!(!theme.colors.bg_primary.is_empty());
    }

    #[test]
    fn test_accent_colors() {
        let cyan = AccentColor::cyan();
        assert_eq!(cyan.hex, "#00d4ff");

        let custom = AccentColor::from_hex("#ff0000");
        assert_eq!(custom.hex, "#ff0000");
    }

    #[test]
    fn test_glass_css() {
        let theme = Theme::dark();
        let glass = LiquidGlass::new(std::sync::Arc::new(parking_lot::RwLock::new(theme)));
        let css = glass.glass_css(GlassVariant::Card);
        assert!(css.contains("backdrop-filter"));
        assert!(css.contains("blur"));
    }

    #[test]
    fn test_theme_manager() {
        let manager = ThemeManager::new(Theme::dark());
        assert_eq!(manager.current().mode, ThemeMode::Dark);

        manager.set_mode(ThemeMode::Light);
        assert_eq!(manager.current().mode, ThemeMode::Light);
    }
}
