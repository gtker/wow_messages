use flatbuffers::{FlatBufferBuilder, WIPOffset};

use super::container::{
    IrArray, IrArraySize, IrArrayType, IrContainer, IrContainerType, IrIfStatement,
    IrIntegerEnumValue, IrOptionalStatement, IrPreparedObject, IrSizes, IrStructMember,
    IrStructMemberDefinition, IrTestCase, IrTestCaseMember, IrTestValue, IrType,
    IrUpdateMaskStruct,
};
use super::definer::{IrDefiner, IrDefinerType, IrDefinerUsage};
use super::flatbuffers::wow_messages as fb;
use super::update_mask::{IrUpdateMaskMember, IrUpdateMaskType};
use super::{
    IrFileInfo, IrIntegerType, IrLoginVersion, IrObjects, IrTags, IrVersions, IrWorldVersionOuter,
    TypeObjects,
};
use crate::rust_printer::{ByteInnerTy, ByteType, ShortInnerTy, ShortType, UpdateMaskObjectType};

type Fbb<'a> = FlatBufferBuilder<'a>;

pub(super) fn ir_to_flatbuffer(o: &IrObjects) -> Vec<u8> {
    let mut fbb = Fbb::new();

    let version = fb::SchemaVersion::create(
        &mut fbb,
        &fb::SchemaVersionArgs {
            major: o.version.major.into(),
            minor: o.version.minor.into(),
            patch: o.version.patch.into(),
        },
    );
    let world = type_objects(&mut fbb, &o.world);
    let login = type_objects(&mut fbb, &o.login);

    let distinct_login_versions: Vec<u8> = o
        .distinct_login_versions_other_than_all
        .iter()
        .copied()
        .collect();
    let distinct_login_versions = fbb.create_vector(&distinct_login_versions);

    // BTreeMap iterates in byte order, which is the sort order flatbuffers requires for keys.
    let login_version_opcodes: Vec<_> = o
        .login_version_opcodes
        .iter()
        .map(|(key, value)| {
            let key = fbb.create_string(key);
            fb::LoginVersionOpcodesEntry::create(
                &mut fbb,
                &fb::LoginVersionOpcodesEntryArgs {
                    key: Some(key),
                    value: *value,
                },
            )
        })
        .collect();
    let login_version_opcodes = fbb.create_vector(&login_version_opcodes);

    let vanilla_update_mask = update_masks(&mut fbb, &o.vanilla_update_mask);
    let tbc_update_mask = update_masks(&mut fbb, &o.tbc_update_mask);
    let wrath_update_mask = update_masks(&mut fbb, &o.wrath_update_mask);

    let root = fb::WowMessagesSchema::create(
        &mut fbb,
        &fb::WowMessagesSchemaArgs {
            version: Some(version),
            world: Some(world),
            distinct_login_versions_other_than_all: Some(distinct_login_versions),
            login_version_opcodes: Some(login_version_opcodes),
            login: Some(login),
            vanilla_update_mask: Some(vanilla_update_mask),
            tbc_update_mask: Some(tbc_update_mask),
            wrath_update_mask: Some(wrath_update_mask),
        },
    );

    fb::finish_wow_messages_schema_buffer(&mut fbb, root);

    fbb.finished_data().to_vec()
}

fn string<'a>(fbb: &mut Fbb<'a>, s: &str) -> Option<WIPOffset<&'a str>> {
    Some(fbb.create_string(s))
}

fn opt_string<'a>(fbb: &mut Fbb<'a>, s: Option<&str>) -> Option<WIPOffset<&'a str>> {
    s.map(|s| fbb.create_string(s))
}

fn strings<'a>(
    fbb: &mut Fbb<'a>,
    v: &[String],
) -> WIPOffset<flatbuffers::Vector<'a, flatbuffers::ForwardsUOffset<&'a str>>> {
    let v: Vec<_> = v.iter().map(|s| fbb.create_string(s)).collect();
    fbb.create_vector(&v)
}

fn integer_type(v: IrIntegerType) -> fb::IntegerType {
    match v {
        IrIntegerType::U8 => fb::IntegerType::U8,
        IrIntegerType::I8 => fb::IntegerType::I8,
        IrIntegerType::U16 => fb::IntegerType::U16,
        IrIntegerType::U32 => fb::IntegerType::U32,
        IrIntegerType::U64 => fb::IntegerType::U64,
        IrIntegerType::I16 => fb::IntegerType::I16,
        IrIntegerType::I32 => fb::IntegerType::I32,
        IrIntegerType::I64 => fb::IntegerType::I64,
        IrIntegerType::U48 => fb::IntegerType::U48,
    }
}

fn definer_type(v: IrDefinerType) -> fb::DefinerType {
    match v {
        IrDefinerType::Enum => fb::DefinerType::Enum,
        IrDefinerType::Flag => fb::DefinerType::Flag,
    }
}

fn update_mask_object_type(v: UpdateMaskObjectType) -> fb::UpdateMaskObjectType {
    match v {
        UpdateMaskObjectType::Object => fb::UpdateMaskObjectType::Object,
        UpdateMaskObjectType::Item => fb::UpdateMaskObjectType::Item,
        UpdateMaskObjectType::Unit => fb::UpdateMaskObjectType::Unit,
        UpdateMaskObjectType::Player => fb::UpdateMaskObjectType::Player,
        UpdateMaskObjectType::Container => fb::UpdateMaskObjectType::Container,
        UpdateMaskObjectType::GameObject => fb::UpdateMaskObjectType::GameObject,
        UpdateMaskObjectType::DynamicObject => fb::UpdateMaskObjectType::DynamicObject,
        UpdateMaskObjectType::Corpse => fb::UpdateMaskObjectType::Corpse,
    }
}

fn test_update_mask_object_type(v: super::container::IrUpdateMaskType) -> fb::UpdateMaskObjectType {
    use super::container::IrUpdateMaskType as T;
    match v {
        T::Object => fb::UpdateMaskObjectType::Object,
        T::Item => fb::UpdateMaskObjectType::Item,
        T::Unit => fb::UpdateMaskObjectType::Unit,
        T::Player => fb::UpdateMaskObjectType::Player,
        T::Container => fb::UpdateMaskObjectType::Container,
        T::GameObject => fb::UpdateMaskObjectType::GameObject,
        T::DynamicObject => fb::UpdateMaskObjectType::DynamicObject,
        T::Corpse => fb::UpdateMaskObjectType::Corpse,
    }
}

