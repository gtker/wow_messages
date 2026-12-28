use std::io::{Read, Write};

use crate::Guid;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/spell/smsg_spell_update_chain_targets.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/spell/smsg_spell_update_chain_targets.wowm#L1):
/// ```text
/// smsg SMSG_SPELL_UPDATE_CHAIN_TARGETS = 0x0330 {
///     Guid caster;
///     Spell spell;
///     u32 amount_of_targets;
///     Guid[amount_of_targets] targets;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_SPELL_UPDATE_CHAIN_TARGETS {
    pub caster: Guid,
    pub spell: u32,
    pub targets: Vec<Guid>,
}

impl crate::private::Sealed for SMSG_SPELL_UPDATE_CHAIN_TARGETS {}
impl SMSG_SPELL_UPDATE_CHAIN_TARGETS {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(16..=16777215).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // caster: Guid
        let caster = crate::util::read_guid(&mut r)?;

        // spell: Spell
        let spell = crate::util::read_u32_le(&mut r)?;

        // amount_of_targets: u32
        let amount_of_targets = crate::util::read_u32_le(&mut r)?;

        // targets: Guid[amount_of_targets]
        let targets = {
            let mut targets = Vec::with_capacity(amount_of_targets as usize);

            let allocation_size = u64::from(amount_of_targets) * 8;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE_WRATH {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_targets {
                targets.push(crate::util::read_guid(&mut r)?);
            }
            targets
        };

        Ok(Self {
            caster,
            spell,
            targets,
        })
    }

}

impl crate::Message for SMSG_SPELL_UPDATE_CHAIN_TARGETS {
    const OPCODE: u32 = 0x0330;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_SPELL_UPDATE_CHAIN_TARGETS"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // caster: Guid
        w.write_all(&self.caster.guid().to_le_bytes())?;

        // spell: Spell
        w.write_all(&self.spell.to_le_bytes())?;

        // amount_of_targets: u32
        w.write_all(&(self.targets.len() as u32).to_le_bytes())?;

        // targets: Guid[amount_of_targets]
        for i in self.targets.iter() {
            w.write_all(&i.guid().to_le_bytes())?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(816, "SMSG_SPELL_UPDATE_CHAIN_TARGETS", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_SPELL_UPDATE_CHAIN_TARGETS {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_SPELL_UPDATE_CHAIN_TARGETS {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_SPELL_UPDATE_CHAIN_TARGETS {}

impl SMSG_SPELL_UPDATE_CHAIN_TARGETS {
    pub(crate) fn size(&self) -> usize {
        8 // caster: Guid
        + 4 // spell: Spell
        + 4 // amount_of_targets: u32
        + self.targets.len() *  8 // targets: Guid[amount_of_targets]
    }
}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 28] = [ 0x00, 0x1A, 0x30, 0x03, 0x03, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0xB4, 0x2D, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xCA,
         0x0C, 0x00, 0x72, 0x1B, 0x00, 0x30, 0xF1, ];

    pub(crate) fn expected0() -> SMSG_SPELL_UPDATE_CHAIN_TARGETS {
        SMSG_SPELL_UPDATE_CHAIN_TARGETS {
            caster: Guid::new(0x3),
            spell: 0x2DB4,
            targets: vec![ Guid::new(0xF130001B72000CCA), ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_spell_update_chain_targets.wowm` line 10.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_spell_update_chain_targets0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SPELL_UPDATE_CHAIN_TARGETS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SPELL_UPDATE_CHAIN_TARGETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_spell_update_chain_targets.wowm` line 10.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_spell_update_chain_targets0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SPELL_UPDATE_CHAIN_TARGETS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SPELL_UPDATE_CHAIN_TARGETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_spell_update_chain_targets.wowm` line 10.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_spell_update_chain_targets0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SPELL_UPDATE_CHAIN_TARGETS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SPELL_UPDATE_CHAIN_TARGETS, got {opcode:#?}"),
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
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 28] = [ 0x00, 0x1A, 0x30, 0x03, 0x03, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0xB4, 0x2D, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xCA,
         0x0C, 0x00, 0x72, 0x1B, 0x00, 0x30, 0xF1, ];

    pub(crate) fn expected0() -> SMSG_SPELL_UPDATE_CHAIN_TARGETS {
        SMSG_SPELL_UPDATE_CHAIN_TARGETS {
            caster: Guid::new(0x3),
            spell: 0x2DB4,
            targets: vec![ Guid::new(0xF130001B72000CCA), ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_spell_update_chain_targets.wowm` line 10.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_spell_update_chain_targets0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SPELL_UPDATE_CHAIN_TARGETS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SPELL_UPDATE_CHAIN_TARGETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_spell_update_chain_targets.wowm` line 10.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_spell_update_chain_targets0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SPELL_UPDATE_CHAIN_TARGETS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SPELL_UPDATE_CHAIN_TARGETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_spell_update_chain_targets.wowm` line 10.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_spell_update_chain_targets0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SPELL_UPDATE_CHAIN_TARGETS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SPELL_UPDATE_CHAIN_TARGETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "wrath", test))]
mod test_wrath {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::wrath::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::wrath::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 28] = [ 0x00, 0x1A, 0x30, 0x03, 0x03, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0xB4, 0x2D, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xCA,
         0x0C, 0x00, 0x72, 0x1B, 0x00, 0x30, 0xF1, ];

    pub(crate) fn expected0() -> SMSG_SPELL_UPDATE_CHAIN_TARGETS {
        SMSG_SPELL_UPDATE_CHAIN_TARGETS {
            caster: Guid::new(0x3),
            spell: 0x2DB4,
            targets: vec![ Guid::new(0xF130001B72000CCA), ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_spell_update_chain_targets.wowm` line 10.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_spell_update_chain_targets0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SPELL_UPDATE_CHAIN_TARGETS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SPELL_UPDATE_CHAIN_TARGETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_spell_update_chain_targets.wowm` line 10.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_spell_update_chain_targets0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SPELL_UPDATE_CHAIN_TARGETS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SPELL_UPDATE_CHAIN_TARGETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_spell_update_chain_targets.wowm` line 10.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_spell_update_chain_targets0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SPELL_UPDATE_CHAIN_TARGETS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SPELL_UPDATE_CHAIN_TARGETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

