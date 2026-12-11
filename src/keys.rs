//! Key table recovered from `Macro::ByteToString` (0x417a70) in the original
//! 32-bit build. Names match the strings the binary compares against; codes are
//! the USB HID keyboard usage IDs the naming scheme corresponds to.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyGroup {
    Control,
    Letter,
    Digit,
    Function,
    Navigation,
    Numpad,
    Symbol,
}

impl KeyGroup {
    pub fn label(self) -> &'static str {
        match self {
            KeyGroup::Control => "CONTROL",
            KeyGroup::Letter => "LETTERS",
            KeyGroup::Digit => "DIGITS",
            KeyGroup::Function => "FUNCTION",
            KeyGroup::Navigation => "NAVIGATION",
            KeyGroup::Numpad => "NUMPAD",
            KeyGroup::Symbol => "SYMBOLS",
        }
    }
}

#[derive(Clone, Copy)]
pub struct KeyDef {
    pub name: &'static str,
    pub code: u16,
    pub group: KeyGroup,
}

const fn k(name: &'static str, code: u16, group: KeyGroup) -> KeyDef {
    KeyDef { name, code, group }
}

pub const KEYS: &[KeyDef] = &[
    // Control
    k("LShift", 0xE1, KeyGroup::Control),
    k("RShift", 0xE5, KeyGroup::Control),
    k("LCtrl", 0xE0, KeyGroup::Control),
    k("RCtrl", 0xE4, KeyGroup::Control),
    k("LAlt", 0xE2, KeyGroup::Control),
    k("RAlt", 0xE6, KeyGroup::Control),
    k("LWin", 0xE3, KeyGroup::Control),
    k("RWin", 0xE7, KeyGroup::Control),
    k("Space", 0x2C, KeyGroup::Control),
    k("Enter", 0x28, KeyGroup::Control),
    k("Esc", 0x29, KeyGroup::Control),
    k("Tab", 0x2B, KeyGroup::Control),
    k("BackSpace", 0x2A, KeyGroup::Control),
    k("CapsLock", 0x39, KeyGroup::Control),
    k("APPs", 0x65, KeyGroup::Control),
    k("Screen", 0x46, KeyGroup::Control),
    k("Scroll", 0x47, KeyGroup::Control),
    k("Pause", 0x48, KeyGroup::Control),
    k("NumLock", 0x53, KeyGroup::Control),
    // Letters
    k("A", 0x04, KeyGroup::Letter),
    k("B", 0x05, KeyGroup::Letter),
    k("C", 0x06, KeyGroup::Letter),
    k("D", 0x07, KeyGroup::Letter),
    k("E", 0x08, KeyGroup::Letter),
    k("F", 0x09, KeyGroup::Letter),
    k("G", 0x0A, KeyGroup::Letter),
    k("H", 0x0B, KeyGroup::Letter),
    k("I", 0x0C, KeyGroup::Letter),
    k("J", 0x0D, KeyGroup::Letter),
    k("K", 0x0E, KeyGroup::Letter),
    k("L", 0x0F, KeyGroup::Letter),
    k("M", 0x10, KeyGroup::Letter),
    k("N", 0x11, KeyGroup::Letter),
    k("O", 0x12, KeyGroup::Letter),
    k("P", 0x13, KeyGroup::Letter),
    k("Q", 0x14, KeyGroup::Letter),
    k("R", 0x15, KeyGroup::Letter),
    k("S", 0x16, KeyGroup::Letter),
    k("T", 0x17, KeyGroup::Letter),
    k("U", 0x18, KeyGroup::Letter),
    k("V", 0x19, KeyGroup::Letter),
    k("W", 0x1A, KeyGroup::Letter),
    k("X", 0x1B, KeyGroup::Letter),
    k("Y", 0x1C, KeyGroup::Letter),
    k("Z", 0x1D, KeyGroup::Letter),
    // Digits
    k("1", 0x1E, KeyGroup::Digit),
    k("2", 0x1F, KeyGroup::Digit),
    k("3", 0x20, KeyGroup::Digit),
    k("4", 0x21, KeyGroup::Digit),
    k("5", 0x22, KeyGroup::Digit),
    k("6", 0x23, KeyGroup::Digit),
    k("7", 0x24, KeyGroup::Digit),
    k("8", 0x25, KeyGroup::Digit),
    k("9", 0x26, KeyGroup::Digit),
    k("0", 0x27, KeyGroup::Digit),
    // Function
    k("F1", 0x3A, KeyGroup::Function),
    k("F2", 0x3B, KeyGroup::Function),
    k("F3", 0x3C, KeyGroup::Function),
    k("F4", 0x3D, KeyGroup::Function),
    k("F5", 0x3E, KeyGroup::Function),
    k("F6", 0x3F, KeyGroup::Function),
    k("F7", 0x40, KeyGroup::Function),
    k("F8", 0x41, KeyGroup::Function),
    k("F9", 0x42, KeyGroup::Function),
    k("F10", 0x43, KeyGroup::Function),
    k("F11", 0x44, KeyGroup::Function),
    k("F12", 0x45, KeyGroup::Function),
    // Navigation
    k("Insert", 0x49, KeyGroup::Navigation),
    k("Del", 0x4C, KeyGroup::Navigation),
    k("Home", 0x4A, KeyGroup::Navigation),
    k("End", 0x4D, KeyGroup::Navigation),
    k("PgUp", 0x4B, KeyGroup::Navigation),
    k("PgDn", 0x4E, KeyGroup::Navigation),
    k("Right", 0x4F, KeyGroup::Navigation),
    k("Left", 0x50, KeyGroup::Navigation),
    k("Down", 0x51, KeyGroup::Navigation),
    k("Up", 0x52, KeyGroup::Navigation),
    // Numpad
    k("Num/", 0x54, KeyGroup::Numpad),
    k("Num*", 0x55, KeyGroup::Numpad),
    k("Num-", 0x56, KeyGroup::Numpad),
    k("Num+", 0x57, KeyGroup::Numpad),
    k("Num0", 0x62, KeyGroup::Numpad),
    k("Num1", 0x59, KeyGroup::Numpad),
    k("Num2", 0x5A, KeyGroup::Numpad),
    k("Num3", 0x5B, KeyGroup::Numpad),
    k("Num4", 0x5C, KeyGroup::Numpad),
    k("Num5", 0x5D, KeyGroup::Numpad),
    k("Num6", 0x5E, KeyGroup::Numpad),
    k("Num7", 0x5F, KeyGroup::Numpad),
    k("Num8", 0x60, KeyGroup::Numpad),
    k("Num9", 0x61, KeyGroup::Numpad),
    k("Num.", 0x63, KeyGroup::Numpad),
    // Symbols
    k("`", 0x35, KeyGroup::Symbol),
    k("-", 0x2D, KeyGroup::Symbol),
    k("=", 0x2E, KeyGroup::Symbol),
    k("[", 0x2F, KeyGroup::Symbol),
    k("]", 0x30, KeyGroup::Symbol),
    k("\\", 0x31, KeyGroup::Symbol),
    k(";", 0x33, KeyGroup::Symbol),
    k("'", 0x34, KeyGroup::Symbol),
    k(",", 0x36, KeyGroup::Symbol),
    k(".", 0x37, KeyGroup::Symbol),
    k("/", 0x38, KeyGroup::Symbol),
];

pub fn find(name: &str) -> Option<&'static KeyDef> {
    KEYS.iter().find(|key| key.name.eq_ignore_ascii_case(name))
}

pub fn code_for(name: &str) -> Option<u16> {
    find(name).map(|key| key.code)
}

pub fn default_name() -> &'static str {
    "A"
}