fn file_info<'a>(fbb: &mut Fbb<'a>, v: &IrFileInfo) -> WIPOffset<fb::FileInfo<'a>> {
    let file_name = string(fbb, &v.file_name);
    fb::FileInfo::create(
        fbb,
        &fb::FileInfoArgs {
            file_name,
            start_position: v.start_position,
            end_position: v.end_position,
        },
    )
}

fn sizes<'a>(fbb: &mut Fbb<'a>, v: &IrSizes) -> WIPOffset<fb::Sizes<'a>> {
    fb::Sizes::create(
        fbb,
        &fb::SizesArgs {
            constant_sized: v.constant_sized,
            minimum_size: v.minimum_size,
            maximum_size: v.maximum_size,
        },
    )
}

fn value<'a>(fbb: &mut Fbb<'a>, v: &IrIntegerEnumValue) -> WIPOffset<fb::Value<'a>> {
    let integer = string(fbb, &v.value);
    let original_string = string(fbb, &v.original_string);
    fb::Value::create(
        fbb,
        &fb::ValueArgs {
            integer,
            original_string,
        },
    )
}

fn object_versions<'a>(fbb: &mut Fbb<'a>, v: &IrVersions) -> WIPOffset<fb::ObjectVersions<'a>> {
    let (kind_type, kind) = match v {
        IrVersions::Login(l) => {
            let (kind_type, kind) = match l {
                IrLoginVersion::All => (
                    fb::LoginVersionsKind::All,
                    fb::LoginVersionsAll::create(fbb, &fb::LoginVersionsAllArgs {})
                        .as_union_value(),
                ),
                IrLoginVersion::Specific(versions) => {
                    let versions = fbb.create_vector(versions);
                    (
                        fb::LoginVersionsKind::Specific,
                        fb::LoginVersionsSpecific::create(
                            fbb,
                            &fb::LoginVersionsSpecificArgs {
                                versions: Some(versions),
                            },
                        )
                        .as_union_value(),
                    )
                }
            };
            let login = fb::LoginVersions::create(
                fbb,
                &fb::LoginVersionsArgs {
                    kind_type,
                    kind: Some(kind),
                },
            );
            (fb::ObjectVersionsKind::Login, login.as_union_value())
        }
        IrVersions::World(w) => {
            let (kind_type, kind) = match w {
                IrWorldVersionOuter::All => (
                    fb::WorldVersionsKind::All,
                    fb::WorldVersionsAll::create(fbb, &fb::WorldVersionsAllArgs {})
                        .as_union_value(),
                ),
                IrWorldVersionOuter::Specific(versions) => {
                    // The schema has no optional scalars, so unspecified parts are written as 0.
                    let versions: Vec<_> = versions
                        .iter()
                        .map(|v| {
                            fb::WorldVersion::create(
                                fbb,
                                &fb::WorldVersionArgs {
                                    major: v.major,
                                    minor: v.minor.unwrap_or(0),
                                    patch: v.patch.unwrap_or(0),
                                    build: v.build.unwrap_or(0),
                                },
                            )
                        })
                        .collect();
                    let versions = fbb.create_vector(&versions);
                    (
                        fb::WorldVersionsKind::Specific,
                        fb::WorldVersionsSpecific::create(
                            fbb,
                            &fb::WorldVersionsSpecificArgs {
                                versions: Some(versions),
                            },
                        )
                        .as_union_value(),
                    )
                }
            };
            let world = fb::WorldVersions::create(
                fbb,
                &fb::WorldVersionsArgs {
                    kind_type,
                    kind: Some(kind),
                },
            );
            (fb::ObjectVersionsKind::World, world.as_union_value())
        }
    };

    fb::ObjectVersions::create(
        fbb,
        &fb::ObjectVersionsArgs {
            kind_type,
            kind: Some(kind),
        },
    )
}

fn object_tags<'a>(fbb: &mut Fbb<'a>, v: &IrTags) -> WIPOffset<fb::ObjectTags<'a>> {
    let version = v.version.as_ref().map(|a| object_versions(fbb, a));
    let comment = opt_string(fbb, v.comment.as_deref());
    let from_dbc_file = opt_string(fbb, v.from_dbc_file.as_deref());
    fb::ObjectTags::create(
        fbb,
        &fb::ObjectTagsArgs {
            version,
            comment,
            unimplemented: v.unimplemented.unwrap_or(false),
            compressed: v.compressed.unwrap_or(false),
            non_network_type: v.non_network_type.unwrap_or(false),
            used_in_update_mask: v.used_in_update_mask.unwrap_or(false),
            from_dbc_file,
        },
    )
}

fn member_tags<'a>(fbb: &mut Fbb<'a>, v: &IrTags) -> WIPOffset<fb::MemberTags<'a>> {
    let comment = opt_string(fbb, v.comment.as_deref());
    let display = opt_string(fbb, v.display.as_deref());
    let maximum_length = opt_string(fbb, v.maximum_length.as_deref());
    let valid_range = v.valid_range.as_ref().map(|r| {
        let start = string(fbb, &r.from);
        let end = string(fbb, &r.to);
        fb::MemberTagsValidRange::create(fbb, &fb::MemberTagsValidRangeArgs { start, end })
    });
    fb::MemberTags::create(
        fbb,
        &fb::MemberTagsArgs {
            comment,
            display,
            maximum_length,
            valid_range,
        },
    )
}

fn type_objects<'a>(fbb: &mut Fbb<'a>, v: &TypeObjects) -> WIPOffset<fb::Objects<'a>> {
    let enums = definers(fbb, &v.enums);
    let flags = definers(fbb, &v.flags);
    let structs = containers(fbb, &v.structs);
    let messages = containers(fbb, &v.messages);
    fb::Objects::create(
        fbb,
        &fb::ObjectsArgs {
            enums: Some(enums),
            flags: Some(flags),
            structs: Some(structs),
            messages: Some(messages),
        },
    )
}

