//! Bài 04: Collections (Vec, HashMap) và Error Handling (Result, `?`).

use std::collections::HashMap;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum ParseConfigError {
    MissingSeparator(String),
    InvalidPort(String),
}

impl fmt::Display for ParseConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingSeparator(line) => write!(f, "missing '=' in line: {line}"),
            Self::InvalidPort(val) => write!(f, "invalid port number: {val}"),
        }
    }
}

impl std::error::Error for ParseConfigError {}

pub fn word_count(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    counts
}

pub fn parse_port_config(input: &str) -> Result<u16, ParseConfigError> {
    // `.lines()` tự động xử lý cả `\n` (Linux) và `\r\n` (Windows)
    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let (key, val) = trimmed
            .split_once('=')
            .ok_or_else(|| ParseConfigError::MissingSeparator(trimmed.to_string()))?;

        if key.trim() == "port" {
            let port = val
                .trim()
                .parse::<u16>()
                .map_err(|_| ParseConfigError::InvalidPort(val.trim().to_string()))?;
            return Ok(port);
        }
    }
    Err(ParseConfigError::InvalidPort(
        "missing port key".to_string(),
    ))
}

fn main() {
    println!("=== Lesson 04: Collections & Error Handling ===");

    let counts = word_count("Rust is fast and Rust is safe");
    println!("Word counts: {counts:?}");

    let cfg = "# sample config\nhost=localhost\nport=8080\n";
    match parse_port_config(cfg) {
        Ok(port) => println!("Parsed port: {port}"),
        Err(e) => eprintln!("Config error: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_count() {
        let counts = word_count("Hello world hello");
        assert_eq!(counts.get("hello"), Some(&2));
        assert_eq!(counts.get("world"), Some(&1));
    }

    #[test]
    fn test_parse_port_linux_and_windows_eol() {
        assert_eq!(parse_port_config("host=127.0.0.1\nport=3000\n"), Ok(3000));
        assert_eq!(
            parse_port_config("host=127.0.0.1\r\nport=8080\r\n"),
            Ok(8080)
        );
        assert!(matches!(
            parse_port_config("port=not_a_number"),
            Err(ParseConfigError::InvalidPort(_))
        ));
    }
}
