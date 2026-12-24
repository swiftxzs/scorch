//! Binary `Compx` macro container.
//!
//! Recovered layout from `Macro::ExPortMacro` (0x418ac0) and
//! `Macro::InPortMacro` (0x418ee0):
//!
//! ```text
//! field(12)  "Compx"
//! field(48)  selected macro name
//! field(12)  header value (0xFE / 0xFD / 1..250, or 0xFF default)
//! u32        item count
//! repeated:
//!   QString  row text            (delay rows contain "ms", key rows don't)
//!   field    serialized QIcon    (omitted/empty in the replica)
//!   u32+1B   "0" / "1" marker    only when the row text has no "ms"
//! ```
//!
//! The original writes the last marker with `QDataStream::operator<<(const
//! char*)` but reads it back with `operator>>(QString&)` and compares the
//! result to U+3000. A one-byte string is invalid for QString in Qt 5, so an
//! original key-row import clears the string and misaligns the stream. This
//! reader accepts both encodings and reports the repair in `notes`.

use super::model::{HeaderMode, MAX_STEPS, MacroDoc, Step, parse_ms};

const MAGIC: &[u8; 5] = b"Compx";
/// Maximum total file size accepted when importing a macro file.
pub const MAX_IMPORT_BYTES: u64 = 4 * 1024 * 1024;
const MAX_FIELD_BYTES: usize = 256 * 1024;
const MAX_QSTRING_BYTES: usize = 1024;

pub struct CompxImport {
    pub mac: MacroDoc,
    #[cfg_attr(not(test), allow(dead_code))]
    pub notes: Vec<String>,
}

pub fn write(mac: &MacroDoc) -> Result<Vec<u8>, String> {
    if mac.steps.len() > MAX_STEPS {
        return Err(format!("macro exceeds {MAX_STEPS} steps; cannot export"));
    }
    let mut out = Vec::new();
    write_field(&mut out, &padded(MAGIC, 12));
    write_field(&mut out, &padded(&truncate_utf8(&mac.name, 48), 48));
    write_field(
        &mut out,
        &padded(format!("{}", mac.header_code()).as_bytes(), 12),
    );
    out.extend_from_slice(&(mac.steps.len() as u32).to_le_bytes());

    for step in &mac.steps {
        let text = step.stream_text();
        write_qstring(&mut out, &text);
        // QIcon slot: the original streams a real icon here. The replica
        // writes an empty field so the layout stays aligned.
        write_field(&mut out, &[]);
        if !step.is_delay() {
            // Deliberately mirrors the original encoder: const char* is a
            // 32-bit length followed by the raw byte.
            write_field(&mut out, &[if step.flag { b'1' } else { b'0' }]);
        }
    }
    Ok(out)
}

