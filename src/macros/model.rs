use serde::{Deserialize, Serialize};

/// Maximum number of steps allowed in a macro across editor, `.ini`, and Compx formats.
pub const MAX_STEPS: usize = 10_000;

/// The three explicit checkbox codes seen in the original UI (`0xFE`, `0xFD`)
/// plus the default header byte and the 1..=250 spin-box value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HeaderMode {
    Default,
    Toggle,
    Hold,
    Repeat,
}

impl HeaderMode {
    pub fn label(self) -> &'static str {
        match self {
            HeaderMode::Default => "Default",
            HeaderMode::Toggle => "Toggle",
            HeaderMode::Hold => "Hold",
            HeaderMode::Repeat => "Repeat",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            HeaderMode::Default => "Runs the sequence once when triggered.",
            HeaderMode::Toggle => "Starts on press and loops until pressed again.",
            HeaderMode::Hold => "Loops while the assigned button is held down.",
            HeaderMode::Repeat => "Runs the sequence a fixed number of times (1–250).",
        }
    }

    pub fn code(self, repeat: u8) -> u8 {
        match self {
            HeaderMode::Default => 0xFF,
            HeaderMode::Toggle => 0xFE,
            HeaderMode::Hold => 0xFD,
            HeaderMode::Repeat => repeat.clamp(1, 250),
        }
    }

    pub fn from_code(code: u8) -> (HeaderMode, u8) {
        match code {
            0xFE => (HeaderMode::Toggle, 1),
            0xFD => (HeaderMode::Hold, 1),
            0xFF => (HeaderMode::Default, 1),
            1..=250 => (HeaderMode::Repeat, code),
            _ => (HeaderMode::Default, 1),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepKind {
    Delay,
    Key,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Step {
    pub kind: StepKind,
    /// Key token for `Key` rows; empty for delays.
    pub key: String,
    /// Wait time for delays, hold time for keys.
    pub hold_ms: u32,
    /// Trailing `0` / `1` marker on key rows.
    pub flag: bool,
}

impl Step {
    pub fn delay(ms: u32) -> Self {
        Self {
            kind: StepKind::Delay,
            key: String::new(),
            hold_ms: ms.clamp(1, 600_000),
            flag: false,
        }
    }

    pub fn key(name: &str) -> Self {
        Self {
            kind: StepKind::Key,
            key: sanitize_key(name),
            hold_ms: 40,
            flag: false,
        }
    }

    pub fn is_delay(&self) -> bool {
        self.kind == StepKind::Delay
    }

    pub fn action(&self) -> String {
        match self.kind {
            StepKind::Delay => "Delay".to_owned(),
            StepKind::Key => {
                if self.key.is_empty() {
                    "Key press".to_owned()
                } else {
                    format!("Key {}", self.key)
                }
            }
        }
    }

    pub fn detail(&self) -> String {
        match self.kind {
            StepKind::Delay => "timing row".to_owned(),
            StepKind::Key => format!("hold {} ms · marker {}", self.hold_ms, self.flag as u8),
        }
    }

    pub fn time_label(&self) -> String {
        format!("{} ms", self.hold_ms)
    }

    /// Line the original `SaveListDataB` writes for this row.
    pub fn ini_line(&self) -> String {
        match self.kind {
            StepKind::Delay => format!("{}ms", self.hold_ms),
            StepKind::Key => format!("{} {} {}", self.key, self.hold_ms, self.flag as u8),
        }
    }

    /// Text stored in the Compx stream. Delays must contain "ms"; key rows must
    /// not, because that substring selects the record layout in the original.
    pub fn stream_text(&self) -> String {
        match self.kind {
            StepKind::Delay => format!("{}ms", self.hold_ms),
            StepKind::Key => format!("{}|{}", self.key, self.hold_ms),
        }
    }

    pub fn from_stream_text(text: &str, flag: bool) -> Option<Self> {
        if let Some(ms) = parse_ms(text) {
            return Some(Self::delay(ms));
        }
        let (name, hold) = match text.split_once('|') {
            Some((name, hold)) => (name, hold.parse::<u32>().unwrap_or(40)),
            None => (text, 40),
        };
        let clean = sanitize_key(name);
        if clean.is_empty() {
            return None;
        }
        Some(Self {
            kind: StepKind::Key,
            key: clean,
            hold_ms: hold.clamp(1, 600_000),
            flag,
        })
    }
}

/// Strip control characters and whitespace from a key token so it cannot break
/// the line-oriented `.ini` format on save.
pub fn sanitize_key(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_control() && !c.is_whitespace())
        .take(32)
        .collect()
}

/// Parse a delay string (case-insensitive `"ms"`, e.g. `"120ms"` or `"120MS"`).
/// Strings containing `'|'` are key-row encodings (`"<key>|<hold_ms>"`) and are
/// never treated as delays even if the key token contains `"ms"`.
pub(crate) fn parse_ms(text: &str) -> Option<u32> {
    if text.contains('|') {
        return None;
    }
    let lower = text.to_ascii_lowercase();
    let idx = lower.find("ms")?;
    let head = lower[..idx].trim();
    let digits: String = head
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u32>().ok().map(|v| v.clamp(1, 600_000))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MacroDoc {
    pub name: String,
    pub header: HeaderMode,
    pub repeat: u8,
    pub steps: Vec<Step>,
}

impl MacroDoc {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            header: HeaderMode::Default,
            repeat: 1,
            steps: Vec::new(),
        }
    }

    pub fn header_code(&self) -> u8 {
        self.header.code(self.repeat)
    }

    pub fn total_ms(&self) -> u64 {
        self.steps
            .iter()
            .map(|s| if s.is_delay() { s.hold_ms as u64 } else { 0 })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_codes_round_trip() {
        for (mode, repeat) in [
            (HeaderMode::Default, 1),
            (HeaderMode::Toggle, 1),
            (HeaderMode::Hold, 1),
            (HeaderMode::Repeat, 12),
        ] {
            let (back, rep) = HeaderMode::from_code(mode.code(repeat));
            assert_eq!(back, mode);
            if mode == HeaderMode::Repeat {
                assert_eq!(rep, repeat);
            }
        }
    }

    #[test]
    fn stream_text_round_trip() {
        let delay = Step::delay(120);
        assert_eq!(delay.stream_text(), "120ms");
        assert_eq!(
            Step::from_stream_text(&delay.stream_text(), false)
                .unwrap()
                .hold_ms,
            120
        );

        let key = Step {
            kind: StepKind::Key,
            key: "LShift".into(),
            hold_ms: 35,
            flag: true,
        };
        assert!(!key.stream_text().contains("ms"));
        let back = Step::from_stream_text(&key.stream_text(), true).unwrap();
        assert_eq!(back.key, "LShift");
        assert_eq!(back.hold_ms, 35);
        assert!(back.flag);
    }
}