fn definers<'a>(
    fbb: &mut Fbb<'a>,
    v: &[IrDefiner],
) -> WIPOffset<flatbuffers::Vector<'a, flatbuffers::ForwardsUOffset<fb::Definer<'a>>>> {
    let v: Vec<_> = v.iter().map(|a| definer(fbb, a)).collect();
    fbb.create_vector(&v)
}

fn definer<'a>(fbb: &mut Fbb<'a>, v: &IrDefiner) -> WIPOffset<fb::Definer<'a>> {
    let name = string(fbb, &v.name);

    let objects_used_in: Vec<_> = v
        .objects_used_in
        .iter()
        .map(|a| {
            let object_name = string(fbb, &a.object_name);
            fb::DefinerUsedIn::create(
                fbb,
                &fb::DefinerUsedInArgs {
                    object_name,
                    usage: match a.definer_usage {
                        IrDefinerUsage::RegularUse => fb::DefinerUsage::RegularUse,
                        IrDefinerUsage::InIfStatement => fb::DefinerUsage::InIfStatement,
                    },
                },
            )
        })
        .collect();
    let objects_used_in = fbb.create_vector(&objects_used_in);

    let enumerators: Vec<_> = v
        .enumerators
        .iter()
        .map(|a| {
            let name = string(fbb, &a.name);
            let value = value(fbb, &a.value);
            let tags = member_tags(fbb, &a.tags);
            fb::Enumerator::create(
                fbb,
                &fb::EnumeratorArgs {
                    name,
                    value: Some(value),
                    tags: Some(tags),
                },
            )
        })
        .collect();
    let enumerators = fbb.create_vector(&enumerators);

    let tags = object_tags(fbb, &v.tags);
    let file_info = file_info(fbb, &v.file_info);

    fb::Definer::create(
        fbb,
        &fb::DefinerArgs {
            name,
            definer_type: definer_type(v.definer_type),
            objects_used_in: Some(objects_used_in),
            enumerators: Some(enumerators),
            integer_type: integer_type(v.integer_type),
            tags: Some(tags),
            file_info: Some(file_info),
        },
    )
}

fn containers<'a>(
    fbb: &mut Fbb<'a>,
    v: &[IrContainer],
) -> WIPOffset<flatbuffers::Vector<'a, flatbuffers::ForwardsUOffset<fb::Container<'a>>>> {
    let v: Vec<_> = v.iter().map(|a| container(fbb, a)).collect();
    fbb.create_vector(&v)
}

fn container<'a>(fbb: &mut Fbb<'a>, v: &IrContainer) -> WIPOffset<fb::Container<'a>> {
    let name = string(fbb, &v.name);
    let object_type = object_type(fbb, v.object_type);
    let sizes = sizes(fbb, &v.sizes);
    let file_info = file_info(fbb, &v.file_info);
    let tags = object_tags(fbb, &v.tags);
    let members = struct_members(fbb, &v.members);

    let tests: Vec<_> = v.tests.iter().map(|a| test_case(fbb, a)).collect();
    let tests = fbb.create_vector(&tests);

    let optional = v.optional.as_ref().map(|a| optional(fbb, a));
    let prepared_objects = prepared_objects(fbb, &v.prepared_objects);

    fb::Container::create(
        fbb,
        &fb::ContainerArgs {
            name,
            object_type: Some(object_type),
            has_manual_size_field: v.has_manual_size_field,
            manual_size_subtraction: v.manual_size_subtraction.unwrap_or(0),
            sizes: Some(sizes),
            file_info: Some(file_info),
            only_has_io_error: v.only_has_io_error,
            tags: Some(tags),
            members: Some(members),
            tests: Some(tests),
            optional,
            prepared_objects: Some(prepared_objects),
        },
    )
}

fn object_type<'a>(fbb: &mut Fbb<'a>, v: IrContainerType) -> WIPOffset<fb::ObjectType<'a>> {
    let (kind_type, kind) = match v {
        IrContainerType::Struct => (
            fb::ObjectTypeKind::Struct,
            fb::ObjectTypeStruct::create(fbb, &fb::ObjectTypeStructArgs {}).as_union_value(),
        ),
        IrContainerType::CLogin(opcode) => (
            fb::ObjectTypeKind::CLogin,
            fb::ObjectTypeCLogin::create(fbb, &fb::ObjectTypeCLoginArgs { opcode })
                .as_union_value(),
        ),
        IrContainerType::SLogin(opcode) => (
            fb::ObjectTypeKind::SLogin,
            fb::ObjectTypeSLogin::create(fbb, &fb::ObjectTypeSLoginArgs { opcode })
                .as_union_value(),
        ),
        IrContainerType::Msg(opcode) => (
            fb::ObjectTypeKind::Msg,
            fb::ObjectTypeMsg::create(fbb, &fb::ObjectTypeMsgArgs { opcode }).as_union_value(),
        ),
        IrContainerType::CMsg(opcode) => (
            fb::ObjectTypeKind::CMsg,
            fb::ObjectTypeCMsg::create(fbb, &fb::ObjectTypeCMsgArgs { opcode }).as_union_value(),
        ),
        IrContainerType::SMsg(opcode) => (
            fb::ObjectTypeKind::SMsg,
            fb::ObjectTypeSMsg::create(fbb, &fb::ObjectTypeSMsgArgs { opcode }).as_union_value(),
        ),
    };

    fb::ObjectType::create(
        fbb,
        &fb::ObjectTypeArgs {
            kind_type,
            kind: Some(kind),
        },
    )
}

fn optional<'a>(fbb: &mut Fbb<'a>, v: &IrOptionalStatement) -> WIPOffset<fb::OptionalMembers<'a>> {
    let name = string(fbb, &v.name);
    let members = struct_members(fbb, &v.members);
    let prepared_objects = prepared_objects(fbb, &v.prepared_objects);
    fb::OptionalMembers::create(
        fbb,
        &fb::OptionalMembersArgs {
            name,
            members: Some(members),
            prepared_objects: Some(prepared_objects),
        },
    )
}

