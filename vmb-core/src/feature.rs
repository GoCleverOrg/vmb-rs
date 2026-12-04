use std::fmt;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum FeatureType {
    Int,
    Float,
    Enum,
    String,
    Bool,
    Command,
    Raw,
    None,
    Unknown,
}

impl FeatureType {
    pub fn from_raw(raw: u32) -> Self {
        match raw {
            1 => Self::Int,
            2 => Self::Float,
            3 => Self::Enum,
            4 => Self::String,
            5 => Self::Bool,
            6 => Self::Command,
            7 => Self::Raw,
            8 => Self::None,
            _ => Self::Unknown,
        }
    }
}

impl fmt::Display for FeatureType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Int => "int",
            Self::Float => "float",
            Self::Enum => "enum",
            Self::String => "string",
            Self::Bool => "bool",
            Self::Command => "command",
            Self::Raw => "raw",
            Self::None => "none",
            Self::Unknown => "unknown",
        };
        f.write_str(name)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureInfo {
    pub name: String,
    pub feature_type: FeatureType,
    pub unit: String,
    pub readable: bool,
    pub writable: bool,
}

#[derive(Clone, Debug)]
pub enum FeatureValue {
    Int(i64),
    Float(f64),
    Bool(bool),
    Enum(String),
    String(String),
}

impl PartialEq for FeatureValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Int(a), Self::Int(b)) => a == b,
            (Self::Float(a), Self::Float(b)) => a.to_bits() == b.to_bits(),
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::Enum(a), Self::Enum(b)) => a == b,
            (Self::String(a), Self::String(b)) => a == b,
            _ => false,
        }
    }
}

impl Eq for FeatureValue {}

impl FeatureValue {
    pub fn feature_type(&self) -> FeatureType {
        match self {
            Self::Int(_) => FeatureType::Int,
            Self::Float(_) => FeatureType::Float,
            Self::Bool(_) => FeatureType::Bool,
            Self::Enum(_) => FeatureType::Enum,
            Self::String(_) => FeatureType::String,
        }
    }

    pub fn coerce(self, target: FeatureType) -> Option<Self> {
        match (target, self) {
            (FeatureType::Int, Self::Int(v)) => Some(Self::Int(v)),
            (FeatureType::Int, Self::Float(v))
                if v.fract() == 0.0 && v >= i64::MIN as f64 && v <= i64::MAX as f64 =>
            {
                Some(Self::Int(v as i64))
            }
            (FeatureType::Float, Self::Float(v)) => Some(Self::Float(v)),
            (FeatureType::Float, Self::Int(v)) => Some(Self::Float(v as f64)),
            (FeatureType::Bool, Self::Bool(v)) => Some(Self::Bool(v)),
            (FeatureType::Enum, Self::Enum(v) | Self::String(v)) => Some(Self::Enum(v)),
            (FeatureType::String, Self::Enum(v) | Self::String(v)) => Some(Self::String(v)),
            _ => None,
        }
    }
}

impl From<i64> for FeatureValue {
    fn from(v: i64) -> Self {
        Self::Int(v)
    }
}

impl From<f64> for FeatureValue {
    fn from(v: f64) -> Self {
        Self::Float(v)
    }
}

impl From<bool> for FeatureValue {
    fn from(v: bool) -> Self {
        Self::Bool(v)
    }
}

impl From<&str> for FeatureValue {
    fn from(v: &str) -> Self {
        Self::String(v.to_string())
    }
}

