// Professional terminal color theme
// Dark, serious aesthetic for secure communication

#[derive(Debug, Clone, Copy)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self::new(r, g, b, 1.0)
    }

    pub fn to_wgpu(&self) -> wgpu::Color {
        wgpu::Color {
            r: self.r as f64,
            g: self.g as f64,
            b: self.b as f64,
            a: self.a as f64,
        }
    }

    pub fn to_array(&self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

pub struct Theme {
    // Background colors
    pub background: Color,
    pub panel_background: Color,
    pub input_background: Color,

    // Text colors
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_accent: Color,

    // Message colors
    pub message_sent: Color,
    pub message_received: Color,
    pub message_system: Color,

    // Border/accent colors
    pub border: Color,
    pub border_active: Color,
    pub accent: Color,
    pub accent_dim: Color,
}

impl Theme {
    pub fn dark_professional() -> Self {
        Self {
            // Very dark backgrounds - almost black
            background: Color::rgb(0.08, 0.08, 0.10),
            panel_background: Color::rgb(0.10, 0.10, 0.12),
            input_background: Color::rgb(0.12, 0.12, 0.15),

            // Light blue-white text for high contrast
            text_primary: Color::rgb(0.85, 0.90, 0.95),
            text_secondary: Color::rgb(0.50, 0.55, 0.60),
            text_accent: Color::rgb(0.40, 0.70, 1.0),

            // Subtle message colors
            message_sent: Color::rgb(0.15, 0.20, 0.30),
            message_received: Color::rgb(0.12, 0.15, 0.20),
            message_system: Color::rgb(0.15, 0.15, 0.20),

            // Blue accent borders
            border: Color::rgb(0.25, 0.30, 0.40),
            border_active: Color::rgb(0.40, 0.60, 0.90),
            accent: Color::rgb(0.40, 0.70, 1.0),
            accent_dim: Color::rgb(0.20, 0.35, 0.50),
        }
    }

    pub fn dark_amber() -> Self {
        Self {
            // Very dark backgrounds with warm tint
            background: Color::rgb(0.08, 0.08, 0.06),
            panel_background: Color::rgb(0.10, 0.10, 0.08),
            input_background: Color::rgb(0.12, 0.12, 0.10),

            // Warm amber/orange text
            text_primary: Color::rgb(1.0, 0.75, 0.40),
            text_secondary: Color::rgb(0.70, 0.55, 0.35),
            text_accent: Color::rgb(1.0, 0.65, 0.20),

            // Warm message colors
            message_sent: Color::rgb(0.20, 0.15, 0.10),
            message_received: Color::rgb(0.15, 0.12, 0.08),
            message_system: Color::rgb(0.18, 0.15, 0.10),

            // Amber borders
            border: Color::rgb(0.40, 0.30, 0.15),
            border_active: Color::rgb(1.0, 0.65, 0.20),
            accent: Color::rgb(1.0, 0.65, 0.20),
            accent_dim: Color::rgb(0.50, 0.35, 0.15),
        }
    }

    pub fn dark_mono() -> Self {
        Self {
            // Pure grayscale theme
            background: Color::rgb(0.05, 0.05, 0.05),
            panel_background: Color::rgb(0.08, 0.08, 0.08),
            input_background: Color::rgb(0.10, 0.10, 0.10),

            // White/gray text
            text_primary: Color::rgb(0.95, 0.95, 0.95),
            text_secondary: Color::rgb(0.55, 0.55, 0.55),
            text_accent: Color::rgb(0.80, 0.80, 0.80),

            // Gray message colors
            message_sent: Color::rgb(0.15, 0.15, 0.15),
            message_received: Color::rgb(0.12, 0.12, 0.12),
            message_system: Color::rgb(0.13, 0.13, 0.13),

            // Gray borders
            border: Color::rgb(0.25, 0.25, 0.25),
            border_active: Color::rgb(0.50, 0.50, 0.50),
            accent: Color::rgb(0.70, 0.70, 0.70),
            accent_dim: Color::rgb(0.35, 0.35, 0.35),
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark_professional()
    }
}