pub fn read(data: &[u8]) -> Result<CompxImport, String> {
    let mut pos = 0usize;
    let mut notes = Vec::new();

    let magic = take_field(data, &mut pos, "signature")?;
    if magic.len() != 12 || &magic[..5] != MAGIC {
        return Err("not a Compx container: signature does not start with \"Compx\"".to_owned());
    }

    let name_field = take_field(data, &mut pos, "macro name")?;
    if name_field.len() != 48 {
        notes.push(format!(
            "name field is {} bytes instead of 48; continuing",
            name_field.len()
        ));
    }
    let name = String::from_utf8_lossy(name_field)
        .trim_matches('\0')
        .trim()
        .to_owned();
    let name = if name.is_empty() {
        notes.push("container had no macro name; using \"Imported Macro\"".to_owned());
        "Imported Macro".to_owned()
    } else {
        name
    };

    let header_field = take_field(data, &mut pos, "header")?;
    if header_field.len() != 12 {
        notes.push(format!(
            "header field is {} bytes instead of 12; continuing",
            header_field.len()
        ));
    }
    let header_text = String::from_utf8_lossy(header_field)
        .trim_matches('\0')
        .trim()
        .to_owned();
    let header_code = header_text.parse::<u8>().unwrap_or_else(|_| {
        notes.push(format!(
            "header {header_text:?} is not an integer; falling back to 0xFF"
        ));
        0xFF
    });
    let (header, repeat) = HeaderMode::from_code(header_code);
    if !matches!(header_code, 0xFE | 0xFD | 0xFF | 1..=250) {
        notes.push(format!("unknown header code 0x{header_code:02X}"));
    }

    let count = take_u32(data, &mut pos, "item count")? as usize;
    if count > MAX_STEPS {
        return Err(format!("item count {count} is implausible; refusing"));
    }

    let mut steps = Vec::with_capacity(count.min(256));
    for item in 0..count {
        let text = read_qstring(data, &mut pos, item)?;
        // QIcon slot. Skip one length-prefixed field; an empty field is what
        // the replica writes and is also the common case for icon-less macros.
        let icon = take_field(data, &mut pos, "icon")?;
        if !icon.is_empty() {
            notes.push(format!(
                "row {item}: icon data ({} bytes) was skipped",
                icon.len()
            ));
        }

        let mut flag = false;
        // Match `Step::from_stream_text`'s delay detection so key tokens
        // containing "ms" and uppercase "MS" delays never desynchronise.
        if parse_ms(&text).is_none() {
            let marker = take_field(data, &mut pos, "key marker")?;
            match marker.len() {
                0 => {
                    notes.push(format!("row {item}: missing marker; defaulting to 0"));
                }
                1 => {
                    flag = marker[0] == b'1';
                }
                len if len.is_multiple_of(2) && len <= 64 => {
                    let units: Vec<u16> = marker
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                        .collect();
                    let decoded = String::from_utf16_lossy(&units);
                    let decoded = decoded.trim_end_matches('\0');
                    flag = decoded != "\u{3000}" && decoded != "0";
                    notes.push(format!(
                        "row {item}: legacy UTF-16 marker {decoded:?} repaired to {} ({len} bytes)",
                        flag as u8
                    ));
                }
                len => {
                    notes.push(format!(
                        "row {item}: marker has odd length {len}; treating as 0 (the original would desynchronise here)"
                    ));
                }
            }
        }

        match Step::from_stream_text(&text, flag) {
            Some(step) => steps.push(step),
            None => notes.push(format!("row {item}: empty text skipped")),
        }
    }

    if pos != data.len() {
        notes.push(format!("{} trailing bytes ignored", data.len() - pos));
    }

    Ok(CompxImport {
        mac: MacroDoc {
            name,
            header,
            repeat,
            steps,
        },
        notes,
    })
}

// ---------------------------------------------------------------------------
// Encoding primitives
// ---------------------------------------------------------------------------

fn padded(data: &[u8], len: usize) -> Vec<u8> {
    let mut out = vec![0u8; len];
    let n = data.len().min(len);
    out[..n].copy_from_slice(&data[..n]);
    out
}

fn truncate_utf8(text: &str, max: usize) -> Vec<u8> {
    let mut end = text.len().min(max);
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text.as_bytes()[..end].to_vec()
}

fn write_field(out: &mut Vec<u8>, data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(data);
}

fn write_qstring(out: &mut Vec<u8>, text: &str) {
    let units: Vec<u16> = text.encode_utf16().collect();
    out.extend_from_slice(&((units.len() * 2) as u32).to_le_bytes());
    for unit in units {
        out.extend_from_slice(&unit.to_le_bytes());
    }
}

fn take_u32(data: &[u8], pos: &mut usize, what: &str) -> Result<u32, String> {
    let end = pos
        .checked_add(4)
        .ok_or_else(|| format!("truncated {what}"))?;
    if end > data.len() {
        return Err(format!("truncated {what}"));
    }
    let value = u32::from_le_bytes([data[*pos], data[*pos + 1], data[*pos + 2], data[*pos + 3]]);
    *pos = end;
    Ok(value)
}