fn prepared_objects<'a>(
    fbb: &mut Fbb<'a>,
    v: &[IrPreparedObject],
) -> WIPOffset<flatbuffers::Vector<'a, flatbuffers::ForwardsUOffset<fb::PreparedObject<'a>>>> {
    let v: Vec<_> = v.iter().map(|a| prepared_object(fbb, a)).collect();
    fbb.create_vector(&v)
}

fn prepared_object<'a>(
    fbb: &mut Fbb<'a>,
    v: &IrPreparedObject,
) -> WIPOffset<fb::PreparedObject<'a>> {
    let name = string(fbb, &v.name);

    // BTreeMap iterates in byte order, which is the sort order flatbuffers requires for keys.
    let enumerators = v.enumerators.as_ref().map(|enumerators| {
        let entries: Vec<_> = enumerators
            .iter()
            .map(|(key, items)| {
                let key = string(fbb, key);
                let items = prepared_objects(fbb, items);
                let value = fb::PreparedObjectEnumeratorsValueList::create(
                    fbb,
                    &fb::PreparedObjectEnumeratorsValueListArgs { items: Some(items) },
                );
                fb::PreparedObjectEnumeratorsEntry::create(
                    fbb,
                    &fb::PreparedObjectEnumeratorsEntryArgs {
                        key,
                        value: Some(value),
                    },
                )
            })
            .collect();
        fbb.create_vector(&entries)
    });

    fb::PreparedObject::create(
        fbb,
        &fb::PreparedObjectArgs {
            name,
            is_else_if_flag: v.is_elseif_flag,
            enum_part_of_separate_statements: v.enum_part_of_separate_statements,
            enumerators,
            // The schema field is not optional, so a missing definer type is written as the default.
            definer_type: v.definer_type.map(definer_type).unwrap_or_default(),
        },
    )
}

fn struct_members<'a>(
    fbb: &mut Fbb<'a>,
    v: &[IrStructMember],
) -> WIPOffset<flatbuffers::Vector<'a, flatbuffers::ForwardsUOffset<fb::StructMember<'a>>>> {
    let v: Vec<_> = v.iter().map(|a| struct_member(fbb, a)).collect();
    fbb.create_vector(&v)
}

fn struct_member<'a>(fbb: &mut Fbb<'a>, v: &IrStructMember) -> WIPOffset<fb::StructMember<'a>> {
    let (kind_type, kind) = match v {
        IrStructMember::Definition(d) => (
            fb::StructMemberKind::Definition,
            definition(fbb, d).as_union_value(),
        ),
        IrStructMember::IfStatement(s) => (
            fb::StructMemberKind::IfStatement,
            if_statement(fbb, s).as_union_value(),
        ),
    };

    fb::StructMember::create(
        fbb,
        &fb::StructMemberArgs {
            kind_type,
            kind: Some(kind),
        },
    )
}

fn definition<'a>(
    fbb: &mut Fbb<'a>,
    v: &IrStructMemberDefinition,
) -> WIPOffset<fb::Definition<'a>> {
    let name = string(fbb, &v.name);
    let data_type = data_type(fbb, &v.data_type);
    let constant_value = v.constant_value.as_ref().map(|a| value(fbb, a));
    let used_as_size_in = opt_string(fbb, v.used_as_size_in.as_deref());
    let tags = member_tags(fbb, &v.tags);

    fb::Definition::create(
        fbb,
        &fb::DefinitionArgs {
            name,
            data_type: Some(data_type),
            constant_value,
            size_of_fields_before_size: v.size_of_fields_before_size.unwrap_or(0),
            used_as_size_in,
            used_in_if: v.used_in_if,
            tags: Some(tags),
        },
    )
}

fn if_statement<'a>(fbb: &mut Fbb<'a>, v: &IrIfStatement) -> WIPOffset<fb::IfStatement<'a>> {
    let variable_name = string(fbb, &v.variable_name);
    let values = strings(fbb, &v.values);
    let members = struct_members(fbb, &v.members);
    let else_if_statements: Vec<_> = v
        .else_if_statements
        .iter()
        .map(|a| if_statement(fbb, a))
        .collect();
    let else_if_statements = fbb.create_vector(&else_if_statements);
    let original_type = data_type(fbb, &v.original_type);

    fb::IfStatement::create(
        fbb,
        &fb::IfStatementArgs {
            variable_name,
            definer_type: definer_type(v.definer_type),
            values: Some(values),
            members: Some(members),
            else_if_statements: Some(else_if_statements),
            original_type: Some(original_type),
            part_of_separate_if_statement: v.part_of_separate_if_statement,
            is_else_if_flag: v.is_else_if_flag,
        },
    )
}

