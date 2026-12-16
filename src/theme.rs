//! Grayman visual design tokens for f4lk-wm surfaces and status UI.
//!
//! These are presentation defaults only; they do not alter compositor policy.

/// 24-bit RGB color, encoded as 0xRRGGBB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color(pub u32);

impl Color {
    pub const fn rgb(self) -> (u8, u8, u8) {
        (
            ((self.0 >> 16) & 0xff) as u8,
            ((self.0 >> 8) & 0xff) as u8,
            (self.0 & 0xff) as u8,
        )
    }
}

/// Semantic palette for the Grayman theme.
pub mod grayman {
    use super::Color;

    pub const BACKGROUND: Color = Color(0x17191c);
    pub const SURFACE: Color = Color(0x202328);
    pub const SURFACE_RAISED: Color = Color(0x292d33);
    pub const BORDER: Color = Color(0x3b4149);
    pub const TEXT: Color = Color(0xd0d3d7);
    pub const TEXT_MUTED: Color = Color(0x9299a2);
    pub const ACCENT: Color = Color(0x8796a5);
    pub const FOCUS: Color = Color(0xb0bac4);
    pub const WARNING: Color = Color(0xb59b70);
    pub const ERROR: Color = Color(0xb77d7d);
    pub const SUCCESS: Color = Color(0x8fa995);
}

#[cfg(test)]
mod tests {
    use super::{Color, grayman};

    #[test]
    fn palette_uses_valid_24_bit_rgb_values() {
        let colors = [
            grayman::BACKGROUND,
            grayman::SURFACE,
            grayman::SURFACE_RAISED,
            grayman::BORDER,
            grayman::TEXT,
            grayman::TEXT_MUTED,
            grayman::ACCENT,
            grayman::FOCUS,
            grayman::WARNING,
            grayman::ERROR,
            grayman::SUCCESS,
        ];
        assert!(colors.iter().all(|color| color.0 <= 0x00ff_ffff));
        assert_eq!(Color(0x123456).rgb(), (0x12, 0x34, 0x56));
    }

    #[test]
    fn grayman_palette_is_neutral_and_muted() {
        assert_eq!(grayman::BACKGROUND, Color(0x17191c));
        assert_eq!(grayman::ACCENT, Color(0x8796a5));
        assert_eq!(grayman::TEXT_MUTED, Color(0x9299a2));
    }
}
