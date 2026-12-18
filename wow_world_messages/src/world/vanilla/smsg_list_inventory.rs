use std::io::{Read, Write};

use crate::Guid;
use crate::vanilla::ListInventoryItem;

/// if `amount_of_items` is 0 it is supposedly followed by a single u8 with 0 to say that vendor has no items.
/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/item/smsg_list_inventory.wowm:29`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/item/smsg_list_inventory.wowm#L29):
/// ```text
/// smsg SMSG_LIST_INVENTORY = 0x019F {
///     Guid vendor;
///     u8 amount_of_items;
///     ListInventoryItem[amount_of_items] items;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_LIST_INVENTORY {
    pub vendor: Guid,
    pub items: Vec<ListInventoryItem>,
}

impl crate::private::Sealed for SMSG_LIST_INVENTORY {}
impl SMSG_LIST_INVENTORY {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(9..=7177).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // vendor: Guid
        let vendor = crate::util::read_guid(&mut r)?;

        // amount_of_items: u8
        let amount_of_items = crate::util::read_u8_le(&mut r)?;

        // items: ListInventoryItem[amount_of_items]
        let items = {
            let mut items = Vec::with_capacity(amount_of_items as usize);
            for _ in 0..amount_of_items {
                items.push(ListInventoryItem::read(&mut r)?);
            }
            items
        };

        Ok(Self {
            vendor,
            items,
        })
    }

}

impl crate::Message for SMSG_LIST_INVENTORY {
    const OPCODE: u32 = 0x019f;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_LIST_INVENTORY"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // vendor: Guid
        w.write_all(&self.vendor.guid().to_le_bytes())?;

        // amount_of_items: u8
        w.write_all(&(self.items.len() as u8).to_le_bytes())?;

        // items: ListInventoryItem[amount_of_items]
        for i in self.items.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(415, "SMSG_LIST_INVENTORY", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_LIST_INVENTORY {}

impl SMSG_LIST_INVENTORY {
    pub(crate) fn size(&self) -> usize {
        8 // vendor: Guid
        + 1 // amount_of_items: u8
        + self.items.len() * 28 // items: ListInventoryItem[amount_of_items]
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::SMSG_LIST_INVENTORY;
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 237] = [ 0x00, 0xEB, 0x9F, 0x01, 0x50, 0x38, 0x01, 0xBD, 0x04,
         0x00, 0x30, 0xF1, 0x08, 0x01, 0x00, 0x00, 0x00, 0x4B, 0x09, 0x00, 0x00,
         0xA7, 0x08, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x4B, 0x00, 0x00, 0x00,
         0x37, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00,
         0x4D, 0x09, 0x00, 0x00, 0xA9, 0x08, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF,
         0x4B, 0x00, 0x00, 0x00, 0x28, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
         0x03, 0x00, 0x00, 0x00, 0x4C, 0x09, 0x00, 0x00, 0xF6, 0x1A, 0x00, 0x00,
         0xFF, 0xFF, 0xFF, 0xFF, 0x25, 0x00, 0x00, 0x00, 0x12, 0x00, 0x00, 0x00,
         0x01, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x4F, 0x09, 0x00, 0x00,
         0xF7, 0x1A, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x39, 0x00, 0x00, 0x00,
         0x19, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00,
         0x50, 0x09, 0x00, 0x00, 0xF8, 0x1A, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF,
         0x25, 0x00, 0x00, 0x00, 0x12, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
         0x06, 0x00, 0x00, 0x00, 0x51, 0x09, 0x00, 0x00, 0xF9, 0x1A, 0x00, 0x00,
         0xFF, 0xFF, 0xFF, 0xFF, 0x25, 0x00, 0x00, 0x00, 0x12, 0x00, 0x00, 0x00,
         0x01, 0x00, 0x00, 0x00, 0x07, 0x00, 0x00, 0x00, 0x20, 0x43, 0x00, 0x00,
         0x30, 0x48, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x22, 0x00, 0x00, 0x00,
         0x19, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00,
         0x51, 0x08, 0x00, 0x00, 0xE6, 0x48, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF,
         0x4D, 0x00, 0x00, 0x00, 0x23, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_LIST_INVENTORY {
        SMSG_LIST_INVENTORY {
            vendor: Guid::new(0xF1300004BD013850),
            items: vec![
                ListInventoryItem {
                    item_stack_count: 0x1,
                    item: 0x94B,
                    item_display_id: 0x8A7,
                    max_items: 0xFFFFFFFF,
                    price: Gold::try_from(0x4B).unwrap(),
                    max_durability: 0x37,
                    durability: 0x1,
                },
                ListInventoryItem {
                    item_stack_count: 0x2,
                    item: 0x94D,
                    item_display_id: 0x8A9,
                    max_items: 0xFFFFFFFF,
                    price: Gold::try_from(0x4B).unwrap(),
                    max_durability: 0x28,
                    durability: 0x1,
                },
                ListInventoryItem {
                    item_stack_count: 0x3,
                    item: 0x94C,
                    item_display_id: 0x1AF6,
                    max_items: 0xFFFFFFFF,
                    price: Gold::try_from(0x25).unwrap(),
                    max_durability: 0x12,
                    durability: 0x1,
                },
                ListInventoryItem {
                    item_stack_count: 0x4,
                    item: 0x94F,
                    item_display_id: 0x1AF7,
                    max_items: 0xFFFFFFFF,
                    price: Gold::try_from(0x39).unwrap(),
                    max_durability: 0x19,
                    durability: 0x1,
                },
                ListInventoryItem {
                    item_stack_count: 0x5,
                    item: 0x950,
                    item_display_id: 0x1AF8,
                    max_items: 0xFFFFFFFF,
                    price: Gold::try_from(0x25).unwrap(),
                    max_durability: 0x12,
                    durability: 0x1,
                },
                ListInventoryItem {
                    item_stack_count: 0x6,
                    item: 0x951,
                    item_display_id: 0x1AF9,
                    max_items: 0xFFFFFFFF,
                    price: Gold::try_from(0x25).unwrap(),
                    max_durability: 0x12,
                    durability: 0x1,
                },
                ListInventoryItem {
                    item_stack_count: 0x7,
                    item: 0x4320,
                    item_display_id: 0x4830,
                    max_items: 0xFFFFFFFF,
                    price: Gold::try_from(0x22).unwrap(),
                    max_durability: 0x19,
                    durability: 0x1,
                },
                ListInventoryItem {
                    item_stack_count: 0x8,
                    item: 0x851,
                    item_display_id: 0x48E6,
                    max_items: 0xFFFFFFFF,
                    price: Gold::try_from(0x4D).unwrap(),
                    max_durability: 0x23,
                    durability: 0x1,
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/item/smsg_list_inventory.wowm` line 48.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_list_inventory0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LIST_INVENTORY(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LIST_INVENTORY, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/smsg_list_inventory.wowm` line 48.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_list_inventory0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LIST_INVENTORY(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LIST_INVENTORY, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/smsg_list_inventory.wowm` line 48.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_list_inventory0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LIST_INVENTORY(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LIST_INVENTORY, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

