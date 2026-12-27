use std::io::{Read, Write};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/guild/cmsg_guild_set_officer_note.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/guild/cmsg_guild_set_officer_note.wowm#L1):
/// ```text
/// cmsg CMSG_GUILD_SET_OFFICER_NOTE = 0x0235 {
///     CString player_name;
///     CString note;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CMSG_GUILD_SET_OFFICER_NOTE {
    pub player_name: String,
    /// vmangos: Max length 31
    pub note: String,
}

impl crate::private::Sealed for CMSG_GUILD_SET_OFFICER_NOTE {}
impl CMSG_GUILD_SET_OFFICER_NOTE {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(2..=8192).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // player_name: CString
        let player_name = {
            let player_name = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(player_name)?
        };

        // note: CString
        let note = {
            let note = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(note)?
        };

        Ok(Self {
            player_name,
            note,
        })
    }

}

impl crate::Message for CMSG_GUILD_SET_OFFICER_NOTE {
    const OPCODE: u32 = 0x0235;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_GUILD_SET_OFFICER_NOTE"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // player_name: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.player_name.as_bytes().iter().next_back(), Some(&0_u8), "String `player_name` must not be null-terminated.");
        w.write_all(self.player_name.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // note: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.note.as_bytes().iter().next_back(), Some(&0_u8), "String `note` must not be null-terminated.");
        w.write_all(self.note.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(565, "CMSG_GUILD_SET_OFFICER_NOTE", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_GUILD_SET_OFFICER_NOTE {}

#[cfg(feature = "tbc")]
impl crate::tbc::ClientMessage for CMSG_GUILD_SET_OFFICER_NOTE {}

#[cfg(feature = "wrath")]
impl crate::wrath::ClientMessage for CMSG_GUILD_SET_OFFICER_NOTE {}

impl CMSG_GUILD_SET_OFFICER_NOTE {
    pub(crate) fn size(&self) -> usize {
        self.player_name.len() + 1 // player_name: CString
        + self.note.len() + 1 // note: CString
    }
}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ClientOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 40] = [ 0x00, 0x26, 0x35, 0x02, 0x00, 0x00, 0x4E, 0x65, 0x72,
         0x6F, 0x67, 0x75, 0x65, 0x00, 0x54, 0x68, 0x69, 0x73, 0x20, 0x69, 0x73,
         0x20, 0x61, 0x6E, 0x20, 0x6F, 0x66, 0x66, 0x69, 0x63, 0x65, 0x72, 0x73,
         0x20, 0x6E, 0x6F, 0x74, 0x65, 0x2E, 0x00, ];

    pub(crate) fn expected0() -> CMSG_GUILD_SET_OFFICER_NOTE {
        CMSG_GUILD_SET_OFFICER_NOTE {
            player_name: String::from("Nerogue"),
            note: String::from("This is an officers note."),
        }

    }

    // Generated from `wow_message_parser/wowm/world/guild/cmsg_guild_set_officer_note.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_guild_set_officer_note0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_GUILD_SET_OFFICER_NOTE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_GUILD_SET_OFFICER_NOTE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/cmsg_guild_set_officer_note.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_guild_set_officer_note0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_GUILD_SET_OFFICER_NOTE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_GUILD_SET_OFFICER_NOTE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/cmsg_guild_set_officer_note.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_guild_set_officer_note0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_GUILD_SET_OFFICER_NOTE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_GUILD_SET_OFFICER_NOTE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 40] = [ 0x00, 0x26, 0x35, 0x02, 0x00, 0x00, 0x4E, 0x65, 0x72,
         0x6F, 0x67, 0x75, 0x65, 0x00, 0x54, 0x68, 0x69, 0x73, 0x20, 0x69, 0x73,
         0x20, 0x61, 0x6E, 0x20, 0x6F, 0x66, 0x66, 0x69, 0x63, 0x65, 0x72, 0x73,
         0x20, 0x6E, 0x6F, 0x74, 0x65, 0x2E, 0x00, ];

    pub(crate) fn expected0() -> CMSG_GUILD_SET_OFFICER_NOTE {
        CMSG_GUILD_SET_OFFICER_NOTE {
            player_name: String::from("Nerogue"),
            note: String::from("This is an officers note."),
        }

    }

    // Generated from `wow_message_parser/wowm/world/guild/cmsg_guild_set_officer_note.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_guild_set_officer_note0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_GUILD_SET_OFFICER_NOTE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_GUILD_SET_OFFICER_NOTE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/cmsg_guild_set_officer_note.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_guild_set_officer_note0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_GUILD_SET_OFFICER_NOTE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_GUILD_SET_OFFICER_NOTE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/cmsg_guild_set_officer_note.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_guild_set_officer_note0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_GUILD_SET_OFFICER_NOTE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_GUILD_SET_OFFICER_NOTE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 40] = [ 0x00, 0x26, 0x35, 0x02, 0x00, 0x00, 0x4E, 0x65, 0x72,
         0x6F, 0x67, 0x75, 0x65, 0x00, 0x54, 0x68, 0x69, 0x73, 0x20, 0x69, 0x73,
         0x20, 0x61, 0x6E, 0x20, 0x6F, 0x66, 0x66, 0x69, 0x63, 0x65, 0x72, 0x73,
         0x20, 0x6E, 0x6F, 0x74, 0x65, 0x2E, 0x00, ];

    pub(crate) fn expected0() -> CMSG_GUILD_SET_OFFICER_NOTE {
        CMSG_GUILD_SET_OFFICER_NOTE {
            player_name: String::from("Nerogue"),
            note: String::from("This is an officers note."),
        }

    }

    // Generated from `wow_message_parser/wowm/world/guild/cmsg_guild_set_officer_note.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_guild_set_officer_note0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_GUILD_SET_OFFICER_NOTE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_GUILD_SET_OFFICER_NOTE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/cmsg_guild_set_officer_note.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_guild_set_officer_note0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_GUILD_SET_OFFICER_NOTE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_GUILD_SET_OFFICER_NOTE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/cmsg_guild_set_officer_note.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_guild_set_officer_note0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_GUILD_SET_OFFICER_NOTE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_GUILD_SET_OFFICER_NOTE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

