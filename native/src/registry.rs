#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Compx,
    Bitmouse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DpiGroup {
    A,
    B,
    M,
    X,
    None,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    pub name: String,
    pub family: Family,
    pub code: String,
    pub dpi_group: DpiGroup,
    pub lod_continuous: bool,
    pub lod_fixed_07: bool,
    pub receiver: bool,
}

use serde_json::Value;
use std::sync::OnceLock;

fn registry() -> &'static Value {
    static R: OnceLock<Value> = OnceLock::new();
    R.get_or_init(|| {
        serde_json::from_str(include_str!("../data/mouse_registry.json")).unwrap_or(Value::Null)
    })
}

fn entry(table: &str, key: &str) -> Option<(String, String)> {
    let e = registry().get(table)?.get(key)?.as_array()?;
    Some((e.first()?.as_str()?.to_string(), e.get(1)?.as_str()?.to_string()))
}

fn group_of(letters: &str, default: DpiGroup) -> DpiGroup {
    match letters.chars().find(|c| "ABMX".contains(*c)) {
        Some('A') => DpiGroup::A,
        Some('B') => DpiGroup::B,
        Some('M') => DpiGroup::M,
        Some('X') => DpiGroup::X,
        _ => default,
    }
}

pub fn resolve(pid: u16, usage_page: u16, cid_mid: Option<&str>) -> Resolved {
    let pid_key = format!("{:04x}", pid);
    let found = entry("pids", &pid_key);
    let (mut name, code) = match found {
        Some((n, c)) => (n, c),
        None => (format!("ATK device 0x{}", pid_key), String::new()),
    };
    let family = match usage_page {
        0xFF04 => Family::Compx,
        0xFF05 => Family::Bitmouse,
        _ if code.starts_with("cx") => Family::Compx,
        _ => Family::Bitmouse,
    };
    let no_letter = if family == Family::Compx { DpiGroup::A } else { DpiGroup::None };
    let mut dpi_group = group_of(&code, no_letter);
    let receiver = code.contains('r');
    let mut lod_continuous = code.contains('u') || receiver;
    let mut lod_fixed_07 = code.contains('7');
    if let Some(cm) = cid_mid {
        let prefix = if family == Family::Compx { "cx" } else { "bm" };
        if let Some((n, letters)) = entry("cid", &format!("{}:{}", prefix, cm)) {
            name = n;
            dpi_group = group_of(&letters, dpi_group);
            lod_continuous = letters.contains('u');
            lod_fixed_07 = letters.contains('7');
        }
    }
    Resolved { name, family, code, dpi_group, lod_continuous, lod_fixed_07, receiver }
}