fn take_field<'a>(data: &'a [u8], pos: &mut usize, what: &str) -> Result<&'a [u8], String> {
    let len = take_u32(data, pos, what)? as usize;
    if len > MAX_FIELD_BYTES {
        return Err(format!("{what} length {len} is too large"));
    }
    let end = pos
        .checked_add(len)
        .ok_or_else(|| format!("{what} length overflow"))?;
    if end > data.len() {
        return Err(format!(
            "truncated {what}: need {len} bytes, {} left",
            data.len() - *pos
        ));
    }
    let slice = &data[*pos..end];
    *pos = end;
    Ok(slice)
}

fn read_qstring(data: &[u8], pos: &mut usize, item: usize) -> Result<String, String> {
    let len = take_u32(data, pos, &format!("row {item} string length"))? as usize;
    if len == u32::MAX as usize {
        return Ok(String::new());
    }
    if len > MAX_QSTRING_BYTES {
        return Err(format!("row {item}: string length {len} is too large"));
    }
    if !len.is_multiple_of(2) {
        return Err(format!("row {item}: odd UTF-16 byte length {len}"));
    }
    let end = pos
        .checked_add(len)
        .ok_or_else(|| format!("row {item}: string length overflow"))?;
    if end > data.len() {
        return Err(format!("row {item}: truncated string data"));
    }
    let units: Vec<u16> = data[*pos..end]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    *pos = end;
    let mut text = String::from_utf16_lossy(&units);
    while text.ends_with('\0') {
        text.pop();
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::macros::model::StepKind;

    fn sample() -> MacroDoc {
        let mut mac = MacroDoc::new("Compx Round Trip");
        mac.header = HeaderMode::Hold;
        mac.steps.push(Step::delay(120));
        mac.steps.push(Step {
            kind: StepKind::Key,
            key: "LShift".into(),
            hold_ms: 35,
            flag: true,
        });
        mac.steps.push(Step::delay(80));
        mac
    }

    #[test]
    fn round_trip() {
        let mac = sample();
        let bytes = write(&mac).unwrap();
        let back = read(&bytes).unwrap();
        assert_eq!(back.mac.name, "Compx Round Trip");
        assert_eq!(back.mac.header, HeaderMode::Hold);
        assert_eq!(back.mac.steps.len(), 3);
        assert_eq!(back.mac.steps[0].hold_ms, 120);
        assert_eq!(back.mac.steps[1].key, "LShift");
        assert!(back.mac.steps[1].flag);
        assert!(back.notes.is_empty(), "{:?}", back.notes);
    }

    #[test]
    fn round_trip_key_containing_ms() {
        let mut mac = MacroDoc::new("Ms Key");
        mac.steps.push(Step {
            kind: StepKind::Key,
            key: "NumMs".into(),
            hold_ms: 45,
            flag: true,
        });
        mac.steps.push(Step::delay(250));
        let bytes = write(&mac).unwrap();
        let back = read(&bytes).unwrap();
        assert_eq!(back.mac.steps.len(), 2);
        assert!(!back.mac.steps[0].is_delay());
        assert_eq!(back.mac.steps[0].key, "NumMs");
        assert_eq!(back.mac.steps[0].hold_ms, 45);
        assert!(back.mac.steps[0].flag);
        assert!(back.mac.steps[1].is_delay());
        assert_eq!(back.mac.steps[1].hold_ms, 250);
    }

    #[test]
    fn rejects_excessive_steps_on_write() {
        let mut mac = MacroDoc::new("Huge");
        mac.steps = vec![Step::delay(10); MAX_STEPS + 1];
        assert!(write(&mac).is_err());
    }

    #[test]
    fn rejects_other_files() {
        assert!(read(b"not a compx file").is_err());
    }

    #[test]
    fn reads_legacy_utf16_marker() {
        // End on the key row so its marker is the last field in the file.
        let mut mac = sample();
        mac.steps.pop();
        let mut bytes = write(&mac).unwrap();
        // Rewrite the final marker field from const-char* to UTF-16 "1".
        let tail = bytes.len() - 5;
        bytes.truncate(tail);
        bytes.extend_from_slice(&2u32.to_le_bytes());
        bytes.extend_from_slice(&('1' as u16).to_le_bytes());
        let back = read(&bytes).unwrap();
        assert!(back.mac.steps[1].flag);
        assert!(!back.notes.is_empty());
    }
}
