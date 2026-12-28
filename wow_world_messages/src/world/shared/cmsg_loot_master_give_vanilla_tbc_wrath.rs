use std::io::{Read, Write};

use crate::Guid;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/loot/cmsg_loot_master_give.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/loot/cmsg_loot_master_give.wowm#L1):
/// ```text
/// cmsg CMSG_LOOT_MASTER_GIVE = 0x02A3 {
///     Guid loot;
///     u8 slot_id;
///     Guid player;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CMSG_LOOT_MASTER_GIVE {
    pub loot: Guid,
    pub slot_id: u8,
    pub player: Guid,
}

impl crate::private::Sealed for CMSG_LOOT_MASTER_GIVE {}
impl CMSG_LOOT_MASTER_GIVE {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 17 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // loot: Guid
        let loot = crate::util::read_guid(&mut r)?;

        // slot_id: u8
        let slot_id = crate::util::read_u8_le(&mut r)?;

        // player: Guid
        let player = crate::util::read_guid(&mut r)?;

        Ok(Self {
            loot,
            slot_id,
            player,
        })
    }

}

impl crate::Message for CMSG_LOOT_MASTER_GIVE {
    const OPCODE: u32 = 0x02a3;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_LOOT_MASTER_GIVE"
    }

    fn size_without_header(&self) -> u32 {
        17
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // loot: Guid
        w.write_all(&self.loot.guid().to_le_bytes())?;

        // slot_id: u8
        w.write_all(&self.slot_id.to_le_bytes())?;

        // player: Guid
        w.write_all(&self.player.guid().to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(675, "CMSG_LOOT_MASTER_GIVE", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_LOOT_MASTER_GIVE {}

#[cfg(feature = "tbc")]
impl crate::tbc::ClientMessage for CMSG_LOOT_MASTER_GIVE {}

#[cfg(feature = "wrath")]
impl crate::wrath::ClientMessage for CMSG_LOOT_MASTER_GIVE {}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 23] = [ 0x00, 0x15, 0xA3, 0x02, 0x00, 0x00, 0x6C, 0xDD, 0x00,
         0xD4, 0x2E, 0x00, 0x30, 0xF1, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, ];

    pub(crate) fn expected0() -> CMSG_LOOT_MASTER_GIVE {
        CMSG_LOOT_MASTER_GIVE {
            loot: Guid::new(0xF130002ED400DD6C),
            slot_id: 0x0,
            player: Guid::new(0x3),
        }

    }

    // Generated from `wow_message_parser/wowm/world/loot/cmsg_loot_master_give.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_loot_master_give0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_LOOT_MASTER_GIVE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_LOOT_MASTER_GIVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(17 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/loot/cmsg_loot_master_give.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_loot_master_give0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_LOOT_MASTER_GIVE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_LOOT_MASTER_GIVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(17 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/loot/cmsg_loot_master_give.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_loot_master_give0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_LOOT_MASTER_GIVE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_LOOT_MASTER_GIVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(17 + HEADER_SIZE, RAW0.len());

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
    use crate::Guid;
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 23] = [ 0x00, 0x15, 0xA3, 0x02, 0x00, 0x00, 0x6C, 0xDD, 0x00,
         0xD4, 0x2E, 0x00, 0x30, 0xF1, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, ];

    pub(crate) fn expected0() -> CMSG_LOOT_MASTER_GIVE {
        CMSG_LOOT_MASTER_GIVE {
            loot: Guid::new(0xF130002ED400DD6C),
            slot_id: 0x0,
            player: Guid::new(0x3),
        }

    }

    // Generated from `wow_message_parser/wowm/world/loot/cmsg_loot_master_give.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_loot_master_give0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_LOOT_MASTER_GIVE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_LOOT_MASTER_GIVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(17 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/loot/cmsg_loot_master_give.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_loot_master_give0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_LOOT_MASTER_GIVE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_LOOT_MASTER_GIVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(17 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/loot/cmsg_loot_master_give.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_loot_master_give0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_LOOT_MASTER_GIVE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_LOOT_MASTER_GIVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(17 + HEADER_SIZE, RAW0.len());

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
    use crate::Guid;
    use crate::wrath::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 23] = [ 0x00, 0x15, 0xA3, 0x02, 0x00, 0x00, 0x6C, 0xDD, 0x00,
         0xD4, 0x2E, 0x00, 0x30, 0xF1, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, ];

    pub(crate) fn expected0() -> CMSG_LOOT_MASTER_GIVE {
        CMSG_LOOT_MASTER_GIVE {
            loot: Guid::new(0xF130002ED400DD6C),
            slot_id: 0x0,
            player: Guid::new(0x3),
        }

    }

    // Generated from `wow_message_parser/wowm/world/loot/cmsg_loot_master_give.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_loot_master_give0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_LOOT_MASTER_GIVE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_LOOT_MASTER_GIVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(17 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/loot/cmsg_loot_master_give.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_loot_master_give0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_LOOT_MASTER_GIVE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_LOOT_MASTER_GIVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(17 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/loot/cmsg_loot_master_give.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_loot_master_give0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_LOOT_MASTER_GIVE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_LOOT_MASTER_GIVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(17 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