fn data_type<'a>(fbb: &mut Fbb<'a>, v: &IrType) -> WIPOffset<fb::DataType<'a>> {
    macro_rules! empty {
        ($kind:ident, $table:ident, $args:ident) => {
            (
                fb::DataTypeKind::$kind,
                fb::$table::create(fbb, &fb::$args {}).as_union_value(),
            )
        };
    }

    let (kind_type, kind) = match v {
        IrType::Integer { integer_type: i } => (
            fb::DataTypeKind::Integer,
            fb::DataTypeInteger::create(
                fbb,
                &fb::DataTypeIntegerArgs {
                    integer_type: integer_type(*i),
                },
            )
            .as_union_value(),
        ),
        IrType::Bool { integer_type: i } => (
            fb::DataTypeKind::Bool,
            fb::DataTypeBool::create(
                fbb,
                &fb::DataTypeBoolArgs {
                    integer_type: integer_type(*i),
                },
            )
            .as_union_value(),
        ),
        IrType::Array(array) => (fb::DataTypeKind::Array, data_type_array(fbb, array)),
        IrType::Enum {
            type_name,
            integer_type: i,
            tags,
            upcast,
        } => {
            let type_name = string(fbb, type_name);
            let tags = object_tags(fbb, tags);
            (
                fb::DataTypeKind::Enum,
                fb::DataTypeEnum::create(
                    fbb,
                    &fb::DataTypeEnumArgs {
                        type_name,
                        integer_type: integer_type(*i),
                        tags: Some(tags),
                        upcast: *upcast,
                    },
                )
                .as_union_value(),
            )
        }
        IrType::Flag {
            type_name,
            integer_type: i,
            tags,
            upcast,
        } => {
            let type_name = string(fbb, type_name);
            let tags = object_tags(fbb, tags);
            (
                fb::DataTypeKind::Flag,
                fb::DataTypeFlag::create(
                    fbb,
                    &fb::DataTypeFlagArgs {
                        type_name,
                        integer_type: integer_type(*i),
                        tags: Some(tags),
                        upcast: *upcast,
                    },
                )
                .as_union_value(),
            )
        }
        IrType::Struct { struct_data } => (
            fb::DataTypeKind::Struct,
            container(fbb, struct_data).as_union_value(),
        ),
        IrType::DateTime => empty!(DateTime, DataTypeDateTime, DataTypeDateTimeArgs),
        IrType::PackedGuid => empty!(PackedGuid, DataTypePackedGuid, DataTypePackedGuidArgs),
        IrType::Guid => empty!(Guid, DataTypeGuid, DataTypeGuidArgs),
        IrType::NamedGuid => empty!(NamedGuid, DataTypeNamedGuid, DataTypeNamedGuidArgs),
        IrType::FloatingPoint => empty!(
            FloatingPoint,
            DataTypeFloatingPoint,
            DataTypeFloatingPointArgs
        ),
        IrType::CString => empty!(CString, DataTypeCString, DataTypeCStringArgs),
        IrType::SizedCString => {
            empty!(SizedCString, DataTypeSizedCString, DataTypeSizedCStringArgs)
        }
        IrType::String => empty!(String, DataTypeString, DataTypeStringArgs),
        IrType::UpdateMask => empty!(UpdateMask, DataTypeUpdateMask, DataTypeUpdateMaskArgs),
        IrType::AuraMask => empty!(AuraMask, DataTypeAuraMask, DataTypeAuraMaskArgs),
        IrType::MonsterMoveSpline => empty!(
            MonsterMoveSpline,
            DataTypeMonsterMoveSpline,
            DataTypeMonsterMoveSplineArgs
        ),
        IrType::AchievementDoneArray => empty!(
            AchievementDoneArray,
            DataTypeAchievementDoneArray,
            DataTypeAchievementDoneArrayArgs
        ),
        IrType::AchievementInProgressArray => empty!(
            AchievementInProgressArray,
            DataTypeAchievementInProgressArray,
            DataTypeAchievementInProgressArrayArgs
        ),
        IrType::EnchantMask => empty!(EnchantMask, DataTypeEnchantMask, DataTypeEnchantMaskArgs),
        IrType::InspectTalentGearMask => empty!(
            InspectTalentGearMask,
            DataTypeInspectTalentGearMask,
            DataTypeInspectTalentGearMaskArgs
        ),
        IrType::Gold => empty!(Gold, DataTypeGold, DataTypeGoldArgs),
        IrType::Population => empty!(Population, DataTypePopulation, DataTypePopulationArgs),
        IrType::Level => empty!(Level, DataTypeLevel, DataTypeLevelArgs),
        IrType::Level16 => empty!(Level16, DataTypeLevel16, DataTypeLevel16Args),
        IrType::Level32 => empty!(Level32, DataTypeLevel32, DataTypeLevel32Args),
        IrType::VariableItemRandomProperty => empty!(
            VariableItemRandomProperty,
            DataTypeVariableItemRandomProperty,
            DataTypeVariableItemRandomPropertyArgs
        ),
        IrType::AddonArray => empty!(AddonArray, DataTypeAddonArray, DataTypeAddonArrayArgs),
        IrType::IpAddress => empty!(IpAddress, DataTypeIpAddress, DataTypeIpAddressArgs),
        IrType::Seconds => empty!(Seconds, DataTypeSeconds, DataTypeSecondsArgs),
        IrType::Milliseconds => {
            empty!(Milliseconds, DataTypeMilliseconds, DataTypeMillisecondsArgs)
        }
        IrType::Spell => empty!(Spell, DataTypeSpell, DataTypeSpellArgs),
        IrType::Spell16 => empty!(Spell16, DataTypeSpell16, DataTypeSpell16Args),
        IrType::Item => empty!(Item, DataTypeItem, DataTypeItemArgs),
        IrType::CacheMask => empty!(CacheMask, DataTypeCacheMask, DataTypeCacheMaskArgs),
        IrType::NegativeAuraMask => empty!(
            NegativeAuraMask,
            DataTypeNegativeAuraMask,
            DataTypeNegativeAuraMaskArgs
        ),
    };

    fb::DataType::create(
        fbb,
        &fb::DataTypeArgs {
            kind_type,
            kind: Some(kind),
        },
    )
}

fn data_type_array<'a>(fbb: &mut Fbb<'a>, v: &IrArray) -> WIPOffset<flatbuffers::UnionWIPOffset> {
    let (kind_type, kind) = match &v.inner_type {
        IrArrayType::Integer { integer_type: i } => (
            fb::ArrayTypeKind::Integer,
            fb::ArrayTypeInteger::create(
                fbb,
                &fb::ArrayTypeIntegerArgs {
                    integer_type: integer_type(*i),
                },
            )
            .as_union_value(),
        ),
        IrArrayType::Struct { struct_data } => (
            fb::ArrayTypeKind::Struct,
            container(fbb, struct_data).as_union_value(),
        ),
        IrArrayType::CString => (
            fb::ArrayTypeKind::CString,
            fb::ArrayTypeCString::create(fbb, &fb::ArrayTypeCStringArgs {}).as_union_value(),
        ),
        IrArrayType::Guid => (
            fb::ArrayTypeKind::Guid,
            fb::ArrayTypeGuid::create(fbb, &fb::ArrayTypeGuidArgs {}).as_union_value(),
        ),
        IrArrayType::PackedGuid => (
            fb::ArrayTypeKind::PackedGuid,
            fb::ArrayTypePackedGuid::create(fbb, &fb::ArrayTypePackedGuidArgs {}).as_union_value(),
        ),
        IrArrayType::Spell => (
            fb::ArrayTypeKind::Spell,
            fb::ArrayTypeSpell::create(fbb, &fb::ArrayTypeSpellArgs {}).as_union_value(),
        ),
    };
    let inner_type = fb::ArrayType::create(
        fbb,
        &fb::ArrayTypeArgs {
            kind_type,
            kind: Some(kind),
        },
    );
    let size = array_size(fbb, &v.size);

    fb::DataTypeArray::create(
        fbb,
        &fb::DataTypeArrayArgs {
            inner_type: Some(inner_type),
            size_: Some(size),
            compressed: v.compressed,
        },
    )
    .as_union_value()
}

