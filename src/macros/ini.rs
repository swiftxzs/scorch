//! Reader/writer for the line-oriented macro file the original stores next to
//! the executable. Recovered from `Macro::ReadListDataB` and
//! `Macro::SaveListDataB`:
//!
//! ```text
//! 255          <- macro header (0xFF default, 0xFE / 0xFD type flags, or 1..250)
//! 120ms        <- timing row, written verbatim
//! LShift 35 0  <- key row: <key> <hold-ms> <0|1> marker
//! 80ms
//! A 40 1
//! ```
//!
//! The original exports this through a `*.ini` file-name filter even though
//! there is no INI structure inside it. We keep the same extension.

use super::model::{HeaderMode, MacroDoc, Step, StepKind, sanitize_key};

const MAX_STEPS: usize = 10_000;

pub fn render(mac: &MacroDoc) -> String {
    let mut out = String::new();
    out.push_str(&format!("{}\n", mac.header_code()));
    for step in &mac.steps {
        out.push_str(&step.ini_line());
        out.push('\n');
    }
    out
}

pub fn parse(name: &str, text: &str) -> Result<MacroDoc, String> {
    let mut lines = text.lines().map(str::trim).peekable();
    let mut header_code = 0xFFu8;

    if let Some(&first) = lines.peek() {
        if first.is_empty() {
            // SaveListDataB writes an empty header when the header string is
            // empty; treat it as the default type rather than a step.
            lines.next();
        } else if let Ok(value) = first.parse::<u16>()
            && value <= u8::MAX as u16
        {
            header_code = value as u8;
            lines.next();
        }
    }

    let mut steps = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if steps.len() >= MAX_STEPS {
            return Err(format!("macro exceeds {MAX_STEPS} steps; refusing"));
        }
        if let Some(ms) = delay_line(line) {
            steps.push(Step::delay(ms));
            continue;
        }
        let mut fields = line.split_whitespace();
        let key = sanitize_key(fields.next().unwrap_or_default());
        if key.is_empty() {
            continue;
        }
        let hold = fields
            .next()
            .and_then(|raw| raw.parse::<u32>().ok())
            .unwrap_or(40)
            .clamp(1, 600_000);
        let flag = fields.next().is_some_and(|raw| raw == "1");
        steps.push(Step {
            kind: StepKind::Key,
            key,
            hold_ms: hold,
            flag,
        });
    }

    let (header, repeat) = HeaderMode::from_code(header_code);
    Ok(MacroDoc {
        name: name.to_owned(),
        header,
        repeat,
        steps,
    })
}

fn delay_line(line: &str) -> Option<u32> {
    let lower = line.to_ascii_lowercase();
    let body = lower.strip_suffix("ms")?;
    body.trim()
        .parse::<u32>()
        .ok()
        .map(|ms| ms.clamp(1, 600_000))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut mac = MacroDoc::new("Round Trip");
        mac.header = HeaderMode::Toggle;
        mac.steps.push(Step::delay(120));
        mac.steps.push(Step {
            kind: StepKind::Key,
            key: "LShift".into(),
            hold_ms: 35,
            flag: true,
        });
        mac.steps.push(Step::delay(80));

        let text = render(&mac);
        let back = parse("Round Trip", &text).unwrap();
        assert_eq!(back.header, HeaderMode::Toggle);
        assert_eq!(back.steps.len(), 3);
        assert_eq!(back.steps[1].key, "LShift");
        assert!(back.steps[1].flag);
        assert_eq!(back.steps[0].hold_ms, 120);
    }

    #[test]
    fn accepts_sparse_header() {
        let mac = parse("Sparse", "\n120ms\nA 40 0\n").unwrap();
        assert_eq!(mac.header, HeaderMode::Default);
        assert_eq!(mac.steps.len(), 2);
    }

    #[test]
    fn repeat_header() {
        let mac = parse("Repeat", "42\nA 40 0\n").unwrap();
        assert_eq!(mac.header, HeaderMode::Repeat);
        assert_eq!(mac.repeat, 42);
        assert_eq!(mac.header_code(), 42);
    }
}
