//! YAML string codecs, for the wasm layer (the CLI does its own file I/O).

use crate::codec::CodecError;
use crate::mk2::doc::{Patch, Setup, System};

macro_rules! yaml_codec {
    ($to:ident, $from:ident, $ty:ty) => {
        pub fn $to(v: &$ty) -> Result<String, CodecError> {
            serde_norway::to_string(v).map_err(|e| CodecError::Yaml(e.to_string()))
        }
        pub fn $from(s: &str) -> Result<$ty, CodecError> {
            serde_norway::from_str(s).map_err(|e| CodecError::Yaml(e.to_string()))
        }
    };
}

yaml_codec!(patch_to_yaml, patch_from_yaml, Patch);
yaml_codec!(system_to_yaml, system_from_yaml, System);
yaml_codec!(setup_to_yaml, setup_from_yaml, Setup);

#[cfg(test)]
mod tests {
    use super::*;
    use midi_access_core::Device;

    #[test]
    fn patch_yaml_round_trip() {
        let v = crate::Katana::defaults("edit").unwrap();
        let p: Patch = serde_norway::from_value(v).unwrap();
        let y = patch_to_yaml(&p).unwrap();
        assert!(y.contains("name: INIT PATCH"));
        assert!(y.contains("booster_type: 10"));
        assert_eq!(patch_from_yaml(&y).unwrap(), p);
        assert!(matches!(
            patch_from_yaml("nope: 1"),
            Err(CodecError::Yaml(_))
        ));
    }
}
