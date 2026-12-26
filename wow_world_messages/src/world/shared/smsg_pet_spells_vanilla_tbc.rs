use std::io::{Read, Write};

use crate::Guid;
use crate::shared::pet_spell_cooldown_vanilla_tbc::PetSpellCooldown;
use wow_world_base::shared::pet_command_state_vanilla_tbc_wrath::PetCommandState;
use wow_world_base::shared::pet_enabled_vanilla_tbc_wrath::PetEnabled;
use wow_world_base::shared::pet_react_state_vanilla_tbc_wrath::PetReactState;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/pet/smsg_pet_spells.wowm:11`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/pet/smsg_pet_spells.wowm#L11):
/// ```text
/// smsg SMSG_PET_SPELLS = 0x0179 {
///     Guid pet;
///     optional action_bars {
///         u32 duration;
///         PetReactState react;
///         PetCommandState command;
///         u8 unknown;
///         PetEnabled pet_enabled;
///         u32[10] action_bars;
///         u8 amount_of_spells;
///         u32[amount_of_spells] spells;
///         u8 amount_of_cooldowns;
///         PetSpellCooldown[amount_of_cooldowns] cooldowns;
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_PET_SPELLS {
    pub pet: Guid,
    pub action_bars: Option<SMSG_PET_SPELLS_action_bars>,
}

impl crate::private::Sealed for SMSG_PET_SPELLS {}
impl SMSG_PET_SPELLS {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(8..=4154).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // pet: Guid
        let pet = crate::util::read_guid(&mut r)?;

        // optional action_bars
        let current_size = {
            8 // pet: Guid
        };
        let action_bars = if current_size < body_size as usize {
            // duration: u32
            let duration = crate::util::read_u32_le(&mut r)?;

            // react: PetReactState
            let react = crate::util::read_u8_le(&mut r)?.try_into()?;

            // command: PetCommandState
            let command = crate::util::read_u8_le(&mut r)?.try_into()?;

            // unknown: u8
            let unknown = crate::util::read_u8_le(&mut r)?;

            // pet_enabled: PetEnabled
            let pet_enabled = crate::util::read_u8_le(&mut r)?.try_into()?;

            // action_bars: u32[10]
            let action_bars = {
                let mut action_bars = [u32::default(); 10];
                for i in action_bars.iter_mut() {
                    *i = crate::util::read_u32_le(&mut r)?;
                }
                action_bars
            };

            // amount_of_spells: u8
            let amount_of_spells = crate::util::read_u8_le(&mut r)?;

            // spells: u32[amount_of_spells]
            let spells = {
                let mut spells = Vec::with_capacity(amount_of_spells as usize);
                for _ in 0..amount_of_spells {
                    spells.push(crate::util::read_u32_le(&mut r)?);
                }
                spells
            };

            // amount_of_cooldowns: u8
            let amount_of_cooldowns = crate::util::read_u8_le(&mut r)?;

            // cooldowns: PetSpellCooldown[amount_of_cooldowns]
            let cooldowns = {
                let mut cooldowns = Vec::with_capacity(amount_of_cooldowns as usize);
                for _ in 0..amount_of_cooldowns {
                    cooldowns.push(PetSpellCooldown::read(&mut r)?);
                }
                cooldowns
            };

            Some(SMSG_PET_SPELLS_action_bars {
                duration,
                react,
                command,
                unknown,
                pet_enabled,
                action_bars,
                spells,
                cooldowns,
            })
        } else {
            None
        };

        Ok(Self {
            pet,
            action_bars,
        })
    }

}

impl crate::Message for SMSG_PET_SPELLS {
    const OPCODE: u32 = 0x0179;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_PET_SPELLS"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // pet: Guid
        w.write_all(&self.pet.guid().to_le_bytes())?;