fn array_size<'a>(fbb: &mut Fbb<'a>, v: &IrArraySize) -> WIPOffset<fb::ArraySize<'a>> {
    let (kind_type, kind) = match v {
        IrArraySize::Fixed(size) => {
            let size = string(fbb, size);
            (
                fb::ArraySizeKind::Fixed,
                fb::ArraySizeFixed::create(fbb, &fb::ArraySizeFixedArgs { size_: size })
                    .as_union_value(),
            )
        }
        IrArraySize::Variable(size) => {
            let size = string(fbb, size);
            (
                fb::ArraySizeKind::Variable,
                fb::ArraySizeVariable::create(fbb, &fb::ArraySizeVariableArgs { size_: size })
                    .as_union_value(),
            )
        }
        IrArraySize::Endless => (
            fb::ArraySizeKind::Endless,
            fb::ArraySizeEndless::create(fbb, &fb::ArraySizeEndlessArgs {}).as_union_value(),
        ),
    };

    fb::ArraySize::create(
        fbb,
        &fb::ArraySizeArgs {
            kind_type,
            kind: Some(kind),
        },
    )
}

fn test_case<'a>(fbb: &mut Fbb<'a>, v: &IrTestCase) -> WIPOffset<fb::TestCase<'a>> {
    let subject = string(fbb, &v.subject);
    let members = test_case_members(fbb, &v.members);
    let raw_bytes = fbb.create_vector(&v.raw_bytes);
    let tags = object_tags(fbb, &v.tags);
    let file_info = file_info(fbb, &v.file_info);

    fb::TestCase::create(
        fbb,
        &fb::TestCaseArgs {
            subject,
            members: Some(members),
            raw_bytes: Some(raw_bytes),
            tags: Some(tags),
            file_info: Some(file_info),
        },
    )
}

fn test_case_members<'a>(
    fbb: &mut Fbb<'a>,
    v: &[IrTestCaseMember],
) -> WIPOffset<flatbuffers::Vector<'a, flatbuffers::ForwardsUOffset<fb::TestCaseMember<'a>>>> {
    let v: Vec<_> = v.iter().map(|a| test_case_member(fbb, a)).collect();
    fbb.create_vector(&v)
}

fn test_case_member<'a>(
    fbb: &mut Fbb<'a>,
    v: &IrTestCaseMember,
) -> WIPOffset<fb::TestCaseMember<'a>> {
    let variable_name = string(fbb, &v.variable_name);
    let value = test_value(fbb, &v.value);
    let tags = member_tags(fbb, &v.tags);

    fb::TestCaseMember::create(
        fbb,
        &fb::TestCaseMemberArgs {
            variable_name,
            value: Some(value),
            tags: Some(tags),
        },
    )
}

