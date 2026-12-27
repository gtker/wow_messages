use std::io::{Read, Write};

use crate::Guid;
use crate::shared::level_vanilla_tbc_wrath::Level;
use crate::vanilla::{
    AllowedClass, AllowedRace,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/queries/smsg_petition_query_response.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/queries/smsg_petition_query_response.wowm#L1):
/// ```text
/// smsg SMSG_PETITION_QUERY_RESPONSE = 0x01C7 {
///     u32 petition_id;
///     Guid charter_owner;
///     CString guild_name;
///     CString body_text;
///     u32 unknown_flags;
///     u32 minimum_signatures;
///     u32 maximum_signatures;
///     u32 deadline;
///     u32 issue_date;
///     u32 allowed_guild_id;
///     AllowedClass allowed_class;
///     AllowedRace allowed_race;
///     u16 allowed_genders;
///     Level32 allowed_minimum_level;
///     Level32 allowed_maximum_level;
///     u32 todo_amount_of_signers;
///     u32 number_of_choices;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_PETITION_QUERY_RESPONSE {
    pub petition_id: u32,
    pub charter_owner: Guid,
    pub guild_name: String,
    /// cmangos/vmangos/mangoszero: Set to 0, only info is comment from vmangos
    pub body_text: String,
    /// cmangos/vmangos/mangoszero: Set to 1, only info is comment from vmangos
    pub unknown_flags: u32,
    /// cmangos/vmangos/mangoszero: Set to 9, only info is comment from vmangos
    pub minimum_signatures: u32,
    /// cmangos/vmangos/mangoszero: Set to 9, only info is comment from vmangos
    pub maximum_signatures: u32,
    /// cmangos/vmangos/mangoszero: Set to 0, only info is comment from vmangos
    pub deadline: u32,
    /// cmangos/vmangos/mangoszero: Set to 0, only info is comment from vmangos
    pub issue_date: u32,
    /// cmangos/vmangos/mangoszero: Set to 0, only info is comment from vmangos
    pub allowed_guild_id: u32,
    /// cmangos/vmangos/mangoszero: Set to 0, only info is comment from vmangos
    pub allowed_class: AllowedClass,
    /// cmangos/vmangos/mangoszero: Set to 0, only info is comment from vmangos
    pub allowed_race: AllowedRace,
    /// cmangos/vmangos/mangoszero: Set to 0, only info is comment from vmangos
    pub allowed_genders: u16,
    /// cmangos/vmangos/mangoszero: Set to 0, only info is comment from vmangos
    pub allowed_minimum_level: Level,
    /// cmangos/vmangos/mangoszero: Set to 0, only info is comment from vmangos
    pub allowed_maximum_level: Level,
    /// cmangos/vmangos/mangoszero: Set to 0, only info is comment from vmangos
    /// vmangos: char m_choicetext`10``64`
    pub todo_amount_of_signers: u32,
    /// cmangos/vmangos/mangoszero: Set to 0, only info is comment from vmangos
    pub number_of_choices: u32,
}

impl crate::private::Sealed for SMSG_PETITION_QUERY_RESPONSE {}
impl SMSG_PETITION_QUERY_RESPONSE {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(64..=8254).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // petition_id: u32
        let petition_id = crate::util::read_u32_le(&mut r)?;

        // charter_owner: Guid
        let charter_owner = crate::util::read_guid(&mut r)?;

        // guild_name: CString
        let guild_name = {
            let guild_name = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(guild_name)?
        };

        // body_text: CString
        let body_text = {
            let body_text = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(body_text)?
        };

        // unknown_flags: u32
        let unknown_flags = crate::util::read_u32_le(&mut r)?;

        // minimum_signatures: u32
        let minimum_signatures = crate::util::read_u32_le(&mut r)?;

        // maximum_signatures: u32
        let maximum_signatures = crate::util::read_u32_le(&mut r)?;

        // deadline: u32
        let deadline = crate::util::read_u32_le(&mut r)?;

        // issue_date: u32
        let issue_date = crate::util::read_u32_le(&mut r)?;

        // allowed_guild_id: u32
        let allowed_guild_id = crate::util::read_u32_le(&mut r)?;

        // allowed_class: AllowedClass
        let allowed_class = AllowedClass::new(crate::util::read_u32_le(&mut r)?);

        // allowed_race: AllowedRace
        let allowed_race = AllowedRace::new(crate::util::read_u32_le(&mut r)?);

        // allowed_genders: u16
        let allowed_genders = crate::util::read_u16_le(&mut r)?;

        // allowed_minimum_level: Level32
        let allowed_minimum_level = Level::new(crate::util::read_u32_le(&mut r)? as u8);

        // allowed_maximum_level: Level32
        let allowed_maximum_level = Level::new(crate::util::read_u32_le(&mut r)? as u8);

        // todo_amount_of_signers: u32
        let todo_amount_of_signers = crate::util::read_u32_le(&mut r)?;

        // number_of_choices: u32
        let number_of_choices = crate::util::read_u32_le(&mut r)?;

