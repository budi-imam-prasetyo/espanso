use anyhow::{bail, ensure, Result};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{collections::BTreeSet, fmt, str::FromStr};

pub const MAX_ACTIONS: usize = 256;
pub const MAX_TEXT_CHARS: usize = 4096;
pub const MAX_DURATION_MS: u64 = 10_000;
pub const MAX_REPEAT: u16 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key(u32);

impl Key {
    pub fn keysym(self) -> u32 {
        self.0
    }
    pub fn is_modifier(self) -> bool {
        matches!(self.0, 0xffe1 | 0xffe3 | 0xffe9 | 0xffeb)
    }
    pub fn shift() -> Self {
        Self(0xffe1)
    }
    pub fn text_symbol(character: char) -> u32 {
        match character {
            '\n' => 0xff0d,
            '\t' => 0xff09,
            c if u32::from(c) <= 0xff => u32::from(c),
            c => 0x0100_0000 | u32::from(c),
        }
    }
}

impl FromStr for Key {
    type Err = anyhow::Error;
    fn from_str(value: &str) -> Result<Self> {
        let normalized = value.to_ascii_lowercase();
        let symbol = match normalized.as_str() {
            "ctrl" | "control" => 0xffe3,
            "alt" => 0xffe9,
            "shift" => 0xffe1,
            "super" | "meta" => 0xffeb,
            "enter" | "return" => 0xff0d,
            "tab" => 0xff09,
            "escape" | "esc" => 0xff1b,
            "backspace" => 0xff08,
            "delete" => 0xffff,
            "insert" => 0xff63,
            "space" => 0x20,
            "left" | "arrowleft" => 0xff51,
            "up" | "arrowup" => 0xff52,
            "right" | "arrowright" => 0xff53,
            "down" | "arrowdown" => 0xff54,
            "home" => 0xff50,
            "end" => 0xff57,
            "pageup" => 0xff55,
            "pagedown" => 0xff56,
            s if s.len() == 1 && s.as_bytes()[0].is_ascii_alphanumeric() => {
                u32::from(s.as_bytes()[0])
            }
            s if s.starts_with('f') => {
                let number: u32 = s[1..]
                    .parse()
                    .map_err(|_| anyhow::anyhow!("invalid function key"))?;
                ensure!(
                    (1..=24).contains(&number) && s == format!("f{number}"),
                    "function key must be F1 through F24"
                );
                0xffbd + number
            }
            _ => bail!(
                "unsupported key name; use a named navigation/modifier key, A–Z, 0–9, or F1–F24"
            ),
        };
        Ok(Self(symbol))
    }
}

impl Serialize for Key {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let name = match self.0 {
            0xffe3 => "Ctrl".to_owned(),
            0xffe9 => "Alt".to_owned(),
            0xffe1 => "Shift".to_owned(),
            0xffeb => "Super".to_owned(),
            0xff0d => "Enter".to_owned(),
            0xff09 => "Tab".to_owned(),
            0xff1b => "Escape".to_owned(),
            0xff08 => "Backspace".to_owned(),
            0xffff => "Delete".to_owned(),
            0xff63 => "Insert".to_owned(),
            0x20 => "Space".to_owned(),
            0xff51 => "Left".to_owned(),
            0xff52 => "Up".to_owned(),
            0xff53 => "Right".to_owned(),
            0xff54 => "Down".to_owned(),
            0xff50 => "Home".to_owned(),
            0xff57 => "End".to_owned(),
            0xff55 => "PageUp".to_owned(),
            0xff56 => "PageDown".to_owned(),
            symbol @ 0xffbe..=0xffd5 => format!("F{}", symbol - 0xffbd),
            symbol => char::from_u32(symbol)
                .ok_or_else(|| serde::ser::Error::custom("invalid key"))?
                .to_string(),
        };
        serializer.serialize_str(&name)
    }
}
impl<'de> Deserialize<'de> for Key {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Text { value: String },
    Key { key: Key },
    Shortcut { keys: Vec<Key> },
    Delay { milliseconds: u64 },
    KeyDown { key: Key },
    KeyUp { key: Key },
    Repeat { count: u16, actions: Vec<Action> },
}