fn test_value<'a>(fbb: &mut Fbb<'a>, v: &IrTestValue) -> WIPOffset<fb::TestCaseValue<'a>> {
    let (kind_type, kind) = match v {
        IrTestValue::Integer(a) => (
            fb::TestCaseValueKind::Integer,
            value(fbb, a).as_union_value(),
        ),
        IrTestValue::DateTime(a) => (
            fb::TestCaseValueKind::DateTime,
            value(fbb, a).as_union_value(),
        ),
        IrTestValue::Guid(a) => (fb::TestCaseValueKind::Guid, value(fbb, a).as_union_value()),
        IrTestValue::Enum(a) => (fb::TestCaseValueKind::Enum, value(fbb, a).as_union_value()),
        IrTestValue::IpAddress(a) => (
            fb::TestCaseValueKind::IpAddress,
            value(fbb, a).as_union_value(),
        ),
        IrTestValue::Seconds(a) => (
            fb::TestCaseValueKind::Seconds,
            value(fbb, a).as_union_value(),
        ),
        IrTestValue::Milliseconds(a) => (
            fb::TestCaseValueKind::Milliseconds,
            value(fbb, a).as_union_value(),
        ),
        IrTestValue::Gold(a) => (fb::TestCaseValueKind::Gold, value(fbb, a).as_union_value()),
        IrTestValue::Level(a) => (fb::TestCaseValueKind::Level, value(fbb, a).as_union_value()),
        IrTestValue::Bool(content) => (
            fb::TestCaseValueKind::Bool,
            fb::TestCaseValueBool::create(fbb, &fb::TestCaseValueBoolArgs { content: *content })
                .as_union_value(),
        ),
        IrTestValue::Population(content) => (
            fb::TestCaseValueKind::Population,
            fb::TestCaseValuePopulation::create(
                fbb,
                &fb::TestCaseValuePopulationArgs { content: *content },
            )
            .as_union_value(),
        ),
        IrTestValue::FloatingPoint {
            value,
            original_string,
        } => {
            let original_string = string(fbb, original_string);
            (
                fb::TestCaseValueKind::FloatingPoint,
                fb::FloatingPointValue::create(
                    fbb,
                    &fb::FloatingPointValueArgs {
                        value: *value,
                        original_string,
                    },
                )
                .as_union_value(),
            )
        }
        IrTestValue::Array { values, size } => {
            let values = strings(fbb, values);
            let size = array_size(fbb, size);
            (
                fb::TestCaseValueKind::Array,
                fb::TestCaseValueArray::create(
                    fbb,
                    &fb::TestCaseValueArrayArgs {
                        values: Some(values),
                        size_: Some(size),
                    },
                )
                .as_union_value(),
            )
        }
        IrTestValue::String(content) => {
            let content = string(fbb, content);
            (
                fb::TestCaseValueKind::String,
                fb::TestCaseValueString::create(fbb, &fb::TestCaseValueStringArgs { content })
                    .as_union_value(),
            )
        }
        IrTestValue::Flag(content) => {
            let content = strings(fbb, content);
            (
                fb::TestCaseValueKind::Flag,
                fb::TestCaseValueFlag::create(
                    fbb,
                    &fb::TestCaseValueFlagArgs {
                        content: Some(content),
                    },
                )
                .as_union_value(),
            )
        }
        IrTestValue::SubObject { type_name, members } => {
            let type_name = string(fbb, type_name);
            let members = test_case_members(fbb, members);
            (
                fb::TestCaseValueKind::SubObject,
                fb::TestCaseValueSubObject::create(
                    fbb,
                    &fb::TestCaseValueSubObjectArgs {
                        type_name,
                        members: Some(members),
                    },
                )
                .as_union_value(),
            )
        }
        IrTestValue::ArrayOfSubObject {
            type_name,
            members,
            size,
        } => {
            let type_name = string(fbb, type_name);
            let members: Vec<_> = members
                .iter()
                .map(|items| {
                    let items = test_case_members(fbb, items);
                    fb::TestCaseMemberList::create(
                        fbb,
                        &fb::TestCaseMemberListArgs { items: Some(items) },
                    )
                })
                .collect();
            let members = fbb.create_vector(&members);
            let size = array_size(fbb, size);
            (
                fb::TestCaseValueKind::ArrayOfSubObject,
                fb::TestCaseValueArrayOfSubObject::create(
                    fbb,
                    &fb::TestCaseValueArrayOfSubObjectArgs {
                        type_name,
                        members: Some(members),
                        size_: Some(size),
                    },
                )
                .as_union_value(),
            )
        }
        IrTestValue::MonsterMoveSpline(points) => {
            let content: Vec<_> = points
                .iter()
                .map(|p| {
                    fb::MonsterMoveSplinePoint::create(
                        fbb,
                        &fb::MonsterMoveSplinePointArgs {
                            x: p.x,
                            y: p.y,
                            z: p.z,
                        },
                    )
                })
                .collect();
            let content = fbb.create_vector(&content);
            (
                fb::TestCaseValueKind::MonsterMoveSpline,
                fb::TestCaseValueMonsterMoveSpline::create(
                    fbb,
                    &fb::TestCaseValueMonsterMoveSplineArgs {
                        content: Some(content),
                    },
                )
                .as_union_value(),
            )
        }
        IrTestValue::UpdateMask(values) => {
            let content: Vec<_> = values
                .iter()
                .map(|a| {
                    let name = string(fbb, &a.update_mask_name);
                    let value = string(fbb, &a.update_mask_value);
                    fb::UpdateMaskValue::create(
                        fbb,
                        &fb::UpdateMaskValueArgs {
                            type_: test_update_mask_object_type(a.update_mask_type),
                            name,
                            value,
                        },
                    )
                })
                .collect();
            let content = fbb.create_vector(&content);
            (
                fb::TestCaseValueKind::UpdateMask,
                fb::TestCaseValueUpdateMask::create(
                    fbb,
                    &fb::TestCaseValueUpdateMaskArgs {
                        content: Some(content),
                    },
                )
                .as_union_value(),
            )
        }
        IrTestValue::Mask(_) => {
            todo!()
        }
    };

    fb::TestCaseValue::create(
        fbb,
        &fb::TestCaseValueArgs {
            kind_type,
            kind: Some(kind),
        },
    )
}

fn update_masks<'a>(
    fbb: &mut Fbb<'a>,
    v: &[IrUpdateMaskMember],
) -> WIPOffset<flatbuffers::Vector<'a, flatbuffers::ForwardsUOffset<fb::UpdateMask<'a>>>> {
    let v: Vec<_> = v.iter().map(|a| update_mask(fbb, a)).collect();
    fbb.create_vector(&v)
}

fn update_mask<'a>(fbb: &mut Fbb<'a>, v: &IrUpdateMaskMember) -> WIPOffset<fb::UpdateMask<'a>> {
    let name = string(fbb, v.name);
    let data_type = update_mask_data_type(fbb, &v.data_type);

    fb::UpdateMask::create(
        fbb,
        &fb::UpdateMaskArgs {
            object_type: update_mask_object_type(v.object_type),
            name,
            offset: v.offset.try_into().unwrap(),
            size_: v.size.try_into().unwrap(),
            data_type: Some(data_type),
        },
    )
}

fn byte_type<'a>(fbb: &mut Fbb<'a>, v: &ByteType) -> WIPOffset<fb::ByteType<'a>> {
    let name = string(fbb, v.name);
    let (kind_type, kind) = match v.ty {
        ByteInnerTy::Byte => (
            fb::ByteTypeInnerTypeKind::Byte,
            fb::ByteTypeInnerTypeByte::create(fbb, &fb::ByteTypeInnerTypeByteArgs {})
                .as_union_value(),
        ),
        ByteInnerTy::Definer(byte_type) => {
            let byte_type = string(fbb, byte_type);
            (
                fb::ByteTypeInnerTypeKind::Definer,
                fb::ByteTypeInnerTypeDefiner::create(
                    fbb,
                    &fb::ByteTypeInnerTypeDefinerArgs { byte_type },
                )
                .as_union_value(),
            )
        }
    };
    let inner_type = fb::ByteTypeInnerType::create(
        fbb,
        &fb::ByteTypeInnerTypeArgs {
            kind_type,
            kind: Some(kind),
        },
    );

    fb::ByteType::create(
        fbb,
        &fb::ByteTypeArgs {
            name,
            inner_type: Some(inner_type),
        },
    )
}

fn short_type<'a>(fbb: &mut Fbb<'a>, v: &ShortType) -> WIPOffset<fb::TwoShortType<'a>> {
    let name = string(fbb, v.name);
    let (kind_type, kind) = match v.ty {
        ShortInnerTy::Short => (
            fb::TwoShortTypeInnerTypeKind::Short,
            fb::TwoShortTypeInnerTypeShort::create(fbb, &fb::TwoShortTypeInnerTypeShortArgs {})
                .as_union_value(),
        ),
        ShortInnerTy::Definer(two_short_type) => {
            let two_short_type = string(fbb, two_short_type);
            (
                fb::TwoShortTypeInnerTypeKind::Definer,
                fb::TwoShortTypeInnerTypeDefiner::create(
                    fbb,
                    &fb::TwoShortTypeInnerTypeDefinerArgs { two_short_type },
                )
                .as_union_value(),
            )
        }
    };
    let inner_type = fb::TwoShortTypeInnerType::create(
        fbb,
        &fb::TwoShortTypeInnerTypeArgs {
            kind_type,
            kind: Some(kind),
        },
    );

    fb::TwoShortType::create(
        fbb,
        &fb::TwoShortTypeArgs {
            name,
            inner_type: Some(inner_type),
        },
    )
}

