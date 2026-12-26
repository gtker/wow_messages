use std::io::{Read, Write};

use crate::shared::level_vanilla_tbc_wrath::Level;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/exp/smsg_levelup_info.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/exp/smsg_levelup_info.wowm#L1):
/// ```text
/// smsg SMSG_LEVELUP_INFO = 0x01D4 {
///     Level32 new_level;
///     u32 health;
///     u32 mana;
///     u32 rage;
///     u32 focus;
///     u32 energy;
///     u32 happiness;
///     u32 strength;
///     u32 agility;
///     u32 stamina;
///     u32 intellect;
///     u32 spirit;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_LEVELUP_INFO {
    pub new_level: Level,
    pub health: u32,
    pub mana: u32,
    pub rage: u32,
    pub focus: u32,
    pub energy: u32,
    pub happiness: u32,
    pub strength: u32,
    pub agility: u32,
    pub stamina: u32,
    pub intellect: u32,
    pub spirit: u32,
}

impl crate::private::Sealed for SMSG_LEVELUP_INFO {}
impl SMSG_LEVELUP_INFO {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 48 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // new_level: Level32
        let new_level = Level::new(crate::util::read_u32_le(&mut r)? as u8);

        // health: u32
        let health = crate::util::read_u32_le(&mut r)?;

        // mana: u32
        let mana = crate::util::read_u32_le(&mut r)?;

        // rage: u32
        let rage = crate::util::read_u32_le(&mut r)?;

        // focus: u32
        let focus = crate::util::read_u32_le(&mut r)?;

        // energy: u32
        let energy = crate::util::read_u32_le(&mut r)?;

        // happiness: u32
        let happiness = crate::util::read_u32_le(&mut r)?;

        // strength: u32
        let strength = crate::util::read_u32_le(&mut r)?;

        // agility: u32
        let agility = crate::util::read_u32_le(&mut r)?;

        // stamina: u32
        let stamina = crate::util::read_u32_le(&mut r)?;

        // intellect: u32
        let intellect = crate::util::read_u32_le(&mut r)?;

        // spirit: u32
        let spirit = crate::util::read_u32_le(&mut r)?;

        Ok(Self {
            new_level,
            health,
            mana,
            rage,
            focus,
            energy,
            happiness,
            strength,
            agility,
            stamina,
            intellect,
            spirit,
        })
    }

}

impl crate::Message for SMSG_LEVELUP_INFO {
    const OPCODE: u32 = 0x01d4;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_LEVELUP_INFO"
    }

    fn size_without_header(&self) -> u32 {
        48
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // new_level: Level32
        w.write_all(&u32::from(self.new_level.as_int()).to_le_bytes())?;

        // health: u32
        w.write_all(&self.health.to_le_bytes())?;

        // mana: u32
        w.write_all(&self.mana.to_le_bytes())?;

        // rage: u32
        w.write_all(&self.rage.to_le_bytes())?;

        // focus: u32
        w.write_all(&self.focus.to_le_bytes())?;

        // energy: u32
        w.write_all(&self.energy.to_le_bytes())?;

        // happiness: u32
        w.write_all(&self.happiness.to_le_bytes())?;

        // strength: u32
        w.write_all(&self.strength.to_le_bytes())?;

        // agility: u32
        w.write_all(&self.agility.to_le_bytes())?;

        // stamina: u32
        w.write_all(&self.stamina.to_le_bytes())?;

        // intellect: u32
        w.write_all(&self.intellect.to_le_bytes())?;

        // spirit: u32
        w.write_all(&self.spirit.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(468, "SMSG_LEVELUP_INFO", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_LEVELUP_INFO {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_LEVELUP_INFO {}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 52] = [ 0x00, 0x32, 0xD4, 0x01, 0x02, 0x00, 0x00, 0x00, 0x13,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
         0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_LEVELUP_INFO {
        SMSG_LEVELUP_INFO {
            new_level: Level::try_from(0x2).unwrap(),
            health: 0x13,
            mana: 0x0,
            rage: 0x0,
            focus: 0x0,
            energy: 0x0,
            happiness: 0x0,
            strength: 0x1,
            agility: 0x1,
            stamina: 0x1,
            intellect: 0x0,
            spirit: 0x0,
        }

    }

    // Generated from `wow_message_parser/wowm/world/exp/smsg_levelup_info.wowm` line 37.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_levelup_info0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LEVELUP_INFO(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LEVELUP_INFO, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(48 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/exp/smsg_levelup_info.wowm` line 37.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_levelup_info0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LEVELUP_INFO(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LEVELUP_INFO, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(48 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/exp/smsg_levelup_info.wowm` line 37.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_levelup_info0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LEVELUP_INFO(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LEVELUP_INFO, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(48 + HEADER_SIZE, RAW0.len());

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
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 52] = [ 0x00, 0x32, 0xD4, 0x01, 0x02, 0x00, 0x00, 0x00, 0x13,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
         0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_LEVELUP_INFO {
        SMSG_LEVELUP_INFO {
            new_level: Level::try_from(0x2).unwrap(),
            health: 0x13,
            mana: 0x0,
            rage: 0x0,
            focus: 0x0,
            energy: 0x0,
            happiness: 0x0,
            strength: 0x1,
            agility: 0x1,
            stamina: 0x1,
            intellect: 0x0,
            spirit: 0x0,
        }

    }

    // Generated from `wow_message_parser/wowm/world/exp/smsg_levelup_info.wowm` line 37.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_levelup_info0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LEVELUP_INFO(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LEVELUP_INFO, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(48 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/exp/smsg_levelup_info.wowm` line 37.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_levelup_info0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LEVELUP_INFO(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LEVELUP_INFO, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(48 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/exp/smsg_levelup_info.wowm` line 37.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_levelup_info0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LEVELUP_INFO(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LEVELUP_INFO, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(48 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

