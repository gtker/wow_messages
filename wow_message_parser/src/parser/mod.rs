use crate::file_info::FileInfo;
use crate::parser::types::parsed::parsed_array::ParsedArray;
use crate::parser::types::parsed::parsed_struct_member::{
    ParsedStructMember, ParsedStructMemberDefinition,
};
use crate::parser::types::parsed::parsed_tags::ParsedTags;
use crate::parser::types::parsed::parsed_ty::ParsedType;
use crate::{ParsedObjects, UNIMPLEMENTED};
use std::fs::read_to_string;
use std::path::Path;
use types::container::ContainerType;
use types::parsed::parsed_container::ParsedContainer;

pub mod new_parser;
pub mod stats;
pub mod types;
pub mod utility;

pub(crate) fn parse_file(filename: &Path) -> ParsedObjects {
    let contents = read_to_string(filename).expect("unable to read file");
    new_parser::parse_contents_new(&contents, filename)
}

pub(crate) fn apply_tags(
    identifier: &str,
    members: Vec<ParsedStructMember>,
    tags: ParsedTags,
    file_info: FileInfo,
    container_type: ContainerType,
    objects: &mut Vec<ParsedContainer>,
) {
    if tags.paste_versions().next().is_none() {
        objects.push(ParsedContainer::new(
            identifier,
            members,
            tags.into_tags(identifier, &file_info, false),
            container_type,
            file_info,
        ));
    } else {
        for v in tags.paste_versions() {
            let mut tags = tags.clone();
            tags.push_version(v);

            objects.push(ParsedContainer::new(
                identifier,
                members.clone(),
                tags.into_tags(identifier, &file_info, false),
                container_type,
                file_info.clone(),
            ));
        }
    }
}

pub(crate) fn unimplemented_member() -> ParsedStructMember {
    ParsedStructMember::Definition(Box::new(ParsedStructMemberDefinition::new(
        UNIMPLEMENTED,
        ParsedType::Array(ParsedArray::new_unimplemented()),
        None,
        ParsedTags::new().into_member_tags(),
    )))
}
