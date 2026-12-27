use std::io::{Read, Write};

use crate::vanilla::{
    GuildCommand, GuildCommandResult,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/guild/smsg_guild_command_result.wowm:107`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/guild/smsg_guild_command_result.wowm#L107):
/// ```text
/// smsg SMSG_GUILD_COMMAND_RESULT = 0x0093 {
///     (u32)GuildCommand command;
///     CString string;
///     (u32)GuildCommandResult result;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_GUILD_COMMAND_RESULT {
    pub command: GuildCommand,
    pub string: String,
    pub result: GuildCommandResult,
}

impl crate::private::Sealed for SMSG_GUILD_COMMAND_RESULT {}
impl SMSG_GUILD_COMMAND_RESULT {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(9..=4104).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // command: GuildCommand
        let command = (crate::util::read_u32_le(&mut r)? as u8).try_into()?;

        // string: CString
        let string = {
            let string = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(string)?
        };

        // result: GuildCommandResult
        let result = (crate::util::read_u32_le(&mut r)? as u8).try_into()?;

        Ok(Self {
            command,
            string,
            result,
        })
    }

}

impl crate::Message for SMSG_GUILD_COMMAND_RESULT {
    const OPCODE: u32 = 0x0093;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_GUILD_COMMAND_RESULT"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // command: GuildCommand
        w.write_all(&u32::from(self.command.as_int()).to_le_bytes())?;

        // string: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.string.as_bytes().iter().next_back(), Some(&0_u8), "String `string` must not be null-terminated.");
        w.write_all(self.string.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // result: GuildCommandResult
        w.write_all(&u32::from(self.result.as_int()).to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(147, "SMSG_GUILD_COMMAND_RESULT", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_GUILD_COMMAND_RESULT {}

impl SMSG_GUILD_COMMAND_RESULT {
    pub(crate) fn size(&self) -> usize {
        4 // command: GuildCommand
        + self.string.len() + 1 // string: CString
        + 4 // result: GuildCommandResult
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 18] = [ 0x00, 0x10, 0x93, 0x00, 0x01, 0x00, 0x00, 0x00, 0x41,
         0x73, 0x64, 0x66, 0x66, 0x00, 0x05, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_GUILD_COMMAND_RESULT {
        SMSG_GUILD_COMMAND_RESULT {
            command: GuildCommand::Invite,
            string: String::from("Asdff"),
            result: GuildCommandResult::AlreadyInvitedToGuildS,
        }

    }

    // Generated from `wow_message_parser/wowm/world/guild/smsg_guild_command_result.wowm` line 115.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_guild_command_result0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_COMMAND_RESULT(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_COMMAND_RESULT, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/smsg_guild_command_result.wowm` line 115.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_guild_command_result0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_COMMAND_RESULT(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_COMMAND_RESULT, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/smsg_guild_command_result.wowm` line 115.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_guild_command_result0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_COMMAND_RESULT(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_COMMAND_RESULT, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

