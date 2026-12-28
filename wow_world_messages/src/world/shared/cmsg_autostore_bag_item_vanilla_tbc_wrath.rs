use std::io::{Read, Write};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/item/cmsg_autostore_bag_item.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/item/cmsg_autostore_bag_item.wowm#L1):
/// ```text
/// cmsg CMSG_AUTOSTORE_BAG_ITEM = 0x010B {
///     u8 source_bag;
///     u8 source_slot;
///     u8 destination_bag;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CMSG_AUTOSTORE_BAG_ITEM {
    pub source_bag: u8,
    pub source_slot: u8,
    pub destination_bag: u8,
}

impl crate::private::Sealed for CMSG_AUTOSTORE_BAG_ITEM {}
impl CMSG_AUTOSTORE_BAG_ITEM {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 3 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // source_bag: u8
        let source_bag = crate::util::read_u8_le(&mut r)?;

        // source_slot: u8
        let source_slot = crate::util::read_u8_le(&mut r)?;

        // destination_bag: u8
        let destination_bag = crate::util::read_u8_le(&mut r)?;

        Ok(Self {
            source_bag,
            source_slot,
            destination_bag,
        })
    }

}

impl crate::Message for CMSG_AUTOSTORE_BAG_ITEM {
    const OPCODE: u32 = 0x010b;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_AUTOSTORE_BAG_ITEM"
    }

    fn size_without_header(&self) -> u32 {
        3
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // source_bag: u8
        w.write_all(&self.source_bag.to_le_bytes())?;

        // source_slot: u8
        w.write_all(&self.source_slot.to_le_bytes())?;

        // destination_bag: u8
        w.write_all(&self.destination_bag.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(267, "CMSG_AUTOSTORE_BAG_ITEM", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_AUTOSTORE_BAG_ITEM {}

#[cfg(feature = "tbc")]
impl crate::tbc::ClientMessage for CMSG_AUTOSTORE_BAG_ITEM {}

#[cfg(feature = "wrath")]
impl crate::wrath::ClientMessage for CMSG_AUTOSTORE_BAG_ITEM {}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ClientOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 9] = [ 0x00, 0x07, 0x0B, 0x01, 0x00, 0x00, 0xFF, 0x17, 0x13, ];

    pub(crate) fn expected0() -> CMSG_AUTOSTORE_BAG_ITEM {
        CMSG_AUTOSTORE_BAG_ITEM {
            source_bag: 0xFF,
            source_slot: 0x17,
            destination_bag: 0x13,
        }

    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_autostore_bag_item.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_autostore_bag_item0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUTOSTORE_BAG_ITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUTOSTORE_BAG_ITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(3 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_autostore_bag_item.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_autostore_bag_item0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUTOSTORE_BAG_ITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUTOSTORE_BAG_ITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(3 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_autostore_bag_item.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_autostore_bag_item0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUTOSTORE_BAG_ITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUTOSTORE_BAG_ITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(3 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "tbc", test))]
mod test_tbc {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::tbc::opcodes::ClientOpcodeMessage;
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 9] = [ 0x00, 0x07, 0x0B, 0x01, 0x00, 0x00, 0xFF, 0x17, 0x13, ];

    pub(crate) fn expected0() -> CMSG_AUTOSTORE_BAG_ITEM {
        CMSG_AUTOSTORE_BAG_ITEM {
            source_bag: 0xFF,
            source_slot: 0x17,
            destination_bag: 0x13,
        }

    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_autostore_bag_item.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_autostore_bag_item0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUTOSTORE_BAG_ITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUTOSTORE_BAG_ITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(3 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_autostore_bag_item.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_autostore_bag_item0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUTOSTORE_BAG_ITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUTOSTORE_BAG_ITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(3 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_autostore_bag_item.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_autostore_bag_item0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUTOSTORE_BAG_ITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUTOSTORE_BAG_ITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(3 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "wrath", test))]
mod test_wrath {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::wrath::opcodes::ClientOpcodeMessage;
    use crate::wrath::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 9] = [ 0x00, 0x07, 0x0B, 0x01, 0x00, 0x00, 0xFF, 0x17, 0x13, ];

    pub(crate) fn expected0() -> CMSG_AUTOSTORE_BAG_ITEM {
        CMSG_AUTOSTORE_BAG_ITEM {
            source_bag: 0xFF,
            source_slot: 0x17,
            destination_bag: 0x13,
        }

    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_autostore_bag_item.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_autostore_bag_item0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUTOSTORE_BAG_ITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUTOSTORE_BAG_ITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(3 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_autostore_bag_item.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_autostore_bag_item0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUTOSTORE_BAG_ITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUTOSTORE_BAG_ITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(3 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_autostore_bag_item.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_autostore_bag_item0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUTOSTORE_BAG_ITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUTOSTORE_BAG_ITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(3 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

