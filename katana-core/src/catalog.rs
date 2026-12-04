//! Value catalogs and editor-facing parameter metadata.
//!
//! Both are derived from the generated tables in [`crate::mk2::map`]: every
//! binding becomes one [`ParamMeta`] (path `setup.…`, `system.…` or
//! `patch.…`), and every value list BTS shows becomes a catalog, so a patch
//! can be written by name (`booster_type: BLUES DRIVE`) and an editor can show
//! the names.

use std::sync::OnceLock;

use midi_access_core::meta::{Kind, Level, ParamMeta};
use midi_access_core::{Catalogs, Params};
use serde_norway::{Mapping, Value};

use crate::codec::{AreaMap, Bind, Catalog, Ty};
use crate::mk2;

/// The KATANA's catalogs.
pub struct KatanaCatalogs;

/// The singleton the [`Device`](midi_access_core::Device) impl hands out.
pub static KATANA_CATALOGS: KatanaCatalogs = KatanaCatalogs;

/// A catalog by name.
pub fn catalog(name: &str) -> Option<&'static Catalog> {
    mk2::map::CATALOGS.iter().find(|c| c.name == name)
}

/// The name of `value` in catalog `cat`.
pub fn label(cat: &str, value: i64) -> Option<&'static str> {
    catalog(cat)?
        .entries
        .iter()
        .find(|(v, _)| *v == value)
        .map(|(_, n)| *n)
}

fn names() -> &'static [&'static str] {
    static N: OnceLock<Vec<&'static str>> = OnceLock::new();
    N.get_or_init(|| mk2::map::CATALOGS.iter().map(|c| c.name).collect())
}

impl Catalogs for KatanaCatalogs {
    fn resolve(&self, cat: &str, name: &str) -> Option<i64> {
        let name = name.trim();
        catalog(cat)?
            .entries
            .iter()
            .find(|(_, n)| n.eq_ignore_ascii_case(name))
            .map(|(v, _)| *v)
    }
    fn label(&self, cat: &str, value: i64) -> Option<String> {
        label(cat, value).map(str::to_string)
    }
    fn names(&self) -> &[&str] {
        names()
    }
    fn as_value(&self) -> Value {
        let mut m = Mapping::new();
        for c in mk2::map::CATALOGS {
            let seq = c
                .entries
                .iter()
                .map(|(v, n)| {
                    let mut e = Mapping::new();
                    e.insert("value".into(), Value::Number((*v).into()));
                    e.insert("label".into(), Value::String((*n).into()));
                    Value::Mapping(e)
                })
                .collect();
            m.insert(Value::String(c.name.into()), Value::Sequence(seq));
        }
        Value::Mapping(m)
    }
}

/// The area prefixes of parameter paths, with the area label used as the
/// group of top-level fields.
const AREAS: &[(&str, &str, AreaMap)] = &[
    ("setup", "Setup", mk2::SETUP),
    ("system", "System", mk2::SYSTEM),
    ("patch", "Patch", mk2::PATCH),
];

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn meta(prefix: &str, area_label: &'static str, area: &AreaMap, b: &Bind) -> ParamMeta {
    let p = area.param(b);
    let kind = match (b.ty, b.catalog) {
        (Ty::Bool, _) => Some(Kind::Toggle),
        (Ty::Text, _) => Some(Kind::Text),
        (_, Some(_)) => None,
        _ => Some(Kind::Range {
            min: p.min,
            max: p.max,
            unit: b.unit,
        }),
    };
    let magnitude = b.catalog.is_none()
        && b.unit.is_none()
        && matches!(b.ty, Ty::U8 | Ty::U16)
        && p.min == 0
        && p.max >= 10;
    // The range, unit and value names are in `kind` / `catalog` already; help
    // only carries what they don't say: the manuals' explanation
    // (`mk2::help`) and, for text, the allowed characters.
    let text = match b.ty {
        Ty::Text => Some(format!(
            "Up to {} printable ASCII characters.",
            p.enc.width()
        )),
        _ => None,
    };
    let help = match (mk2::help::param_help(prefix, b.path), text) {
        (Some(h), Some(t)) => format!("{h} {t}"),
        (Some(h), None) => h.to_string(),
        (None, Some(t)) => t,
        (None, None) => String::new(),
    };
    ParamMeta {
        path: leak(format!("{prefix}.{}", b.path)),
        label: b.label,
        group: if b.group.is_empty() {
            area_label
        } else {
            b.group
        },
        help: leak(help),
        level: if magnitude {
            Level::Magnitude
        } else {
            Level::Plain
        },
        kind,
        catalog: b.catalog,
    }
}