        // optional action_bars
        if let Some(v) = &self.action_bars {
            // duration: u32
            w.write_all(&v.duration.to_le_bytes())?;

            // react: PetReactState
            w.write_all(&(v.react.as_int().to_le_bytes()))?;

            // command: PetCommandState
            w.write_all(&(v.command.as_int().to_le_bytes()))?;

            // unknown: u8
            w.write_all(&v.unknown.to_le_bytes())?;

            // pet_enabled: PetEnabled
            w.write_all(&(v.pet_enabled.as_int().to_le_bytes()))?;

            // action_bars: u32[10]
            for i in v.action_bars.iter() {
                w.write_all(&i.to_le_bytes())?;
            }

            // amount_of_spells: u8
            w.write_all(&(v.spells.len() as u8).to_le_bytes())?;

            // spells: u32[amount_of_spells]
            for i in v.spells.iter() {
                w.write_all(&i.to_le_bytes())?;
            }

            // amount_of_cooldowns: u8
            w.write_all(&(v.cooldowns.len() as u8).to_le_bytes())?;

            // cooldowns: PetSpellCooldown[amount_of_cooldowns]
            for i in v.cooldowns.iter() {
                i.write_into_vec(&mut w)?;
            }

        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(377, "SMSG_PET_SPELLS", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_PET_SPELLS {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_PET_SPELLS {}

impl SMSG_PET_SPELLS {
    pub(crate) fn size(&self) -> usize {
        8 // pet: Guid
        + if let Some(action_bars) = &self.action_bars {
            4 // duration: u32
            + 1 // react: PetReactState
            + 1 // command: PetCommandState
            + 1 // unknown: u8
            + 1 // pet_enabled: PetEnabled
            + 40 // action_bars: u32[10]
            + 1 // amount_of_spells: u8
            + action_bars.spells.len() * core::mem::size_of::<u32>() // spells: u32[amount_of_spells]
            + 1 // amount_of_cooldowns: u8
            + action_bars.cooldowns.len() * 12 // cooldowns: PetSpellCooldown[amount_of_cooldowns]
        } else {
            0
        }
    }
}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use core::time::Duration;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 78] = [ 0x00, 0x4C, 0x79, 0x01, 0x19, 0x00, 0x00, 0x2A, 0x00,
         0x00, 0x40, 0xF1, 0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x00, 0x00, 0x02,
         0x00, 0x00, 0x07, 0x01, 0x00, 0x00, 0x07, 0x00, 0x00, 0x00, 0x07, 0x26,
         0x0C, 0x00, 0x81, 0x00, 0x00, 0x00, 0x81, 0x00, 0x00, 0x00, 0x81, 0x00,
         0x00, 0x00, 0x81, 0x02, 0x00, 0x00, 0x06, 0x01, 0x00, 0x00, 0x06, 0x00,
         0x00, 0x00, 0x06, 0x04, 0x28, 0x49, 0x00, 0x01, 0x31, 0x49, 0x00, 0x01,
         0x34, 0x49, 0x00, 0x01, 0x26, 0x0C, 0x00, 0x81, 0x00, ];

    pub(crate) fn expected0() -> SMSG_PET_SPELLS {
        SMSG_PET_SPELLS {
            pet: Guid::new(0xF14000002A000019),
            action_bars: Some(SMSG_PET_SPELLS_action_bars {
                duration: 0x0,
                react: PetReactState::Defensive,
                command: PetCommandState::Follow,
                unknown: 0x0,
                pet_enabled: PetEnabled::Disabled,
                action_bars: [ 0x7000002, 0x7000001, 0x7000000, 0x81000C26, 0x81000000,
                     0x81000000, 0x81000000, 0x6000002, 0x6000001, 0x6000000, ],
                spells: vec![ 0x1004928, 0x1004931, 0x1004934, 0x81000C26, ],
                cooldowns: vec![ ],
            })
        }

    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_spells.wowm` line 60.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_pet_spells0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_SPELLS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_SPELLS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_spells.wowm` line 60.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_pet_spells0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_SPELLS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_SPELLS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_spells.wowm` line 60.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_pet_spells0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_SPELLS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_SPELLS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "tbc", test))]
mod test_tbc {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::tbc::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use core::time::Duration;
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 78] = [ 0x00, 0x4C, 0x79, 0x01, 0x19, 0x00, 0x00, 0x2A, 0x00,
         0x00, 0x40, 0xF1, 0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x00, 0x00, 0x02,
         0x00, 0x00, 0x07, 0x01, 0x00, 0x00, 0x07, 0x00, 0x00, 0x00, 0x07, 0x26,
         0x0C, 0x00, 0x81, 0x00, 0x00, 0x00, 0x81, 0x00, 0x00, 0x00, 0x81, 0x00,
         0x00, 0x00, 0x81, 0x02, 0x00, 0x00, 0x06, 0x01, 0x00, 0x00, 0x06, 0x00,
         0x00, 0x00, 0x06, 0x04, 0x28, 0x49, 0x00, 0x01, 0x31, 0x49, 0x00, 0x01,
         0x34, 0x49, 0x00, 0x01, 0x26, 0x0C, 0x00, 0x81, 0x00, ];

    pub(crate) fn expected0() -> SMSG_PET_SPELLS {
        SMSG_PET_SPELLS {
            pet: Guid::new(0xF14000002A000019),
            action_bars: Some(SMSG_PET_SPELLS_action_bars {
                duration: 0x0,
                react: PetReactState::Defensive,
                command: PetCommandState::Follow,
                unknown: 0x0,
                pet_enabled: PetEnabled::Disabled,
                action_bars: [ 0x7000002, 0x7000001, 0x7000000, 0x81000C26, 0x81000000,
                     0x81000000, 0x81000000, 0x6000002, 0x6000001, 0x6000000, ],
                spells: vec![ 0x1004928, 0x1004931, 0x1004934, 0x81000C26, ],
                cooldowns: vec![ ],
            })
        }

    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_spells.wowm` line 60.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_pet_spells0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_SPELLS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_SPELLS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_spells.wowm` line 60.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_pet_spells0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_SPELLS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_SPELLS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_spells.wowm` line 60.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_pet_spells0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_SPELLS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_SPELLS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_PET_SPELLS_action_bars {
    pub duration: u32,
    pub react: PetReactState,
    pub command: PetCommandState,
    pub unknown: u8,
    pub pet_enabled: PetEnabled,
    pub action_bars: [u32; 10],
    pub spells: Vec<u32>,
    pub cooldowns: Vec<PetSpellCooldown>,
}

