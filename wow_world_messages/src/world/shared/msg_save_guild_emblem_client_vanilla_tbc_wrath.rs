use std::io::{Read, Write};

use crate::Guid;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/guild/msg_save_guild_emblem_client.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/guild/msg_save_guild_emblem_client.wowm#L1):
/// ```text
/// cmsg MSG_SAVE_GUILD_EMBLEM_Client = 0x01F1 {
///     Guid vendor;
///     u32 emblem_style;
///     u32 emblem_color;
///     u32 border_style;
///     u32 border_color;
///     u32 background_color;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct MSG_SAVE_GUILD_EMBLEM_Client {
    pub vendor: Guid,
    pub emblem_style: u32,
    pub emblem_color: u32,
    pub border_style: u32,
    pub border_color: u32,
    pub background_color: u32,
}

impl crate::private::Sealed for MSG_SAVE_GUILD_EMBLEM_Client {}
impl MSG_SAVE_GUILD_EMBLEM_Client {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 28 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // vendor: Guid
        let vendor = crate::util::read_guid(&mut r)?;

        // emblem_style: u32
        let emblem_style = crate::util::read_u32_le(&mut r)?;

        // emblem_color: u32
        let emblem_color = crate::util::read_u32_le(&mut r)?;

        // border_style: u32
        let border_style = crate::util::read_u32_le(&mut r)?;

        // border_color: u32
        let border_color = crate::util::read_u32_le(&mut r)?;

        // background_color: u32
        let background_color = crate::util::read_u32_le(&mut r)?;

        Ok(Self {
            vendor,
            emblem_style,
            emblem_color,
            border_style,
            border_color,
            background_color,
        })
    }

}

impl crate::Message for MSG_SAVE_GUILD_EMBLEM_Client {
    const OPCODE: u32 = 0x01f1;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "MSG_SAVE_GUILD_EMBLEM_Client"
    }

    fn size_without_header(&self) -> u32 {
        28
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // vendor: Guid
        w.write_all(&self.vendor.guid().to_le_bytes())?;

        // emblem_style: u32
        w.write_all(&self.emblem_style.to_le_bytes())?;

        // emblem_color: u32
        w.write_all(&self.emblem_color.to_le_bytes())?;

        // border_style: u32
        w.write_all(&self.border_style.to_le_bytes())?;

        // border_color: u32
        w.write_all(&self.border_color.to_le_bytes())?;

        // background_color: u32
        w.write_all(&self.background_color.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(497, "MSG_SAVE_GUILD_EMBLEM_Client", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for MSG_SAVE_GUILD_EMBLEM_Client {}

#[cfg(feature = "tbc")]
impl crate::tbc::ClientMessage for MSG_SAVE_GUILD_EMBLEM_Client {}

#[cfg(feature = "wrath")]
impl crate::wrath::ClientMessage for MSG_SAVE_GUILD_EMBLEM_Client {}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 34] = [ 0x00, 0x20, 0xF1, 0x01, 0x00, 0x00, 0x41, 0x37, 0x01,
         0x6E, 0x13, 0x00, 0x30, 0xF1, 0x9C, 0x00, 0x00, 0x00, 0x0F, 0x00, 0x00,
         0x00, 0x03, 0x00, 0x00, 0x00, 0x0A, 0x00, 0x00, 0x00, 0x27, 0x00, 0x00,
         0x00, ];

    pub(crate) fn expected0() -> MSG_SAVE_GUILD_EMBLEM_Client {
        MSG_SAVE_GUILD_EMBLEM_Client {
            vendor: Guid::new(0xF13000136E013741),
            emblem_style: 0x9C,
            emblem_color: 0xF,
            border_style: 0x3,
            border_color: 0xA,
            background_color: 0x27,
        }

    }

    // Generated from `wow_message_parser/wowm/world/guild/msg_save_guild_emblem_client.wowm` line 12.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_save_guild_emblem_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_SAVE_GUILD_EMBLEM(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_SAVE_GUILD_EMBLEM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(28 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/msg_save_guild_emblem_client.wowm` line 12.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_save_guild_emblem_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_SAVE_GUILD_EMBLEM(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_SAVE_GUILD_EMBLEM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(28 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/msg_save_guild_emblem_client.wowm` line 12.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_save_guild_emblem_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_SAVE_GUILD_EMBLEM(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_SAVE_GUILD_EMBLEM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(28 + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 34] = [ 0x00, 0x20, 0xF1, 0x01, 0x00, 0x00, 0x41, 0x37, 0x01,
         0x6E, 0x13, 0x00, 0x30, 0xF1, 0x9C, 0x00, 0x00, 0x00, 0x0F, 0x00, 0x00,
         0x00, 0x03, 0x00, 0x00, 0x00, 0x0A, 0x00, 0x00, 0x00, 0x27, 0x00, 0x00,
         0x00, ];

    pub(crate) fn expected0() -> MSG_SAVE_GUILD_EMBLEM_Client {
        MSG_SAVE_GUILD_EMBLEM_Client {
            vendor: Guid::new(0xF13000136E013741),
            emblem_style: 0x9C,
            emblem_color: 0xF,
            border_style: 0x3,
            border_color: 0xA,
            background_color: 0x27,
        }

    }

    // Generated from `wow_message_parser/wowm/world/guild/msg_save_guild_emblem_client.wowm` line 12.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_save_guild_emblem_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_SAVE_GUILD_EMBLEM(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_SAVE_GUILD_EMBLEM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(28 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/msg_save_guild_emblem_client.wowm` line 12.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_save_guild_emblem_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_SAVE_GUILD_EMBLEM(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_SAVE_GUILD_EMBLEM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(28 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/msg_save_guild_emblem_client.wowm` line 12.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_save_guild_emblem_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_SAVE_GUILD_EMBLEM(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_SAVE_GUILD_EMBLEM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(28 + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 34] = [ 0x00, 0x20, 0xF1, 0x01, 0x00, 0x00, 0x41, 0x37, 0x01,
         0x6E, 0x13, 0x00, 0x30, 0xF1, 0x9C, 0x00, 0x00, 0x00, 0x0F, 0x00, 0x00,
         0x00, 0x03, 0x00, 0x00, 0x00, 0x0A, 0x00, 0x00, 0x00, 0x27, 0x00, 0x00,
         0x00, ];

    pub(crate) fn expected0() -> MSG_SAVE_GUILD_EMBLEM_Client {
        MSG_SAVE_GUILD_EMBLEM_Client {
            vendor: Guid::new(0xF13000136E013741),
            emblem_style: 0x9C,
            emblem_color: 0xF,
            border_style: 0x3,
            border_color: 0xA,
            background_color: 0x27,
        }

    }

    // Generated from `wow_message_parser/wowm/world/guild/msg_save_guild_emblem_client.wowm` line 12.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_save_guild_emblem_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_SAVE_GUILD_EMBLEM(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_SAVE_GUILD_EMBLEM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(28 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/msg_save_guild_emblem_client.wowm` line 12.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_save_guild_emblem_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_SAVE_GUILD_EMBLEM(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_SAVE_GUILD_EMBLEM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(28 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/msg_save_guild_emblem_client.wowm` line 12.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_save_guild_emblem_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_SAVE_GUILD_EMBLEM(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_SAVE_GUILD_EMBLEM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(28 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