// Plans can contain secrets. Neither diagnostics nor Debug may disclose text.
impl fmt::Debug for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text { value } => f
                .debug_struct("Text")
                .field("characters", &value.chars().count())
                .finish(),
            Self::Key { key } => f.debug_tuple("Key").field(key).finish(),
            Self::Shortcut { keys } => f.debug_tuple("Shortcut").field(keys).finish(),
            Self::Delay { milliseconds } => f.debug_tuple("Delay").field(milliseconds).finish(),
            Self::KeyDown { key } => f.debug_tuple("KeyDown").field(key).finish(),
            Self::KeyUp { key } => f.debug_tuple("KeyUp").field(key).finish(),
            Self::Repeat { count, .. } => f.debug_tuple("Repeat").field(count).finish(),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub actions: Vec<Action>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Plan {
    steps: Vec<Action>,
}
impl Plan {
    pub fn steps(&self) -> &[Action] {
        &self.steps
    }
    pub fn validate(actions: &[Action]) -> Result<Self> {
        fn flatten(
            actions: &[Action],
            depth: usize,
            out: &mut Vec<Action>,
            text_bytes: &mut usize,
        ) -> Result<()> {
            ensure!(depth <= 4, "repeat nesting exceeds four levels");
            ensure!(actions.len() <= MAX_ACTIONS, "too many actions");
            for action in actions {
                if let Action::Repeat { count, actions } = action {
                    ensure!(
                        (1..=MAX_REPEAT).contains(count),
                        "repeat count must be 1 through 20"
                    );
                    ensure!(!actions.is_empty(), "repeat body must not be empty");
                    for _ in 0..*count {
                        flatten(actions, depth + 1, out, text_bytes)?;
                    }
                } else {
                    ensure!(out.len() < MAX_ACTIONS, "expanded action count exceeds 256");
                    if let Action::Text { value } = action {
                        *text_bytes = text_bytes
                            .checked_add(value.len())
                            .ok_or_else(|| anyhow::anyhow!("text size overflow"))?;
                        ensure!(
                            *text_bytes <= MAX_TEXT_CHARS * 4,
                            "text exceeds bounded UTF-8 storage"
                        );
                    }
                    out.push(action.clone());
                }
            }
            Ok(())
        }
        let mut steps = Vec::new();
        flatten(actions, 0, &mut steps, &mut 0)?;
        ensure!(!steps.is_empty(), "actions must not be empty");
        let mut held = BTreeSet::new();
        let mut chars = 0;
        let mut delay = 0_u64;
        for action in &steps {
            match action {
                Action::Text { value } => {
                    ensure!(held.is_empty(), "text must not run while a key is held");
                    ensure!(
                        !value
                            .chars()
                            .any(|c| c.is_control() && c != '\n' && c != '\t'),
                        "text contains unsupported control characters"
                    );
                    chars += value.chars().count();
                    ensure!(chars <= MAX_TEXT_CHARS, "text exceeds 4096 characters");
                }
                Action::Key { key } => ensure!(!held.contains(key), "key is already held"),
                Action::Shortcut { keys } => {
                    ensure!(held.is_empty(), "shortcut must not overlap held keys");
                    ensure!(
                        (2..=5).contains(&keys.len()),
                        "shortcut requires 1–4 modifiers and one key"
                    );
                    ensure!(
                        keys[..keys.len() - 1].iter().all(|key| key.is_modifier())
                            && !keys[keys.len() - 1].is_modifier(),
                        "shortcut modifiers must precede exactly one non-modifier key"
                    );
                    ensure!(
                        keys.iter().collect::<BTreeSet<_>>().len() == keys.len(),
                        "shortcut contains duplicate keys"
                    );
                }
                Action::Delay { milliseconds } => {
                    delay = delay
                        .checked_add(*milliseconds)
                        .ok_or_else(|| anyhow::anyhow!("delay overflow"))?;
                    ensure!(
                        delay < MAX_DURATION_MS,
                        "total delay must be less than 10000 ms"
                    );
                }
                Action::KeyDown { key } => {
                    ensure!(held.insert(*key), "duplicate key_down");
                    ensure!(held.len() <= 8, "at most eight keys may be held");
                }
                Action::KeyUp { key } => {
                    ensure!(held.remove(key), "key_up without matching key_down");
                }
                Action::Repeat { .. } => unreachable!(),
            }
        }
        ensure!(held.is_empty(), "every key_down requires a matching key_up");
        Ok(Self { steps })
    }
}

pub fn deserialize_actions<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<Vec<Action>>, D::Error> {
    let value = Option::<serde_json::Value>::deserialize(d)?;
    value.map(serde_json::from_value).transpose().map_err(|_| {
        serde::de::Error::custom(
            "invalid automation action fields or key names; see automation schema",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(s: &str) -> Result<Plan> {
        let d: Document = serde_norway::from_str(s)?;
        Plan::validate(&d.actions)
    }
    #[test]
    fn aliases_and_function_keys() {
        assert_eq!("Ctrl".parse::<Key>().unwrap(), "Control".parse().unwrap());
        assert_eq!("Super".parse::<Key>().unwrap(), "Meta".parse().unwrap());
        assert!("F24".parse::<Key>().is_ok());
        assert!("F25".parse::<Key>().is_err());
        assert!("F01".parse::<Key>().is_err());
        assert!("RAW(12)".parse::<Key>().is_err());
    }
    #[test]
    fn parses_and_normalizes_workflow() {
        let p = parse("actions:\n- type: shortcut\n  keys: [Control, Shift, S]\n- type: delay\n  milliseconds: 10\n- type: text\n  value: 'é🙂'\n").unwrap();
        assert_eq!(p.steps().len(), 3);
        assert!(!format!("{p:?}").contains("é🙂"));
    }
    #[test]
    fn rejects_invalid_and_unsafe_sequences() {
        for s in [
            "actions: []",
            "actions: [{type: delay, milliseconds: 10000}]",
            "actions: [{type: key, key: bogus}]",
            "actions: [{type: key, key: A, typo: 1}]",
            "actions: [{type: shortcut, keys: [A, Ctrl]}]",
            "actions: [{type: shortcut, keys: [Ctrl, Ctrl, A]}]",
            "actions: [{type: key_down, key: Ctrl}]",
            "actions: [{type: key_up, key: Ctrl}]",
            "actions: [{type: repeat, count: 0, actions: []}]",
        ] {
            assert!(parse(s).is_err(), "accepted unsafe fixture");
        }
    }
    #[test]
    fn bounded_repeat_and_text() {
        let key = Action::Key {
            key: "Tab".parse().unwrap(),
        };
        assert_eq!(
            Plan::validate(&[Action::Repeat {
                count: 20,
                actions: vec![key.clone()]
            }])
            .unwrap()
            .steps()
            .len(),
            20
        );
        assert!(Plan::validate(&vec![key; MAX_ACTIONS + 1]).is_err());
        assert!(Plan::validate(&[Action::Text {
            value: "x".repeat(MAX_TEXT_CHARS + 1)
        }])
        .is_err());
    }
}
