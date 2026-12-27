use std::io::{Read, Write};

use crate::vanilla::GuildMember;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/guild/smsg_guild_roster.wowm:25`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/guild/smsg_guild_roster.wowm#L25):
/// ```text
/// smsg SMSG_GUILD_ROSTER = 0x008A {
///     u32 amount_of_members;
///     CString motd;
///     CString guild_info;
///     u32 amount_of_rights;
///     u32[amount_of_rights] rights;
///     GuildMember[amount_of_members] members;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct SMSG_GUILD_ROSTER {
    pub motd: String,
    pub guild_info: String,
    pub rights: Vec<u32>,
    pub members: Vec<GuildMember>,
}

impl crate::private::Sealed for SMSG_GUILD_ROSTER {}
impl SMSG_GUILD_ROSTER {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(10..=65535).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // amount_of_members: u32
        let amount_of_members = crate::util::read_u32_le(&mut r)?;

        // motd: CString
        let motd = {
            let motd = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(motd)?
        };

        // guild_info: CString
        let guild_info = {
            let guild_info = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(guild_info)?
        };

        // amount_of_rights: u32
        let amount_of_rights = crate::util::read_u32_le(&mut r)?;

        // rights: u32[amount_of_rights]
        let rights = {
            let mut rights = Vec::with_capacity(amount_of_rights as usize);

            let allocation_size = u64::from(amount_of_rights) * 4;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_rights {
                rights.push(crate::util::read_u32_le(&mut r)?);
            }
            rights
        };

        // members: GuildMember[amount_of_members]
        let members = {
            let mut members = Vec::with_capacity(amount_of_members as usize);

            let allocation_size = u64::from(amount_of_members) * 22;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_members {
                members.push(GuildMember::read(&mut r)?);
            }
            members
        };

        Ok(Self {
            motd,
            guild_info,
            rights,
            members,
        })
    }

}

impl crate::Message for SMSG_GUILD_ROSTER {
    const OPCODE: u32 = 0x008a;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_GUILD_ROSTER"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // amount_of_members: u32
        w.write_all(&(self.members.len() as u32).to_le_bytes())?;

        // motd: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.motd.as_bytes().iter().next_back(), Some(&0_u8), "String `motd` must not be null-terminated.");
        w.write_all(self.motd.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // guild_info: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.guild_info.as_bytes().iter().next_back(), Some(&0_u8), "String `guild_info` must not be null-terminated.");
        w.write_all(self.guild_info.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // amount_of_rights: u32
        w.write_all(&(self.rights.len() as u32).to_le_bytes())?;

        // rights: u32[amount_of_rights]
        for i in self.rights.iter() {
            w.write_all(&i.to_le_bytes())?;
        }

        // members: GuildMember[amount_of_members]
        for i in self.members.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(138, "SMSG_GUILD_ROSTER", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_GUILD_ROSTER {}

impl SMSG_GUILD_ROSTER {
    pub(crate) fn size(&self) -> usize {
        4 // amount_of_members: u32
        + self.motd.len() + 1 // motd: CString
        + self.guild_info.len() + 1 // guild_info: CString
        + 4 // amount_of_rights: u32
        + self.rights.len() * core::mem::size_of::<u32>() // rights: u32[amount_of_rights]
        + self.members.iter().fold(0, |acc, x| acc + x.size()) // members: GuildMember[amount_of_members]
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 208] = [ 0x00, 0xCE, 0x8A, 0x00, 0x02, 0x00, 0x00, 0x00, 0x4E,
         0x6F, 0x20, 0x6D, 0x65, 0x73, 0x73, 0x61, 0x67, 0x65, 0x20, 0x73, 0x65,
         0x74, 0x2E, 0x00, 0x54, 0x68, 0x69, 0x73, 0x20, 0x69, 0x73, 0x20, 0x74,
         0x68, 0x65, 0x20, 0x67, 0x75, 0x69, 0x6C, 0x64, 0x20, 0x69, 0x6E, 0x66,
         0x6F, 0x72, 0x6D, 0x61, 0x74, 0x69, 0x6F, 0x6E, 0x2E, 0x0A, 0x0A, 0x54,
         0x68, 0x69, 0x73, 0x20, 0x69, 0x73, 0x20, 0x61, 0x20, 0x6E, 0x65, 0x77,
         0x20, 0x6C, 0x69, 0x6E, 0x65, 0x2E, 0x00, 0x05, 0x00, 0x00, 0x00, 0xFF,
         0xF1, 0x0F, 0x00, 0xFF, 0xF1, 0x0F, 0x00, 0x43, 0x00, 0x00, 0x00, 0x43,
         0x00, 0x00, 0x00, 0x43, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x01, 0x4E, 0x65, 0x72, 0x6F, 0x67, 0x75, 0x65, 0x00,
         0x01, 0x00, 0x00, 0x00, 0x3C, 0x04, 0xEF, 0x05, 0x00, 0x00, 0x54, 0x68,
         0x69, 0x73, 0x20, 0x69, 0x73, 0x20, 0x61, 0x20, 0x70, 0x75, 0x62, 0x6C,
         0x69, 0x63, 0x20, 0x6E, 0x6F, 0x74, 0x65, 0x2E, 0x00, 0x54, 0x68, 0x69,
         0x73, 0x20, 0x69, 0x73, 0x20, 0x61, 0x6E, 0x20, 0x6F, 0x66, 0x66, 0x69,
         0x63, 0x65, 0x72, 0x73, 0x20, 0x6E, 0x6F, 0x74, 0x65, 0x2E, 0x00, 0x03,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x48, 0x75, 0x6D, 0x77,
         0x61, 0x72, 0x6C, 0x6F, 0x63, 0x6B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3C,
         0x09, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_GUILD_ROSTER {
        SMSG_GUILD_ROSTER {
            motd: String::from("No message set."),
            guild_info: String::from("This is the guild information.

This is a new line."),
            rights: vec![ 0xFF1FF, 0xFF1FF, 0x43, 0x43, 0x43, ],
            members: vec![
                GuildMember {
                    guid: Guid::new(0x4),
                    status: GuildMember_GuildMemberStatus::Online,
                    name: String::from("Nerogue"),
                    rank: 0x1,
                    level: Level::try_from(0x3C).unwrap(),
                    class: Class::Rogue,
                    area: Area::StormwindCity,
                    public_note: String::from("This is a public note."),
                    officer_note: String::from("This is an officers note."),
                },
                GuildMember {
                    guid: Guid::new(0x3),
                    status: GuildMember_GuildMemberStatus::Online,
                    name: String::from("Humwarlock"),
                    rank: 0x0,
                    level: Level::try_from(0x3C).unwrap(),
                    class: Class::Warlock,
                    area: Area::ElwynnForest,
                    public_note: String::from(""),
                    officer_note: String::from(""),
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/guild/smsg_guild_roster.wowm` line 95.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_guild_roster0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_ROSTER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_ROSTER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/smsg_guild_roster.wowm` line 95.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_guild_roster0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_ROSTER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_ROSTER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/smsg_guild_roster.wowm` line 95.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_guild_roster0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_ROSTER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_ROSTER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

