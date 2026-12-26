use crate::file_info::FileInfo;
use crate::parser::types::parsed::parsed_map::ParsedMapArm;
use crate::parser::types::tags::ObjectTags;
use crate::parser::types::ty::Type;
use std::collections::BTreeMap;
use std::str::FromStr;

#[derive(Debug, Clone, Hash)]
pub(crate) enum MapValue {
    Bool(bool),
    Integer(i128),
    String(String),
    Enumerator(String),
}

#[derive(Debug, Clone)]
pub(crate) struct Map {
    name: String,
    from: Type,
    to: Type,
    values: BTreeMap<MapValue, Vec<MapValue>>,
    tags: ObjectTags,
    file_info: FileInfo,
}

impl Map {
    pub(crate) fn new(
        name: String,
        from: Type,
        to: Type,
        arms: Vec<ParsedMapArm>,
        tags: ObjectTags,
        file_info: FileInfo,
    ) -> Self {
        let values = map_arms_to_values(&to, &from, arms);
        Self {
            name,
            from,
            to,
            values,
            tags,
            file_info,
        }
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn tags(&self) -> &ObjectTags {
        &self.tags
    }

    pub(crate) fn from(&self) -> &Type {
        &self.from
    }

    pub(crate) fn to(&self) -> &Type {
        &self.to
    }

    pub(crate) fn file_info(&self) -> &FileInfo {
        &self.file_info
    }
}

fn map_arms_to_values(
    to: &Type,
    from: &Type,
    arms: Vec<ParsedMapArm>,
) -> BTreeMap<MapValue, Vec<MapValue>> {
    let from = verify_value(from);
    let to = verify_value(to);

    todo!()
}

fn verify_value(from: &Type) -> impl Fn(&str, &Type) -> MapValue {
    if matches!(from, &Type::Enum { e: _, upcast: _ }) {
        |value: &str, ty: &Type| {
            let _ = ty.definer().get_field_with_name(value).unwrap();

            MapValue::Enumerator(value.to_string())
        }
    } else if matches!(from, &Type::Integer(_)) {
        |value: &str, _: &Type| {
            let parsed = i128::from_str(value).unwrap();
            MapValue::Integer(parsed)
        }
    } else if matches!(from, &Type::Bool(_)) {
        |value: &str, _: &Type| {
            let value = if value == "true" {
                true
            } else if value == "false" {
                false
            } else {
                panic!("invalid value for bool '{value}'")
            };
            MapValue::Bool(value)
        }
    } else if matches!(from, &Type::String) {
        |value: &str, _: &Type| MapValue::String(value.to_string())
    } else {
        panic!("invalid type")
    }
}
