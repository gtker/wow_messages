use std::io::{Read, Write};

use crate::Guid;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/quest/cmsg_questgiver_complete_quest.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/quest/cmsg_questgiver_complete_quest.wowm#L1):
/// ```text
/// cmsg CMSG_QUESTGIVER_COMPLETE_QUEST = 0x018A {
///     Guid guid;
///     u32 quest_id;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CMSG_QUESTGIVER_COMPLETE_QUEST {
    pub guid: Guid,
    pub quest_id: u32,
}

impl crate::private::Sealed for CMSG_QUESTGIVER_COMPLETE_QUEST {}
impl CMSG_QUESTGIVER_COMPLETE_QUEST {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 12 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // guid: Guid
        let guid = crate::util::read_guid(&mut r)?;

        // quest_id: u32
        let quest_id = crate::util::read_u32_le(&mut r)?;

        Ok(Self {
            guid,
            quest_id,
        })
    }

}

impl crate::Message for CMSG_QUESTGIVER_COMPLETE_QUEST {
    const OPCODE: u32 = 0x018a;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_QUESTGIVER_COMPLETE_QUEST"
    }

    fn size_without_header(&self) -> u32 {
        12
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // guid: Guid
        w.write_all(&self.guid.guid().to_le_bytes())?;

        // quest_id: u32
        w.write_all(&self.quest_id.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(394, "CMSG_QUESTGIVER_COMPLETE_QUEST", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_QUESTGIVER_COMPLETE_QUEST {}

#[cfg(feature = "tbc")]
impl crate::tbc::ClientMessage for CMSG_QUESTGIVER_COMPLETE_QUEST {}

#[cfg(feature = "wrath")]
impl crate::wrath::ClientMessage for CMSG_QUESTGIVER_COMPLETE_QUEST {}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::CMSG_QUESTGIVER_COMPLETE_QUEST;
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 18] = [ 0x00, 0x10, 0x8A, 0x01, 0x00, 0x00, 0x62, 0x38, 0x01,
         0xC5, 0x00, 0x00, 0x30, 0xF1, 0x0F, 0x03, 0x00, 0x00, ];

    pub(crate) fn expected0() -> CMSG_QUESTGIVER_COMPLETE_QUEST {
        CMSG_QUESTGIVER_COMPLETE_QUEST {
            guid: Guid::new(0xF1300000C5013862),
            quest_id: 0x30F,
        }

    }

    // Generated from `wow_message_parser/wowm/world/quest/cmsg_questgiver_complete_quest.wowm` line 8.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_questgiver_complete_quest0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_QUESTGIVER_COMPLETE_QUEST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_QUESTGIVER_COMPLETE_QUEST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/cmsg_questgiver_complete_quest.wowm` line 8.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_questgiver_complete_quest0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_QUESTGIVER_COMPLETE_QUEST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_QUESTGIVER_COMPLETE_QUEST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/cmsg_questgiver_complete_quest.wowm` line 8.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_questgiver_complete_quest0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_QUESTGIVER_COMPLETE_QUEST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_QUESTGIVER_COMPLETE_QUEST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "tbc", test))]
mod test_tbc {
    #![allow(clippy::missing_const_for_fn)]
    use super::CMSG_QUESTGIVER_COMPLETE_QUEST;
    use super::*;
    use super::super::*;
    use crate::tbc::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::tbc::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 18] = [ 0x00, 0x10, 0x8A, 0x01, 0x00, 0x00, 0x62, 0x38, 0x01,
         0xC5, 0x00, 0x00, 0x30, 0xF1, 0x0F, 0x03, 0x00, 0x00, ];

    pub(crate) fn expected0() -> CMSG_QUESTGIVER_COMPLETE_QUEST {
        CMSG_QUESTGIVER_COMPLETE_QUEST {
            guid: Guid::new(0xF1300000C5013862),
            quest_id: 0x30F,
        }

    }

    // Generated from `wow_message_parser/wowm/world/quest/cmsg_questgiver_complete_quest.wowm` line 8.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_questgiver_complete_quest0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_QUESTGIVER_COMPLETE_QUEST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_QUESTGIVER_COMPLETE_QUEST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/cmsg_questgiver_complete_quest.wowm` line 8.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_questgiver_complete_quest0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_QUESTGIVER_COMPLETE_QUEST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_QUESTGIVER_COMPLETE_QUEST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/cmsg_questgiver_complete_quest.wowm` line 8.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_questgiver_complete_quest0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_QUESTGIVER_COMPLETE_QUEST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_QUESTGIVER_COMPLETE_QUEST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "wrath", test))]
mod test_wrath {
    #![allow(clippy::missing_const_for_fn)]
    use super::CMSG_QUESTGIVER_COMPLETE_QUEST;
    use super::*;
    use super::super::*;
    use crate::wrath::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::wrath::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 18] = [ 0x00, 0x10, 0x8A, 0x01, 0x00, 0x00, 0x62, 0x38, 0x01,
         0xC5, 0x00, 0x00, 0x30, 0xF1, 0x0F, 0x03, 0x00, 0x00, ];

    pub(crate) fn expected0() -> CMSG_QUESTGIVER_COMPLETE_QUEST {
        CMSG_QUESTGIVER_COMPLETE_QUEST {
            guid: Guid::new(0xF1300000C5013862),
            quest_id: 0x30F,
        }

    }

    // Generated from `wow_message_parser/wowm/world/quest/cmsg_questgiver_complete_quest.wowm` line 8.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_questgiver_complete_quest0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_QUESTGIVER_COMPLETE_QUEST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_QUESTGIVER_COMPLETE_QUEST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/cmsg_questgiver_complete_quest.wowm` line 8.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_questgiver_complete_quest0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_QUESTGIVER_COMPLETE_QUEST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_QUESTGIVER_COMPLETE_QUEST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/cmsg_questgiver_complete_quest.wowm` line 8.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_questgiver_complete_quest0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_QUESTGIVER_COMPLETE_QUEST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_QUESTGIVER_COMPLETE_QUEST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