pub fn is_supported(vid: u16, usage_page: u16, usage: u16) -> bool {
    matches!(
        (vid, usage_page, usage),
        (0x373B, 0xFF05, 1) | (0x373B, 0xFF04, 2) | (0x3554, 0xFF04, 2) | (0x373B, 0xFF60, 0x61)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const CX: u16 = 0xFF04;
    const BM: u16 = 0xFF05;

    #[test]
    fn cx_x() {
        let r = resolve(0x1084, CX, None);
        assert_eq!(r.name, "VXE R1S+");
        assert_eq!(r.family, Family::Compx);
        assert_eq!(r.code, "cxX");
        assert_eq!(r.dpi_group, DpiGroup::X);
        assert!(!r.lod_continuous && !r.lod_fixed_07 && !r.receiver);
        let r = resolve(0x10e7, CX, None);
        assert_eq!(r.name, "VXE V3 NK");
    }

    #[test]
    fn cx_ua() {
        let r = resolve(0x102e, CX, None);
        assert_eq!(r.name, "ATK F1 Ultimate");
        assert_eq!(r.dpi_group, DpiGroup::A);
        assert!(r.lod_continuous && !r.lod_fixed_07);
    }

    #[test]
    fn cx_b7() {
        let r = resolve(0x1014, CX, None);
        assert_eq!(r.name, "ATK F1 PRO");
        assert_eq!(r.dpi_group, DpiGroup::B);
        assert!(r.lod_fixed_07 && !r.lod_continuous);
        let r = resolve(0x103f, CX, None);
        assert_eq!(r.dpi_group, DpiGroup::B);
        assert!(!r.lod_fixed_07);
    }

    #[test]
    fn cx_um_and_bm_um() {
        let r = resolve(0x1269, CX, None);
        assert_eq!(r.name, "ATK A9 Mini +");
        assert_eq!(r.dpi_group, DpiGroup::M);
        assert!(r.lod_continuous);
        let r = resolve(0x129e, BM, None);
        assert_eq!(r.name, "ATK ZERO +");
        assert_eq!(r.family, Family::Bitmouse);
        assert_eq!(r.code, "bmuM");
        assert_eq!(r.dpi_group, DpiGroup::M);
        assert!(r.lod_continuous);
    }

    #[test]
    fn receivers() {
        let r = resolve(0x104d, CX, None);
        assert_eq!(r.name, "MAD 1K Dongle");
        assert!(r.receiver && r.lod_continuous);
        assert_eq!(r.dpi_group, DpiGroup::A);
        let r = resolve(0x1155, BM, None);
        assert_eq!(r.name, "Wireless mouse 8k dongle-L1");
        assert!(r.receiver && r.lod_continuous);
        assert_eq!(r.dpi_group, DpiGroup::None);
    }

    #[test]
    fn bm_b7() {
        let r = resolve(0x1301, BM, None);
        assert_eq!(r.name, "ATK A9 Pro Max 2.0 NK");
        assert_eq!(r.dpi_group, DpiGroup::B);
        assert!(r.lod_fixed_07);
    }

    #[test]
    fn unknown_pid() {
        let r = resolve(0xffff, BM, None);
        assert_eq!(r.name, "ATK device 0xffff");
        assert_eq!(r.family, Family::Bitmouse);
        assert_eq!(r.code, "");
        assert!(!r.receiver && !r.lod_continuous && !r.lod_fixed_07);
        assert_eq!(resolve(0x0001, 0, None).name, "ATK device 0x0001");
        assert_eq!(resolve(0x0001, CX, None).family, Family::Compx);
        assert_eq!(resolve(0x0001, CX, None).dpi_group, DpiGroup::A);
    }

    #[test]
    fn family_from_page_or_prefix() {
        assert_eq!(resolve(0x1084, BM, None).family, Family::Bitmouse);
        assert_eq!(resolve(0x1084, 0, None).family, Family::Compx);
        assert_eq!(resolve(0x1301, 0, None).family, Family::Bitmouse);
    }

    #[test]
    fn cid_overrides() {
        let r = resolve(0x104d, CX, Some("2,49"));
        assert_eq!(r.name, "MAD R");
        assert_eq!(r.dpi_group, DpiGroup::B);
        assert!(r.receiver && !r.lod_continuous && !r.lod_fixed_07);
        let r = resolve(0x126c, CX, Some("2,78"));
        assert_eq!(r.name, "ATK U2 Plus NK");
        assert_eq!(r.code, "cxuA");
        assert_eq!(r.dpi_group, DpiGroup::B);
        assert!(!r.lod_continuous);
        let r = resolve(0x1084, CX, Some("2,63"));
        assert_eq!(r.name, "VXE R1S+");
        assert_eq!(r.dpi_group, DpiGroup::X);
        let r = resolve(0x1155, BM, Some("1,1"));
        assert_eq!(r.name, "ATK ZERO");
        assert_eq!(r.dpi_group, DpiGroup::A);
        assert!(r.lod_continuous);
        let r = resolve(0x1014, CX, Some("2,36"));
        assert!(r.lod_fixed_07);
    }

    #[test]
    fn cid_miss_and_family_key() {
        let r = resolve(0x1084, CX, Some("9,9"));
        assert_eq!(r.name, "VXE R1S+");
        let r = resolve(0x1084, BM, Some("2,63"));
        assert_eq!(r.name, "VXE R1S+");
        assert_eq!(resolve(0xffff, CX, Some("2,63")).name, "VXE R1S+");
    }

    #[test]
    fn filters() {
        assert!(is_supported(0x373B, 0xFF05, 1));
        assert!(is_supported(0x373B, 0xFF04, 2));
        assert!(is_supported(0x3554, 0xFF04, 2));
        assert!(!is_supported(0x3554, 0xFF05, 1));
        assert!(!is_supported(0x373B, 0xFF05, 2));
        assert!(!is_supported(0x373B, 0xFF04, 1));
        assert!(!is_supported(0x1234, 0xFF04, 2));
    }
}
