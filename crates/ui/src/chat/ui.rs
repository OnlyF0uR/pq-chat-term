// Chat UI renderer - Professional terminal interface

use crate::chat::message::{ChatState, MessageType};
use crate::renderer::{RectRenderer, TextRenderer};
use crate::theme::Theme;

pub struct ChatUI {
    theme: Theme,
    width: f32,
    height: f32,
}

impl ChatUI {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            theme: Theme::dark_professional(),
            width,
            height,
        }
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    pub fn render(
        &self,
        state: &ChatState,
        rect_renderer: &mut RectRenderer,
        text_renderer: &mut TextRenderer,
    ) {
        // Clear previous frame
        rect_renderer.clear();
        text_renderer.clear();

        // Render background
        self.render_background(rect_renderer);

        // Render header
        self.render_header(rect_renderer, text_renderer);

        // Render messages area
        self.render_messages(state, rect_renderer, text_renderer);

        // Render input box
        self.render_input(state, rect_renderer, text_renderer);

        // Render status bar
        self.render_status_bar(state, rect_renderer, text_renderer);
    }

    fn render_background(&self, rect_renderer: &mut RectRenderer) {
        rect_renderer.add_rect(
            0.0,
            0.0,
            self.width,
            self.height,
            self.theme.background.to_array(),
            self.width,
            self.height,
        );
    }

    fn render_header(&self, rect_renderer: &mut RectRenderer, text_renderer: &mut TextRenderer) {
        let header_height = 60.0;
        let border_width = 2.0;

        // Header background with border
        rect_renderer.add_bordered_rect(
            10.0,
            10.0,
            self.width - 20.0,
            header_height,
            self.theme.panel_background.to_array(),
            self.theme.border_active.to_array(),
            border_width,
            self.width,
            self.height,
        );

        // Title text
        let title = "[ SECURE TERMINAL ]";
        let title_x = 20.0;
        let title_y = 25.0;
        text_renderer.add_text(
            title,
            title_x,
            title_y,
            self.width,
            self.height,
            self.theme.text_accent.to_array(),
        );

        // Subtitle
        let subtitle = "ENCRYPTED COMMUNICATION CHANNEL";
        let subtitle_x = 20.0;
        let subtitle_y = 45.0;
        text_renderer.add_text(
            subtitle,
            subtitle_x,
            subtitle_y,
            self.width,
            self.height,
            self.theme.text_secondary.to_array(),
        );
    }

    fn render_messages(
        &self,
        state: &ChatState,
        rect_renderer: &mut RectRenderer,
        text_renderer: &mut TextRenderer,
    ) {
        let messages_top = 80.0;
        let messages_bottom = self.height - 120.0;
        let messages_height = messages_bottom - messages_top;
        let border_width = 2.0;

        // Messages panel background
        rect_renderer.add_bordered_rect(
            10.0,
            messages_top,
            self.width - 20.0,
            messages_height,
            self.theme.panel_background.to_array(),
            self.theme.border.to_array(),
            border_width,
            self.width,
            self.height,
        );

        // Render messages
        let padding = 15.0;
        let line_height = 20.0;
        let mut y_offset = messages_bottom - padding - line_height;

        // Render messages from bottom up (most recent at bottom)
        for message in state.messages.iter().rev() {
            if y_offset < messages_top + padding {
                break; // Don't render messages that would be above the panel
            }

            let color = match message.message_type {
                MessageType::Sent => self.theme.text_accent,
                MessageType::Received => self.theme.text_primary,
                MessageType::System => self.theme.text_secondary,
            };

            // Format message with timestamp and sender
            let prefix = match message.message_type {
                MessageType::System => format!("[SYS {}] ", message.format_timestamp()),
                MessageType::Sent => {
                    format!("[{} {}] YOU: ", message.format_timestamp(), message.sender)
                }
                MessageType::Received => {
                    format!("[{} {}] ", message.format_timestamp(), message.sender)
                }
            };

            let full_text = format!("{}{}", prefix, message.content);

            // Word wrap for long messages
            let max_chars = ((self.width - 50.0) / 8.0) as usize; // 8 is char width
            let lines = self.wrap_text(&full_text, max_chars);

            for line in lines.iter().rev() {
                let x = padding + 10.0;
                let y = y_offset;
                text_renderer.add_text(line, x, y, self.width, self.height, color.to_array());
                y_offset -= line_height;

                if y_offset < messages_top + padding {
                    break;
                }
            }

            y_offset -= 5.0; // Extra spacing between messages
        }

        // Render scroll indicator if needed
        if state.messages.len() > 20 {
            let scroll_text = "^ SCROLL ^";
            let x = self.width / 2.0 - 40.0;
            let y = messages_top + 5.0;
            text_renderer.add_text(
                scroll_text,
                x,
                y,
                self.width,
                self.height,
                self.theme.accent_dim.to_array(),
            );
        }
    }

    fn render_input(
        &self,
        state: &ChatState,
        rect_renderer: &mut RectRenderer,
        text_renderer: &mut TextRenderer,
    ) {
        let input_height = 60.0;
        let input_top = self.height - 110.0;
        let border_width = 2.0;

        // Input box background - active border when focused
        rect_renderer.add_bordered_rect(
            10.0,
            input_top,
            self.width - 20.0,
            input_height,
            self.theme.input_background.to_array(),
            self.theme.border_active.to_array(),
            border_width,
            self.width,
            self.height,
        );

        // Input prompt
        let prompt = "> ";
        let prompt_x = 20.0;
        let prompt_y = input_top + 20.0;
        text_renderer.add_text(
            prompt,
            prompt_x,
            prompt_y,
            self.width,
            self.height,
            self.theme.text_accent.to_array(),
        );

        // Input text
        let text_x = 36.0;
        let text_y = input_top + 20.0;

        // Add cursor
        let display_text = if state.input_text.is_empty() {
            "_".to_string()
        } else {
            format!("{}_", state.input_text)
        };

        text_renderer.add_text(
            &display_text,
            text_x,
            text_y,
            self.width,
            self.height,
            self.theme.text_primary.to_array(),
        );

        // Input hint
        let hint = "[ENTER] SEND | [ESC] CLEAR";
        let hint_x = 20.0;
        let hint_y = input_top + 42.0;
        text_renderer.add_text(
            hint,
            hint_x,
            hint_y,
            self.width,
            self.height,
            self.theme.text_secondary.to_array(),
        );
    }

    fn render_status_bar(
        &self,
        state: &ChatState,
        rect_renderer: &mut RectRenderer,
        text_renderer: &mut TextRenderer,
    ) {
        let status_height = 30.0;
        let status_top = self.height - 40.0;
        let border_width = 1.0;

        // Status bar background
        rect_renderer.add_bordered_rect(
            10.0,
            status_top,
            self.width - 20.0,
            status_height,
            self.theme.panel_background.to_array(),
            self.theme.border.to_array(),
            border_width,
            self.width,
            self.height,
        );

        // Status text
        let status = format!(
            "USER: {} | MESSAGES: {} | CONNECTED | ENCRYPTED",
            state.username,
            state.messages.len()
        );
        let x = 20.0;
        let y = status_top + 8.0;
        text_renderer.add_text(
            &status,
            x,
            y,
            self.width,
            self.height,
            self.theme.text_primary.to_array(),
        );
    }

    fn wrap_text(&self, text: &str, max_chars: usize) -> Vec<String> {
        let mut lines = Vec::new();
        let mut current_line = String::new();

        for word in text.split_whitespace() {
            if current_line.len() + word.len() + 1 > max_chars {
                if !current_line.is_empty() {
                    lines.push(current_line.clone());
                    current_line.clear();
                }
            }

            if !current_line.is_empty() {
                current_line.push(' ');
            }
            current_line.push_str(word);
        }

        if !current_line.is_empty() {
            lines.push(current_line);
        }

        if lines.is_empty() {
            lines.push(String::new());
        }

        lines
    }
}