impl From<String> for FeatureValue {
    fn from(v: String) -> Self {
        Self::String(v)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FeatureRange {
    Int {
        min: i64,
        max: i64,
        increment: i64,
    },
    Float {
        min: f64,
        max: f64,
        increment: Option<f64>,
    },
    Enum(Vec<String>),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feature_type_maps_raw_codes() {
        let expected = [
            (1, FeatureType::Int),
            (2, FeatureType::Float),
            (3, FeatureType::Enum),
            (4, FeatureType::String),
            (5, FeatureType::Bool),
            (6, FeatureType::Command),
            (7, FeatureType::Raw),
            (8, FeatureType::None),
            (0, FeatureType::Unknown),
            (99, FeatureType::Unknown),
        ];
        for (raw, ty) in expected {
            assert_eq!(FeatureType::from_raw(raw), ty);
        }
    }

    #[test]
    fn feature_type_display_names() {
        let expected = [
            (FeatureType::Int, "int"),
            (FeatureType::Float, "float"),
            (FeatureType::Enum, "enum"),
            (FeatureType::String, "string"),
            (FeatureType::Bool, "bool"),
            (FeatureType::Command, "command"),
            (FeatureType::Raw, "raw"),
            (FeatureType::None, "none"),
            (FeatureType::Unknown, "unknown"),
        ];
        for (ty, name) in expected {
            assert_eq!(ty.to_string(), name);
        }
    }

    #[test]
    fn value_reports_its_type() {
        assert_eq!(FeatureValue::Int(1).feature_type(), FeatureType::Int);
        assert_eq!(FeatureValue::Float(1.0).feature_type(), FeatureType::Float);
        assert_eq!(FeatureValue::Bool(true).feature_type(), FeatureType::Bool);
        assert_eq!(
            FeatureValue::Enum("a".into()).feature_type(),
            FeatureType::Enum
        );
        assert_eq!(
            FeatureValue::String("a".into()).feature_type(),
            FeatureType::String
        );
    }

    #[test]
    fn values_compare_by_variant_and_content() {
        assert_eq!(FeatureValue::Int(3), FeatureValue::Int(3));
        assert_ne!(FeatureValue::Int(3), FeatureValue::Int(4));
        assert_eq!(FeatureValue::Float(1.5), FeatureValue::Float(1.5));
        assert_ne!(FeatureValue::Float(1.5), FeatureValue::Float(2.5));
        assert_eq!(FeatureValue::Bool(true), FeatureValue::Bool(true));
        assert_ne!(FeatureValue::Bool(true), FeatureValue::Bool(false));
        assert_eq!(
            FeatureValue::Enum("a".into()),
            FeatureValue::Enum("a".into())
        );
        assert_ne!(
            FeatureValue::Enum("a".into()),
            FeatureValue::Enum("b".into())
        );
        assert_eq!(
            FeatureValue::String("a".into()),
            FeatureValue::String("a".into())
        );
        assert_ne!(
            FeatureValue::String("a".into()),
            FeatureValue::String("b".into())
        );
        assert_ne!(
            FeatureValue::Enum("a".into()),
            FeatureValue::String("a".into())
        );
        assert_ne!(FeatureValue::Int(1), FeatureValue::Float(1.0));
    }

    #[test]
    fn coerce_int_target() {
        assert_eq!(
            FeatureValue::Int(5).coerce(FeatureType::Int),
            Some(FeatureValue::Int(5))
        );
        assert_eq!(
            FeatureValue::Float(6.0).coerce(FeatureType::Int),
            Some(FeatureValue::Int(6))
        );
        assert_eq!(FeatureValue::Float(6.5).coerce(FeatureType::Int), None);
        assert_eq!(FeatureValue::Float(1e30).coerce(FeatureType::Int), None);
        assert_eq!(FeatureValue::Float(-1e30).coerce(FeatureType::Int), None);
        assert_eq!(FeatureValue::Bool(true).coerce(FeatureType::Int), None);
    }

    #[test]
    fn coerce_float_bool_and_text_targets() {
        assert_eq!(
            FeatureValue::Int(5).coerce(FeatureType::Float),
            Some(FeatureValue::Float(5.0))
        );
        assert_eq!(
            FeatureValue::Float(2.5).coerce(FeatureType::Float),
            Some(FeatureValue::Float(2.5))
        );
        assert_eq!(
            FeatureValue::Bool(false).coerce(FeatureType::Bool),
            Some(FeatureValue::Bool(false))
        );
        assert_eq!(FeatureValue::Int(1).coerce(FeatureType::Bool), None);
        assert_eq!(
            FeatureValue::String("Off".into()).coerce(FeatureType::Enum),
            Some(FeatureValue::Enum("Off".into()))
        );
        assert_eq!(
            FeatureValue::Enum("Off".into()).coerce(FeatureType::Enum),
            Some(FeatureValue::Enum("Off".into()))
        );
        assert_eq!(
            FeatureValue::Enum("x".into()).coerce(FeatureType::String),
            Some(FeatureValue::String("x".into()))
        );
        assert_eq!(
            FeatureValue::String("x".into()).coerce(FeatureType::String),
            Some(FeatureValue::String("x".into()))
        );
        assert_eq!(FeatureValue::Int(1).coerce(FeatureType::Enum), None);
        assert_eq!(FeatureValue::Int(1).coerce(FeatureType::Command), None);
    }

    #[test]
    fn conversions_into_values() {
        assert_eq!(FeatureValue::from(3i64), FeatureValue::Int(3));
        assert_eq!(FeatureValue::from(3.5f64), FeatureValue::Float(3.5));
        assert_eq!(FeatureValue::from(true), FeatureValue::Bool(true));
        assert_eq!(FeatureValue::from("a"), FeatureValue::String("a".into()));
        assert_eq!(
            FeatureValue::from(String::from("b")),
            FeatureValue::String("b".into())
        );
    }
}
