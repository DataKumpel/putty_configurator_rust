use std::collections::VecDeque;

/// Terminal buffer to display output
pub struct TerminalBuffer {
    lines: VecDeque<String>,
    max_lines: usize,
    current_input: String,
}

impl TerminalBuffer {
    pub fn new(max_lines: usize) -> Self {
        Self {
            lines: VecDeque::with_capacity(max_lines),
            max_lines,
            current_input: String::new(),
        }
    }

    pub fn add_line(&mut self, line: String) {
        self.lines.push_back(line);
        if self.lines.len() > self.max_lines {
            self.lines.pop_front();
        }
    }

    pub fn add_output(&mut self, output: String) {
        for line in output.lines() {
            self.add_line(line.to_string());
        }
    }

    pub fn get_lines(&self) -> Vec<String> {
        self.lines.iter().cloned().collect()
    }

    pub fn set_input(&mut self, input: String) {
        self.current_input = input;
    }

    pub fn get_input(&self) -> &str {
        &self.current_input
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.current_input.clear();
    }

    pub fn clear_input(&mut self) {
        self.current_input.clear();
    }
}

impl Default for TerminalBuffer {
    fn default() -> Self {
        Self::new(1000)
    }
}

#[derive(Debug, Clone)]
pub enum TerminalMessage {
    InputChanged(String),
    SendPressed,
    DisconnectPressed,
}
