//! TV Navigation (Focus-based)

use std::sync::Arc;

use anyhow::Result;
use tracing::debug;

use crate::theme::ThemeManager;
use crate::tv::TvScreen;

/// TV navigation with focus management
pub struct TvNavigation {
    pub theme: Arc<ThemeManager>,
    pub focus_stack: Vec<FocusItem>,
    pub current_focus: Option<String>,
    pub focusable_items: Vec<FocusItem>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FocusItem {
    pub id: String,
    pub screen: TvScreen,
    pub element_type: FocusElementType,
    pub position: (i32, i32), // row, column
    pub action: Option<String>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FocusElementType {
    Button,
    Card,
    ListItem,
    Tab,
    MenuItem,
    Input,
    Slider,
    Custom,
}

impl TvNavigation {
    /// Create new TV navigation
    pub fn new() -> Self {
        Self {
            theme: Arc::new(ThemeManager::new(crate::theme::Theme::dark())),
            focus_stack: Vec::new(),
            current_focus: None,
            focusable_items: Vec::new(),
        }
    }

    /// Set theme
    pub fn with_theme(mut self, theme: Arc<ThemeManager>) -> Self {
        self.theme = theme;
        self
    }

    /// Set focusable items for current screen
    pub fn set_focusable_items(&mut self, items: Vec<FocusItem>) {
        self.focusable_items = items;
        if let Some(first) = self.focusable_items.first() {
            self.set_focus(first.id.clone());
        }
    }

    /// Set focus to item
    pub fn set_focus(&mut self, id: String) {
        if self.focusable_items.iter().any(|i| i.id == id && i.enabled) {
            self.current_focus = Some(id);
        }
    }

    /// Get current focus
    pub fn current_focus(&self) -> Option<&FocusItem> {
        self.current_focus
            .as_ref()
            .and_then(|id| self.focusable_items.iter().find(|i| i.id == *id))
    }

    /// Move focus up
    pub fn move_up(&mut self) -> Option<String> {
        self.move_focus(0, -1)
    }

    /// Move focus down
    pub fn move_down(&mut self) -> Option<String> {
        self.move_focus(0, 1)
    }

    /// Move focus left
    pub fn move_left(&mut self) -> Option<String> {
        self.move_focus(-1, 0)
    }

    /// Move focus right
    pub fn move_right(&mut self) -> Option<String> {
        self.move_focus(1, 0)
    }

    /// Move focus by delta
    fn move_focus(&mut self, dx: i32, dy: i32) -> Option<String> {
        let current = self.current_focus()?;
        let (row, col) = current.position;

        // Find nearest item in direction
        let mut best: Option<&FocusItem> = None;
        let mut best_dist = i32::MAX;

        for item in &self.focusable_items {
            if !item.enabled {
                continue;
            }
            let (r, c) = item.position;

            let dr = r - row;
            let dc = c - col;

            // Check if in correct direction
            let in_direction = match (dx, dy) {
                (0, -1) => dr < 0 && dc.abs() <= 1,
                (0, 1) => dr > 0 && dc.abs() <= 1,
                (-1, 0) => dc < 0 && dr.abs() <= 1,
                (1, 0) => dc > 0 && dr.abs() <= 1,
                _ => false,
            };

            if in_direction {
                let dist = dr.abs() + dc.abs();
                if dist < best_dist {
                    best_dist = dist;
                    best = Some(item);
                }
            }
        }

        if let Some(item) = best {
            self.set_focus(item.id.clone());
            Some(item.action.clone().unwrap_or_default())
        } else {
            None
        }
    }

    /// Select focused item
    pub fn select(&self) -> Option<String> {
        self.current_focus().and_then(|f| f.action.clone())
    }

    /// Go back (pop focus stack)
    pub fn back(&mut self) -> Option<String> {
        if self.focus_stack.len() > 1 {
            self.focus_stack.pop();
            if let Some(prev) = self.focus_stack.last() {
                self.set_focus(prev.id.clone());
                Some(prev.action.clone().unwrap_or_default())
            } else {
                None
            }
        } else {
            None
        }
    }

    /// Go home
    pub fn home(&mut self) -> Option<String> {
        self.focus_stack.clear();
        if let Some(first) = self.focusable_items.first() {
            self.set_focus(first.id.clone());
            Some(first.action.clone().unwrap_or_default())
        } else {
            None
        }
    }

    /// Push new focus context
    pub fn push_context(&mut self, items: Vec<FocusItem>) {
        if let Some(current) = self.current_focus() {
            self.focus_stack.push(current.clone());
        }
        self.focusable_items = items;
        if let Some(first) = self.focusable_items.first() {
            self.set_focus(first.id.clone());
        }
    }

    /// Pop focus context
    pub fn pop_context(&mut self) -> Option<String> {
        if let Some(prev) = self.focus_stack.pop() {
            self.set_focus(prev.id.clone());
            Some(prev.action.clone().unwrap_or_default())
        } else {
            None
        }
    }

    /// Set screen focus
    pub fn set_focus(&mut self, screen: TvScreen) {
        // This would set up focus items for the screen
        debug!("Setting focus for screen: {:?}", screen);
    }

    /// Render navigation state
    pub fn render(&self) -> TvNavigationRenderData {
        TvNavigationRenderData {
            current_focus: self.current_focus.cloned(),
            focusable_items: self.focusable_items.clone(),
            focus_stack: self.focus_stack.clone(),
            theme: self.theme.current().to_slint(),
        }
    }
}

/// TV navigation render data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TvNavigationRenderData {
    pub current_focus: Option<FocusItem>,
    pub focusable_items: Vec<FocusItem>,
    pub focus_stack: Vec<FocusItem>,
    pub theme: crate::theme::SlintTheme,
}

impl Default for TvNavigation {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tv_navigation() {
        let nav = TvNavigation::new();
        nav.set_focusable_items(vec![
            FocusItem {
                id: "1".to_string(),
                screen: TvScreen::Home,
                element_type: FocusElementType::Button,
                position: (0, 0),
                action: Some("action1".to_string()),
                enabled: true,
            },
            FocusItem {
                id: "2".to_string(),
                screen: TvScreen::Home,
                element_type: FocusElementType::Button,
                position: (0, 1),
                action: Some("action2".to_string()),
                enabled: true,
            },
        ]);

        nav.set_focus("1".to_string());
        assert_eq!(nav.current_focus().map(|f| f.id.as_str()), Some("1"));
    }
}
