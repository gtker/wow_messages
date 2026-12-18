use std::io::{Read, Write};

use crate::Guid;
use crate::vanilla::TrainerSpell;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/spell/smsg_trainer_list.wowm:28`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/spell/smsg_trainer_list.wowm#L28):
/// ```text
/// smsg SMSG_TRAINER_LIST = 0x01B1 {
///     Guid guid;
///     u32 trainer_type;
///     u32 amount_of_spells;
///     TrainerSpell[amount_of_spells] spells;
///     CString greeting;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_TRAINER_LIST {
    pub guid: Guid,
    pub trainer_type: u32,
    pub spells: Vec<TrainerSpell>,
    pub greeting: String,
}

impl crate::private::Sealed for SMSG_TRAINER_LIST {}
impl SMSG_TRAINER_LIST {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(17..=65535).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // guid: Guid
        let guid = crate::util::read_guid(&mut r)?;

        // trainer_type: u32
        let trainer_type = crate::util::read_u32_le(&mut r)?;

        // amount_of_spells: u32
        let amount_of_spells = crate::util::read_u32_le(&mut r)?;

        // spells: TrainerSpell[amount_of_spells]
        let spells = {
            let mut spells = Vec::with_capacity(amount_of_spells as usize);

            let allocation_size = u64::from(amount_of_spells) * 38;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_spells {
                spells.push(TrainerSpell::read(&mut r)?);
            }
            spells
        };

        // greeting: CString
        let greeting = {
            let greeting = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(greeting)?
        };

        Ok(Self {
            guid,
            trainer_type,
            spells,
            greeting,
        })
    }

}

impl crate::Message for SMSG_TRAINER_LIST {
    const OPCODE: u32 = 0x01b1;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_TRAINER_LIST"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // guid: Guid
        w.write_all(&self.guid.guid().to_le_bytes())?;

        // trainer_type: u32
        w.write_all(&self.trainer_type.to_le_bytes())?;

        // amount_of_spells: u32
        w.write_all(&(self.spells.len() as u32).to_le_bytes())?;

        // spells: TrainerSpell[amount_of_spells]
        for i in self.spells.iter() {
            i.write_into_vec(&mut w)?;
        }

        // greeting: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.greeting.as_bytes().iter().next_back(), Some(&0_u8), "String `greeting` must not be null-terminated.");
        w.write_all(self.greeting.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(433, "SMSG_TRAINER_LIST", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_TRAINER_LIST {}

impl SMSG_TRAINER_LIST {
    pub(crate) fn size(&self) -> usize {
        8 // guid: Guid
        + 4 // trainer_type: u32
        + 4 // amount_of_spells: u32
        + self.spells.len() * 38 // spells: TrainerSpell[amount_of_spells]
        + self.greeting.len() + 1 // greeting: CString
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::SMSG_TRAINER_LIST;
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 252] = [ 0x00, 0xFA, 0xB1, 0x01, 0x5C, 0x38, 0x01, 0x8F, 0x03,
         0x00, 0x30, 0xF1, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x38,
         0x0C, 0x00, 0x00, 0x01, 0x64, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x3F, 0x05, 0x00, 0x00, 0x01, 0x64, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0xCA, 0x06, 0x00, 0x00, 0x01, 0x64, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x8F, 0x05, 0x00, 0x00, 0x01, 0x64, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x12, 0x1A, 0x00, 0x00, 0x00,
         0x0A, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x65, 0x6C,
         0x6C, 0x6F, 0x2C, 0x20, 0x77, 0x61, 0x72, 0x72, 0x69, 0x6F, 0x72, 0x21,
         0x20, 0x20, 0x52, 0x65, 0x61, 0x64, 0x79, 0x20, 0x66, 0x6F, 0x72, 0x20,
         0x73, 0x6F, 0x6D, 0x65, 0x20, 0x74, 0x72, 0x61, 0x69, 0x6E, 0x69, 0x6E,
         0x67, 0x3F, 0x00, ];

    pub(crate) fn expected0() -> SMSG_TRAINER_LIST {
        SMSG_TRAINER_LIST {
            guid: Guid::new(0xF13000038F01385C),
            trainer_type: 0x0,
            spells: vec![
                TrainerSpell {
                    spell: 0xC38,
                    state: TrainerSpellState::Red,
                    spell_cost: 0x64,
                    talent_point_cost: 0x0,
                    first_rank: 0x0,
                    required_level: 0x6,
                    required_skill: Skill::None,
                    required_skill_value: 0x0,
                    required_spells: [ 0x00, 0x00, 0x00, ],
                },
                TrainerSpell {
                    spell: 0x53F,
                    state: TrainerSpellState::Red,
                    spell_cost: 0x64,
                    talent_point_cost: 0x0,
                    first_rank: 0x0,
                    required_level: 0x6,
                    required_skill: Skill::None,
                    required_skill_value: 0x0,
                    required_spells: [ 0x00, 0x00, 0x00, ],
                },
                TrainerSpell {
                    spell: 0x6CA,
                    state: TrainerSpellState::Red,
                    spell_cost: 0x64,
                    talent_point_cost: 0x0,
                    first_rank: 0x0,
                    required_level: 0x4,
                    required_skill: Skill::None,
                    required_skill_value: 0x0,
                    required_spells: [ 0x00, 0x00, 0x00, ],
                },
                TrainerSpell {
                    spell: 0x58F,
                    state: TrainerSpellState::Red,
                    spell_cost: 0x64,
                    talent_point_cost: 0x0,
                    first_rank: 0x0,
                    required_level: 0x4,
                    required_skill: Skill::None,
                    required_skill_value: 0x0,
                    required_spells: [ 0x00, 0x00, 0x00, ],
                },
                TrainerSpell {
                    spell: 0x1A12,
                    state: TrainerSpellState::Green,
                    spell_cost: 0xA,
                    talent_point_cost: 0x0,
                    first_rank: 0x0,
                    required_level: 0x1,
                    required_skill: Skill::None,
                    required_skill_value: 0x0,
                    required_spells: [ 0x00, 0x00, 0x00, ],
                },
            ],
            greeting: String::from("Hello, warrior!  Ready for some training?"),
        }

    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_trainer_list.wowm` line 38.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_trainer_list0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_TRAINER_LIST(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_TRAINER_LIST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_trainer_list.wowm` line 38.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_trainer_list0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_TRAINER_LIST(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_TRAINER_LIST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_trainer_list.wowm` line 38.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_trainer_list0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_TRAINER_LIST(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_TRAINER_LIST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

