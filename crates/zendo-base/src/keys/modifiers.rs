//! The modifiers of a key or of a mouse event (ADR 0049, step K1): a set of flags with the values
//! of crossterm, so that the runtime converts them bit for bit.
use std::fmt;
use std::ops::{BitAnd, BitOr, BitOrAssign, Sub};

/// A set of modifiers: shift, control, alt, and the super, hyper and meta of the kitty keyboard
/// protocol.
#[derive(PartialOrd, PartialEq, Eq, Clone, Copy, Hash, Default)]
pub struct KeyModifiers(u8);

/// The name of each modifier, in the order of its bit.
const NAMES: [(KeyModifiers, &str); 6] = [
    (KeyModifiers::SHIFT, "SHIFT"),
    (KeyModifiers::CONTROL, "CONTROL"),
    (KeyModifiers::ALT, "ALT"),
    (KeyModifiers::SUPER, "SUPER"),
    (KeyModifiers::HYPER, "HYPER"),
    (KeyModifiers::META, "META"),
];

impl KeyModifiers {
    pub const SHIFT: KeyModifiers = KeyModifiers(0b0000_0001);
    pub const CONTROL: KeyModifiers = KeyModifiers(0b0000_0010);
    pub const ALT: KeyModifiers = KeyModifiers(0b0000_0100);
    pub const SUPER: KeyModifiers = KeyModifiers(0b0000_1000);
    pub const HYPER: KeyModifiers = KeyModifiers(0b0001_0000);
    pub const META: KeyModifiers = KeyModifiers(0b0010_0000);
    pub const NONE: KeyModifiers = KeyModifiers(0);

    pub const fn empty() -> KeyModifiers {
        KeyModifiers::NONE
    }

    /// The modifiers of the bits `bits`, as crossterm gives them; a bit of no modifier is dropped.
    pub const fn from_bits_truncate(bits: u8) -> KeyModifiers {
        KeyModifiers(bits & 0b0011_1111)
    }

    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Each modifier of `other` is in the set.
    pub const fn contains(self, other: KeyModifiers) -> bool {
        self.0 & other.0 == other.0
    }

    /// A modifier of `other` is in the set.
    pub const fn intersects(self, other: KeyModifiers) -> bool {
        self.0 & other.0 != 0
    }

    pub fn insert(&mut self, other: KeyModifiers) {
        self.0 |= other.0;
    }

    pub fn remove(&mut self, other: KeyModifiers) {
        self.0 &= !other.0;
    }

    /// Inserts `other` when `on`, else removes it.
    pub fn set(&mut self, other: KeyModifiers, on: bool) {
        if on {
            self.insert(other);
        } else {
            self.remove(other);
        }
    }
}

impl BitOr for KeyModifiers {
    type Output = KeyModifiers;
    fn bitor(self, other: KeyModifiers) -> KeyModifiers {
        KeyModifiers(self.0 | other.0)
    }
}

impl BitOrAssign for KeyModifiers {
    fn bitor_assign(&mut self, other: KeyModifiers) {
        self.0 |= other.0;
    }
}

impl BitAnd for KeyModifiers {
    type Output = KeyModifiers;
    fn bitand(self, other: KeyModifiers) -> KeyModifiers {
        KeyModifiers(self.0 & other.0)
    }
}

/// The modifiers of the set that `other` does not have.
impl Sub for KeyModifiers {
    type Output = KeyModifiers;
    fn sub(self, other: KeyModifiers) -> KeyModifiers {
        KeyModifiers(self.0 & !other.0)
    }
}

/// `KeyModifiers(SHIFT | CONTROL)`, and `KeyModifiers(0x0)` for none, as crossterm writes them.
impl fmt::Debug for KeyModifiers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<&str> = NAMES
            .iter()
            .filter(|(flag, _)| self.contains(*flag))
            .map(|(_, name)| *name)
            .collect();
        if names.is_empty() {
            return write!(f, "KeyModifiers({:#x})", self.0);
        }
        write!(f, "KeyModifiers({})", names.join(" | "))
    }
}
