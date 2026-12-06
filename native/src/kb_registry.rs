use serde_json::Value;
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KbModel {
    pub name: String,
    pub rows: u8,
    pub cols: u8,
}

fn registry() -> &'static Value {
    static R: OnceLock<Value> = OnceLock::new();
    R.get_or_init(|| serde_json::from_str(include_str!("../data/keyboard_registry.json")).unwrap_or(Value::Null))
}

pub fn resolve_keyboard(pid: u16) -> KbModel {
    let key = format!("{:04x}", pid);
    let entry = registry().get(&key);
    let name = entry
        .and_then(|e| e.get("n"))
        .and_then(|n| n.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| format!("ATK keyboard 0x{}", key));
    let dim = |i: usize| {
        entry
            .and_then(|e| e.get("m"))
            .and_then(|m| m.get(i))
            .and_then(|v| v.as_u64())
            .map(|v| v as u8)
    };
    KbModel { name, rows: dim(0).unwrap_or(6), cols: dim(1).unwrap_or(16) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(pid: u16) -> (String, u8, u8) {
        let k = resolve_keyboard(pid);
        (k.name, k.rows, k.cols)
    }

    #[test]
    fn real_pids() {
        assert_eq!(m(0x10b0), ("EDGE 60HE ULTIMATE".into(), 5, 14));
        assert_eq!(m(0x11c5), ("ATK60 RX".into(), 5, 14));
        assert_eq!(m(0x1176), ("ATK x QK Hex80".into(), 6, 17));
        assert_eq!(m(0x111e), ("ATK A87 PRO".into(), 8, 16));
        assert_eq!(m(0x108e), ("ATK EDGE75".into(), 6, 15));
        assert_eq!(m(0x11a8), ("ATK RS7 V2 EXTREME".into(), 6, 15));
    }

    #[test]
    fn no_matrix_falls_back() {
        assert_eq!(m(0x12c0), ("ATK Keyboard".into(), 6, 16));
        assert_eq!(m(0x12ad), ("VELOTA NOTHING 68".into(), 6, 16));
    }

    #[test]
    fn unknown_pid() {
        assert_eq!(m(0xffff), ("ATK keyboard 0xffff".into(), 6, 16));
        assert_eq!(m(0x0001).0, "ATK keyboard 0x0001");
    }

    #[test]
    fn all_entries_resolve() {
        let obj = registry().as_object().unwrap();
        assert_eq!(obj.len(), 140);
        for k in obj.keys() {
            let r = resolve_keyboard(u16::from_str_radix(k, 16).unwrap());
            assert!(!r.name.starts_with("ATK keyboard 0x"));
            assert!(r.rows >= 5 && r.cols >= 14);
        }
    }
}
