// Message data structures and state management

use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageType {
    Sent,
    Received,
    System,
}

#[derive(Debug, Clone)]
pub struct Message {
    pub id: u64,
    pub content: String,
    pub timestamp: u64,
    pub sender: String,
    pub message_type: MessageType,
}

impl Message {
    pub fn new(content: String, sender: String, message_type: MessageType) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // Simple ID generation based on timestamp
        let id = timestamp;

        Self {
            id,
            content,
            timestamp,
            sender,
            message_type,
        }
    }

    pub fn sent(content: String, sender: String) -> Self {
        Self::new(content, sender, MessageType::Sent)
    }

    pub fn received(content: String, sender: String) -> Self {
        Self::new(content, sender, MessageType::Received)
    }

    pub fn system(content: String) -> Self {
        Self::new(content, "SYSTEM".to_string(), MessageType::System)
    }

    pub fn format_timestamp(&self) -> String {
        // Simple timestamp formatting (HH:MM:SS)
        let secs = self.timestamp % 86400;
        let hours = secs / 3600;
        let minutes = (secs % 3600) / 60;
        let seconds = secs % 60;
        format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
    }
}

pub struct ChatState {
    pub messages: Vec<Message>,
    pub input_text: String,
    pub scroll_offset: f32,
    pub username: String,
}

impl ChatState {
    pub fn new(username: String) -> Self {
        let mut state = Self {
            messages: Vec::new(),
            input_text: String::new(),
            scroll_offset: 0.0,
            username,
        };

        // Add welcome message
        state.add_message(Message::system(
            "Secure communication channel established".to_string(),
        ));
        state.add_message(Message::system("End-to-end encryption active".to_string()));
        state.add_message(Message::system(
            "Type your message and press Enter to send".to_string(),
        ));

        state
    }

    pub fn add_message(&mut self, message: Message) {
        self.messages.push(message);
        // Auto-scroll to bottom when new message arrives
        self.scroll_offset = 0.0;
    }

    pub fn send_message(&mut self) {
        if self.input_text.trim().is_empty() {
            return;
        }

        let content = self.input_text.clone();
        self.input_text.clear();

        // TODO: Actually send the message over the network
        println!("[TODO] Send message: {}", content);

        // Add to local messages
        let message = Message::sent(content, self.username.clone());
        self.add_message(message);

        // Simulate receiving a response (for demo purposes)
        // In a real app, this would come from the network
        // self.simulate_response();
    }

    pub fn input_char(&mut self, ch: char) {
        self.input_text.push(ch);
    }

    pub fn backspace(&mut self) {
        self.input_text.pop();
    }

    pub fn scroll_up(&mut self, amount: f32) {
        self.scroll_offset = (self.scroll_offset + amount).max(0.0);
    }

    pub fn scroll_down(&mut self, amount: f32) {
        self.scroll_offset = (self.scroll_offset - amount).max(0.0);
    }

    #[allow(dead_code)]
    fn simulate_response(&mut self) {
        // Demo: simulate receiving a message
        let responses = [
            "Message received.",
            "Acknowledged.",
            "Understood.",
            "Got it.",
        ];

        let idx = self.messages.len() % responses.len();
        let message = Message::received(responses[idx].to_string(), "AGENT_X".to_string());
        self.add_message(message);
    }
}