/// The parameter table: every binding of every area, in address order.
pub fn params() -> Params {
    static P: OnceLock<&'static [ParamMeta]> = OnceLock::new();
    Params(P.get_or_init(|| {
        let v: Vec<ParamMeta> = AREAS
            .iter()
            .flat_map(|(prefix, label, area)| {
                area.binds.iter().map(|b| meta(prefix, label, area, b))
            })
            .collect();
        Box::leak(v.into_boxed_slice())
    }))
}

/// The catalog bundle `{ device, params, catalogs, defaults }`.
pub fn bundle() -> midi_access_core::Bundle {
    use midi_access_core::Device;
    let mut defaults = Mapping::new();
    for a in crate::device::Katana::areas() {
        if let Some(d) = crate::device::Katana::defaults(a.name) {
            defaults.insert(Value::String(a.name.into()), d);
        }
    }
    midi_access_core::Bundle {
        device: crate::device::Katana::NAME,
        params: params(),
        catalogs: KATANA_CATALOGS.as_value(),
        defaults: Value::Mapping(defaults),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    #[test]
    fn resolve_and_label() {
        let c = &KATANA_CATALOGS;
        assert_eq!(c.resolve("booster_type", "blues drive"), Some(10));
        assert_eq!(c.label("fx_type", 29).as_deref(), Some("CHORUS"));
        assert_eq!(c.label("delay_type", 10).as_deref(), Some("SDE-3000"));
        assert_eq!(c.label("reverb_type", 5).as_deref(), Some("SPRING"));
        assert_eq!(c.label("channel", 1).as_deref(), Some("A: CH1"));
        assert_eq!(c.label("amp_type", 4).as_deref(), Some("BROWN"));
        assert_eq!(c.resolve("chain_pattern", "CHAIN3-1"), Some(2));
        for name in c.names() {
            assert!(catalog(name).is_some(), "{name}");
        }
    }

    #[test]
    fn params_unique_and_catalog_keys_unambiguous() {
        let mut seen = HashSet::new();
        let mut by_key: HashMap<&str, Option<&str>> = HashMap::new();
        for m in params().0 {
            assert!(seen.insert(m.path), "duplicate {}", m.path);
            if let Some(c) = m.catalog {
                assert!(catalog(c).is_some(), "{c}");
            }
            // The kit resolves names by the last path segment: one catalog
            // (or none) per key.
            let key = m.path.rsplit('.').next().unwrap();
            let prev = by_key.insert(key, m.catalog);
            if let Some(prev) = prev {
                assert_eq!(prev, m.catalog, "key {key} is ambiguous");
            }
        }
    }

    #[test]
    fn units_and_groups() {
        let p = params();
        let m = p.get("patch.mod.chorus.low_rate").unwrap();
        assert_eq!(m.group, "MOD Chorus");
        let g = p.get("patch.eq.low_gain").unwrap();
        assert!(matches!(
            g.kind,
            Some(Kind::Range {
                unit: Some("dB"),
                ..
            })
        ));
        let t = p.get("patch.delay.time").unwrap();
        assert!(matches!(
            t.kind,
            Some(Kind::Range {
                min: 1,
                max: 2000,
                unit: Some("ms")
            })
        ));
        assert_eq!(p.get("patch.name").unwrap().group, "Patch");
    }
}
