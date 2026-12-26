use std::io::{Read, Write};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/spell/smsg_set_flat_spell_modifier.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/spell/smsg_set_flat_spell_modifier.wowm#L1):
/// ```text
/// smsg SMSG_SET_FLAT_SPELL_MODIFIER = 0x0266 {
///     u8 eff;
///     u8 op;
///     u32 value;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_SET_FLAT_SPELL_MODIFIER {
    pub eff: u8,
    pub op: u8,
    pub value: u32,
}

impl crate::private::Sealed for SMSG_SET_FLAT_SPELL_MODIFIER {}
impl SMSG_SET_FLAT_SPELL_MODIFIER {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 6 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // eff: u8
        let eff = crate::util::read_u8_le(&mut r)?;

        // op: u8
        let op = crate::util::read_u8_le(&mut r)?;

        // value: u32
        let value = crate::util::read_u32_le(&mut r)?;

        Ok(Self {
            eff,
            op,
            value,
        })
    }

}

impl crate::Message for SMSG_SET_FLAT_SPELL_MODIFIER {
    const OPCODE: u32 = 0x0266;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_SET_FLAT_SPELL_MODIFIER"
    }

    fn size_without_header(&self) -> u32 {
        6
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // eff: u8
        w.write_all(&self.eff.to_le_bytes())?;

        // op: u8
        w.write_all(&self.op.to_le_bytes())?;

        // value: u32
        w.write_all(&self.value.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(614, "SMSG_SET_FLAT_SPELL_MODIFIER", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_SET_FLAT_SPELL_MODIFIER {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_SET_FLAT_SPELL_MODIFIER {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_SET_FLAT_SPELL_MODIFIER {}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 10] = [ 0x00, 0x08, 0x66, 0x02, 0x03, 0x01, 0xE8, 0x03, 0x00,
         0x00, ];

    pub(crate) fn expected0() -> SMSG_SET_FLAT_SPELL_MODIFIER {
        SMSG_SET_FLAT_SPELL_MODIFIER {
            eff: 0x3,
            op: 0x1,
            value: 0x3E8,
        }

    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_set_flat_spell_modifier.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_set_flat_spell_modifier0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SET_FLAT_SPELL_MODIFIER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SET_FLAT_SPELL_MODIFIER, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_set_flat_spell_modifier.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_set_flat_spell_modifier0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SET_FLAT_SPELL_MODIFIER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SET_FLAT_SPELL_MODIFIER, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_set_flat_spell_modifier.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_set_flat_spell_modifier0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SET_FLAT_SPELL_MODIFIER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SET_FLAT_SPELL_MODIFIER, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 10] = [ 0x00, 0x08, 0x66, 0x02, 0x03, 0x01, 0xE8, 0x03, 0x00,
         0x00, ];

    pub(crate) fn expected0() -> SMSG_SET_FLAT_SPELL_MODIFIER {
        SMSG_SET_FLAT_SPELL_MODIFIER {
            eff: 0x3,
            op: 0x1,
            value: 0x3E8,
        }

    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_set_flat_spell_modifier.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_set_flat_spell_modifier0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SET_FLAT_SPELL_MODIFIER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SET_FLAT_SPELL_MODIFIER, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_set_flat_spell_modifier.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_set_flat_spell_modifier0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SET_FLAT_SPELL_MODIFIER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SET_FLAT_SPELL_MODIFIER, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_set_flat_spell_modifier.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_set_flat_spell_modifier0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SET_FLAT_SPELL_MODIFIER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SET_FLAT_SPELL_MODIFIER, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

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
    use crate::wrath::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 10] = [ 0x00, 0x08, 0x66, 0x02, 0x03, 0x01, 0xE8, 0x03, 0x00,
         0x00, ];

    pub(crate) fn expected0() -> SMSG_SET_FLAT_SPELL_MODIFIER {
        SMSG_SET_FLAT_SPELL_MODIFIER {
            eff: 0x3,
            op: 0x1,
            value: 0x3E8,
        }

    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_set_flat_spell_modifier.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_set_flat_spell_modifier0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SET_FLAT_SPELL_MODIFIER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SET_FLAT_SPELL_MODIFIER, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_set_flat_spell_modifier.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_set_flat_spell_modifier0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SET_FLAT_SPELL_MODIFIER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SET_FLAT_SPELL_MODIFIER, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_set_flat_spell_modifier.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_set_flat_spell_modifier0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_SET_FLAT_SPELL_MODIFIER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_SET_FLAT_SPELL_MODIFIER, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

