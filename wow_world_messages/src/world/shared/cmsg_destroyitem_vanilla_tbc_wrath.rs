use std::io::{Read, Write};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/item/cmsg_destroyitem.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/item/cmsg_destroyitem.wowm#L1):
/// ```text
/// cmsg CMSG_DESTROYITEM = 0x0111 {
///     u8 bag;
///     u8 slot;
///     u8 amount;
///     u8 unknown1;
///     u8 unknown2;
///     u8 unknown3;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CMSG_DESTROYITEM {
    pub bag: u8,
    pub slot: u8,
    pub amount: u8,
    pub unknown1: u8,
    pub unknown2: u8,
    pub unknown3: u8,
}

impl crate::private::Sealed for CMSG_DESTROYITEM {}
impl CMSG_DESTROYITEM {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 6 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // bag: u8
        let bag = crate::util::read_u8_le(&mut r)?;

        // slot: u8
        let slot = crate::util::read_u8_le(&mut r)?;

        // amount: u8
        let amount = crate::util::read_u8_le(&mut r)?;

        // unknown1: u8
        let unknown1 = crate::util::read_u8_le(&mut r)?;

        // unknown2: u8
        let unknown2 = crate::util::read_u8_le(&mut r)?;

        // unknown3: u8
        let unknown3 = crate::util::read_u8_le(&mut r)?;

        Ok(Self {
            bag,
            slot,
            amount,
            unknown1,
            unknown2,
            unknown3,
        })
    }

}

impl crate::Message for CMSG_DESTROYITEM {
    const OPCODE: u32 = 0x0111;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_DESTROYITEM"
    }

    fn size_without_header(&self) -> u32 {
        6
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // bag: u8
        w.write_all(&self.bag.to_le_bytes())?;

        // slot: u8
        w.write_all(&self.slot.to_le_bytes())?;

        // amount: u8
        w.write_all(&self.amount.to_le_bytes())?;

        // unknown1: u8
        w.write_all(&self.unknown1.to_le_bytes())?;

        // unknown2: u8
        w.write_all(&self.unknown2.to_le_bytes())?;

        // unknown3: u8
        w.write_all(&self.unknown3.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(273, "CMSG_DESTROYITEM", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_DESTROYITEM {}

#[cfg(feature = "tbc")]
impl crate::tbc::ClientMessage for CMSG_DESTROYITEM {}

#[cfg(feature = "wrath")]
impl crate::wrath::ClientMessage for CMSG_DESTROYITEM {}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::CMSG_DESTROYITEM;
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ClientOpcodeMessage;
    use crate::vanilla::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 12] = [ 0x00, 0x0A, 0x11, 0x01, 0x00, 0x00, 0xFF, 0x17, 0x00,
         0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> CMSG_DESTROYITEM {
        CMSG_DESTROYITEM {
            bag: 0xFF,
            slot: 0x17,
            amount: 0x0,
            unknown1: 0x0,
            unknown2: 0x0,
            unknown3: 0x0,
        }

    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_destroyitem.wowm` line 12.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_destroyitem0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_DESTROYITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_DESTROYITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_destroyitem.wowm` line 12.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_destroyitem0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_DESTROYITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_DESTROYITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_destroyitem.wowm` line 12.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_destroyitem0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_DESTROYITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_DESTROYITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "tbc", test))]
mod test_tbc {
    #![allow(clippy::missing_const_for_fn)]
    use super::CMSG_DESTROYITEM;
    use super::*;
    use super::super::*;
    use crate::tbc::opcodes::ClientOpcodeMessage;
    use crate::tbc::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 12] = [ 0x00, 0x0A, 0x11, 0x01, 0x00, 0x00, 0xFF, 0x17, 0x00,
         0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> CMSG_DESTROYITEM {
        CMSG_DESTROYITEM {
            bag: 0xFF,
            slot: 0x17,
            amount: 0x0,
            unknown1: 0x0,
            unknown2: 0x0,
            unknown3: 0x0,
        }

    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_destroyitem.wowm` line 12.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_destroyitem0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_DESTROYITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_DESTROYITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_destroyitem.wowm` line 12.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_destroyitem0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_DESTROYITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_DESTROYITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_destroyitem.wowm` line 12.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_destroyitem0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_DESTROYITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_DESTROYITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "wrath", test))]
mod test_wrath {
    #![allow(clippy::missing_const_for_fn)]
    use super::CMSG_DESTROYITEM;
    use super::*;
    use super::super::*;
    use crate::wrath::opcodes::ClientOpcodeMessage;
    use crate::wrath::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 12] = [ 0x00, 0x0A, 0x11, 0x01, 0x00, 0x00, 0xFF, 0x17, 0x00,
         0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> CMSG_DESTROYITEM {
        CMSG_DESTROYITEM {
            bag: 0xFF,
            slot: 0x17,
            amount: 0x0,
            unknown1: 0x0,
            unknown2: 0x0,
            unknown3: 0x0,
        }

    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_destroyitem.wowm` line 12.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_destroyitem0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_DESTROYITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_DESTROYITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_destroyitem.wowm` line 12.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_destroyitem0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_DESTROYITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_DESTROYITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/item/cmsg_destroyitem.wowm` line 12.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_destroyitem0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_DESTROYITEM(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_DESTROYITEM, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

