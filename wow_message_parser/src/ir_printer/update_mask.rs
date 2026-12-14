use serde::Serialize;

use crate::ir_printer::container::{container_to_update_mask_ir, IrUpdateMaskStruct};
use crate::ir_printer::definer::{definer_to_ir, IrDefiner};
use crate::parser::types::objects::Objects;
use crate::parser::types::version::MajorWorldVersion;
use crate::rust_printer::{
    ByteType, ShortType, UpdateMaskDataType, UpdateMaskMember, UpdateMaskObjectType,
};

#[derive(Serialize, Debug)]
pub(crate) struct IrUpdateMaskMember {
    pub(super) object_type: UpdateMaskObjectType,
    pub(super) name: &'static str,
    pub(super) offset: i32,
    pub(super) size: i32,
    pub(super) data_type: IrUpdateMaskType,
}

impl IrUpdateMaskMember {
    pub(crate) fn new_array(
        fields: &[UpdateMaskMember],
        o: &Objects,
        version: MajorWorldVersion,
    ) -> Vec<Self> {
        let mut members = Vec::with_capacity(fields.len());

        for field in fields {
            let data_type = match field.ty() {
                UpdateMaskDataType::Guid => IrUpdateMaskType::Guid,
                UpdateMaskDataType::Int => IrUpdateMaskType::Int,
                UpdateMaskDataType::Float => IrUpdateMaskType::Float,
                UpdateMaskDataType::TwoShort(a, b) => IrUpdateMaskType::TwoShort {
                    first: a,
                    second: b,
                },
                UpdateMaskDataType::Bytes(first, second, third, fourth) => {
                    IrUpdateMaskType::Bytes {
                        first,
                        second,
                        third,
                        fourth,
                    }
                }
                UpdateMaskDataType::GuidArrayUsingEnum {
                    name,
                    variable_name,
                    ..
                } => IrUpdateMaskType::GuidArrayUsingEnum {
                    definer: definer_to_ir(o.get_world_enum(name, version)),
                    variable_name,
                },
                UpdateMaskDataType::ArrayOfInteger {
                    integer_type,
                    name,
                    variable_name,
                    index_origin,
                    size,
                    ..
                } => IrUpdateMaskType::ArrayOfInteger {
                    integer_type: super::IrIntegerType::from_integer_type(&integer_type),
                    definer: definer_to_ir(o.get_world_enum(name, version)),
                    variable_name,
                    index_origin,
                    size,
                },
                UpdateMaskDataType::ArrayOfStruct {
                    name,
                    variable_name,
                    size,
                    ..
                } => IrUpdateMaskType::ArrayOfStruct {
                    variable_name,
                    size,
                    update_mask_struct: container_to_update_mask_ir(
                        o.get_world_struct(name, version),
                    ),
                },
            };

            members.push(IrUpdateMaskMember {
                object_type: field.object_ty(),
                name: field.name(),
                offset: field.offset(),
                size: field.size(),
                data_type,
            });
        }

        members
    }
}

#[derive(Serialize, Debug)]
#[serde(tag = "update_mask_type_tag", content = "content")]
pub(crate) enum IrUpdateMaskType {
    Guid,
    Int,
    Float,
    TwoShort {
        first: ShortType,
        second: ShortType,
    },
    Bytes {
        first: ByteType,
        second: ByteType,
        third: ByteType,
        fourth: ByteType,
    },
    GuidArrayUsingEnum {
        definer: IrDefiner,
        variable_name: &'static str,
    },
    ArrayOfInteger {
        integer_type: super::IrIntegerType,
        definer: IrDefiner,
        variable_name: &'static str,
        index_origin: u32,
        size: i32,
    },
    ArrayOfStruct {
        variable_name: &'static str,
        size: i32,
        update_mask_struct: IrUpdateMaskStruct,
    },
}