fn update_mask_data_type<'a>(
    fbb: &mut Fbb<'a>,
    v: &IrUpdateMaskType,
) -> WIPOffset<fb::UpdateMaskDataType<'a>> {
    let (kind_type, kind) = match v {
        IrUpdateMaskType::Guid => (
            fb::UpdateMaskDataTypeKind::Guid,
            fb::UpdateMaskDataTypeGuid::create(fbb, &fb::UpdateMaskDataTypeGuidArgs {})
                .as_union_value(),
        ),
        IrUpdateMaskType::Int => (
            fb::UpdateMaskDataTypeKind::Int,
            fb::UpdateMaskDataTypeInt::create(fbb, &fb::UpdateMaskDataTypeIntArgs {})
                .as_union_value(),
        ),
        IrUpdateMaskType::Float => (
            fb::UpdateMaskDataTypeKind::Float,
            fb::UpdateMaskDataTypeFloat::create(fbb, &fb::UpdateMaskDataTypeFloatArgs {})
                .as_union_value(),
        ),
        IrUpdateMaskType::TwoShort { first, second } => {
            let first = short_type(fbb, first);
            let second = short_type(fbb, second);
            (
                fb::UpdateMaskDataTypeKind::TwoShort,
                fb::UpdateMaskDataTypeTwoShort::create(
                    fbb,
                    &fb::UpdateMaskDataTypeTwoShortArgs {
                        first: Some(first),
                        second: Some(second),
                    },
                )
                .as_union_value(),
            )
        }
        IrUpdateMaskType::Bytes {
            first,
            second,
            third,
            fourth,
        } => {
            let first = byte_type(fbb, first);
            let second = byte_type(fbb, second);
            let third = byte_type(fbb, third);
            let fourth = byte_type(fbb, fourth);
            (
                fb::UpdateMaskDataTypeKind::Bytes,
                fb::UpdateMaskDataTypeBytes::create(
                    fbb,
                    &fb::UpdateMaskDataTypeBytesArgs {
                        first: Some(first),
                        second: Some(second),
                        third: Some(third),
                        fourth: Some(fourth),
                    },
                )
                .as_union_value(),
            )
        }
        IrUpdateMaskType::GuidArrayUsingEnum {
            definer: d,
            variable_name,
        } => {
            let d = definer(fbb, d);
            let variable_name = string(fbb, variable_name);
            (
                fb::UpdateMaskDataTypeKind::GuidArrayUsingEnum,
                fb::UpdateMaskDataTypeGuidArrayUsingEnum::create(
                    fbb,
                    &fb::UpdateMaskDataTypeGuidArrayUsingEnumArgs {
                        definer: Some(d),
                        variable_name,
                    },
                )
                .as_union_value(),
            )
        }
        IrUpdateMaskType::ArrayOfInteger {
            integer_type: i,
            definer: d,
            variable_name,
            index_origin,
            size,
        } => {
            let d = definer(fbb, d);
            let variable_name = string(fbb, variable_name);
            (
                fb::UpdateMaskDataTypeKind::ArrayOfInteger,
                fb::UpdateMaskDataTypeArrayOfInteger::create(
                    fbb,
                    &fb::UpdateMaskDataTypeArrayOfIntegerArgs {
                        integer_type: integer_type(*i),
                        definer: Some(d),
                        variable_name,
                        index_origin: *index_origin,
                        size_: *size,
                    },
                )
                .as_union_value(),
            )
        }
        IrUpdateMaskType::ArrayOfStruct {
            variable_name,
            size,
            update_mask_struct: s,
        } => {
            let s = update_mask_struct(fbb, s);
            let variable_name = string(fbb, variable_name);
            (
                fb::UpdateMaskDataTypeKind::ArrayOfStruct,
                fb::UpdateMaskDataTypeArrayOfStruct::create(
                    fbb,
                    &fb::UpdateMaskDataTypeArrayOfStructArgs {
                        update_mask_struct: Some(s),
                        size_: *size,
                        variable_name,
                    },
                )
                .as_union_value(),
            )
        }
    };

    fb::UpdateMaskDataType::create(
        fbb,
        &fb::UpdateMaskDataTypeArgs {
            kind_type,
            kind: Some(kind),
        },
    )
}

fn update_mask_struct<'a>(
    fbb: &mut Fbb<'a>,
    v: &IrUpdateMaskStruct,
) -> WIPOffset<fb::UpdateMaskStruct<'a>> {
    let name = string(fbb, &v.name);
    let sizes = sizes(fbb, &v.sizes);
    let file_info = file_info(fbb, &v.file_info);
    let tags = object_tags(fbb, &v.tags);

    let members: Vec<_> = v
        .members
        .iter()
        .map(|items| {
            let items: Vec<_> = items
                .iter()
                .map(|a| {
                    let member = definition(fbb, &a.member);
                    fb::UpdateMaskStructMember::create(
                        fbb,
                        &fb::UpdateMaskStructMemberArgs {
                            member: Some(member),
                            offset: a.offset,
                            size_: a.size,
                        },
                    )
                })
                .collect();
            let items = fbb.create_vector(&items);
            fb::UpdateMaskStructMemberList::create(
                fbb,
                &fb::UpdateMaskStructMemberListArgs { items: Some(items) },
            )
        })
        .collect();
    let members = fbb.create_vector(&members);

    fb::UpdateMaskStruct::create(
        fbb,
        &fb::UpdateMaskStructArgs {
            name,
            sizes: Some(sizes),
            file_info: Some(file_info),
            tags: Some(tags),
            members: Some(members),
        },
    )
}