        Ok(Self {
            petition_id,
            charter_owner,
            guild_name,
            body_text,
            unknown_flags,
            minimum_signatures,
            maximum_signatures,
            deadline,
            issue_date,
            allowed_guild_id,
            allowed_class,
            allowed_race,
            allowed_genders,
            allowed_minimum_level,
            allowed_maximum_level,
            todo_amount_of_signers,
            number_of_choices,
        })
    }

}

impl crate::Message for SMSG_PETITION_QUERY_RESPONSE {
    const OPCODE: u32 = 0x01c7;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_PETITION_QUERY_RESPONSE"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // petition_id: u32
        w.write_all(&self.petition_id.to_le_bytes())?;

        // charter_owner: Guid
        w.write_all(&self.charter_owner.guid().to_le_bytes())?;

        // guild_name: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.guild_name.as_bytes().iter().next_back(), Some(&0_u8), "String `guild_name` must not be null-terminated.");
        w.write_all(self.guild_name.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // body_text: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.body_text.as_bytes().iter().next_back(), Some(&0_u8), "String `body_text` must not be null-terminated.");
        w.write_all(self.body_text.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // unknown_flags: u32
        w.write_all(&self.unknown_flags.to_le_bytes())?;

        // minimum_signatures: u32
        w.write_all(&self.minimum_signatures.to_le_bytes())?;

        // maximum_signatures: u32
        w.write_all(&self.maximum_signatures.to_le_bytes())?;

        // deadline: u32
        w.write_all(&self.deadline.to_le_bytes())?;

        // issue_date: u32
        w.write_all(&self.issue_date.to_le_bytes())?;

        // allowed_guild_id: u32
        w.write_all(&self.allowed_guild_id.to_le_bytes())?;

        // allowed_class: AllowedClass
        w.write_all(&(self.allowed_class.as_int().to_le_bytes()))?;

        // allowed_race: AllowedRace
        w.write_all(&(self.allowed_race.as_int().to_le_bytes()))?;

        // allowed_genders: u16
        w.write_all(&self.allowed_genders.to_le_bytes())?;

        // allowed_minimum_level: Level32
        w.write_all(&u32::from(self.allowed_minimum_level.as_int()).to_le_bytes())?;

        // allowed_maximum_level: Level32
        w.write_all(&u32::from(self.allowed_maximum_level.as_int()).to_le_bytes())?;

        // todo_amount_of_signers: u32
        w.write_all(&self.todo_amount_of_signers.to_le_bytes())?;

        // number_of_choices: u32
        w.write_all(&self.number_of_choices.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(455, "SMSG_PETITION_QUERY_RESPONSE", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_PETITION_QUERY_RESPONSE {}

impl SMSG_PETITION_QUERY_RESPONSE {
    pub(crate) fn size(&self) -> usize {
        4 // petition_id: u32
        + 8 // charter_owner: Guid
        + self.guild_name.len() + 1 // guild_name: CString
        + self.body_text.len() + 1 // body_text: CString
        + 4 // unknown_flags: u32
        + 4 // minimum_signatures: u32
        + 4 // maximum_signatures: u32
        + 4 // deadline: u32
        + 4 // issue_date: u32
        + 4 // allowed_guild_id: u32
        + 4 // allowed_class: AllowedClass
        + 4 // allowed_race: AllowedRace
        + 2 // allowed_genders: u16
        + 4 // allowed_minimum_level: Level32
        + 4 // allowed_maximum_level: Level32
        + 4 // todo_amount_of_signers: u32
        + 4 // number_of_choices: u32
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
    const RAW0: [u8; 81] = [ 0x00, 0x4F, 0xC7, 0x01, 0x01, 0x00, 0x00, 0x00, 0x03,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x4D, 0x79, 0x20, 0x47, 0x75,
         0x69, 0x6C, 0x64, 0x20, 0x4E, 0x61, 0x6D, 0x65, 0x00, 0x00, 0x01, 0x00,
         0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_PETITION_QUERY_RESPONSE {
        SMSG_PETITION_QUERY_RESPONSE {
            petition_id: 0x1,
            charter_owner: Guid::new(0x3),
            guild_name: String::from("My Guild Name"),
            body_text: String::from(""),
            unknown_flags: 0x1,
            minimum_signatures: 0x9,
            maximum_signatures: 0x9,
            deadline: 0x0,
            issue_date: 0x0,
            allowed_guild_id: 0x0,
            allowed_class: AllowedClass::empty()
                ,
            allowed_race: AllowedRace::empty()
                ,
            allowed_genders: 0x0,
            allowed_minimum_level: Level::try_from(0x0).unwrap(),
            allowed_maximum_level: Level::try_from(0x0).unwrap(),
            todo_amount_of_signers: 0x0,
            number_of_choices: 0x0,
        }

    }

    // Generated from `wow_message_parser/wowm/world/queries/smsg_petition_query_response.wowm` line 99.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_petition_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PETITION_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PETITION_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/queries/smsg_petition_query_response.wowm` line 99.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_petition_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PETITION_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PETITION_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/queries/smsg_petition_query_response.wowm` line 99.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_petition_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PETITION_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PETITION_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

