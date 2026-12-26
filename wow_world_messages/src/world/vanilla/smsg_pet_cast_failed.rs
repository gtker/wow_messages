use std::io::{Read, Write};

use crate::vanilla::SpellCastResult;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/pet/smsg_pet_cast_failed.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/pet/smsg_pet_cast_failed.wowm#L1):
/// ```text
/// smsg SMSG_PET_CAST_FAILED = 0x0138 {
///     Spell id;
///     u8 unknown1;
///     SpellCastResult result;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_PET_CAST_FAILED {
    pub id: u32,
    /// vmangos sets to 2 and cmangos sets to 0.
    pub unknown1: u8,
    pub result: SpellCastResult,
}

impl crate::private::Sealed for SMSG_PET_CAST_FAILED {}
impl SMSG_PET_CAST_FAILED {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 6 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // id: Spell
        let id = crate::util::read_u32_le(&mut r)?;

        // unknown1: u8
        let unknown1 = crate::util::read_u8_le(&mut r)?;

        // result: SpellCastResult
        let result = crate::util::read_u8_le(&mut r)?.try_into()?;

        Ok(Self {
            id,
            unknown1,
            result,
        })
    }

}

impl crate::Message for SMSG_PET_CAST_FAILED {
    const OPCODE: u32 = 0x0138;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_PET_CAST_FAILED"
    }

    fn size_without_header(&self) -> u32 {
        6
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // id: Spell
        w.write_all(&self.id.to_le_bytes())?;

        // unknown1: u8
        w.write_all(&self.unknown1.to_le_bytes())?;

        // result: SpellCastResult
        w.write_all(&(self.result.as_int().to_le_bytes()))?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(312, "SMSG_PET_CAST_FAILED", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_PET_CAST_FAILED {}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 10] = [ 0x00, 0x08, 0x38, 0x01, 0x86, 0x1E, 0x00, 0x00, 0x02,
         0x59, ];

    pub(crate) fn expected0() -> SMSG_PET_CAST_FAILED {
        SMSG_PET_CAST_FAILED {
            id: 0x1E86,
            unknown1: 0x2,
            result: SpellCastResult::OutOfRange,
        }

    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_cast_failed.wowm` line 72.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_pet_cast_failed0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_CAST_FAILED(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_CAST_FAILED, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_cast_failed.wowm` line 72.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_pet_cast_failed0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_CAST_FAILED(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_CAST_FAILED, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_cast_failed.wowm` line 72.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_pet_cast_failed0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_CAST_FAILED(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_CAST_FAILED, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(6 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

