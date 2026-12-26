use std::io::{Read, Write};

use crate::Guid;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/pet/cmsg_pet_spell_autocast.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/pet/cmsg_pet_spell_autocast.wowm#L1):
/// ```text
/// cmsg CMSG_PET_SPELL_AUTOCAST = 0x02F3 {
///     Guid guid;
///     Spell id;
///     Bool autocast_enabled;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CMSG_PET_SPELL_AUTOCAST {
    pub guid: Guid,
    pub id: u32,
    pub autocast_enabled: bool,
}

impl crate::private::Sealed for CMSG_PET_SPELL_AUTOCAST {}
impl CMSG_PET_SPELL_AUTOCAST {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 13 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // guid: Guid
        let guid = crate::util::read_guid(&mut r)?;

        // id: Spell
        let id = crate::util::read_u32_le(&mut r)?;

        // autocast_enabled: Bool
        let autocast_enabled = crate::util::read_bool_u8(&mut r)?;

        Ok(Self {
            guid,
            id,
            autocast_enabled,
        })
    }

}

impl crate::Message for CMSG_PET_SPELL_AUTOCAST {
    const OPCODE: u32 = 0x02f3;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_PET_SPELL_AUTOCAST"
    }

    fn size_without_header(&self) -> u32 {
        13
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // guid: Guid
        w.write_all(&self.guid.guid().to_le_bytes())?;

        // id: Spell
        w.write_all(&self.id.to_le_bytes())?;

        // autocast_enabled: Bool
        w.write_all(u8::from(self.autocast_enabled).to_le_bytes().as_slice())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(755, "CMSG_PET_SPELL_AUTOCAST", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_PET_SPELL_AUTOCAST {}

#[cfg(feature = "tbc")]
impl crate::tbc::ClientMessage for CMSG_PET_SPELL_AUTOCAST {}

#[cfg(feature = "wrath")]
impl crate::wrath::ClientMessage for CMSG_PET_SPELL_AUTOCAST {}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 19] = [ 0x00, 0x11, 0xF3, 0x02, 0x00, 0x00, 0x19, 0x00, 0x00,
         0x2A, 0x00, 0x00, 0x40, 0xF1, 0x26, 0x0C, 0x00, 0x00, 0x01, ];

    pub(crate) fn expected0() -> CMSG_PET_SPELL_AUTOCAST {
        CMSG_PET_SPELL_AUTOCAST {
            guid: Guid::new(0xF14000002A000019),
            id: 0xC26,
            autocast_enabled: true, 
        }

    }

    // Generated from `wow_message_parser/wowm/world/pet/cmsg_pet_spell_autocast.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_pet_spell_autocast0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_PET_SPELL_AUTOCAST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_PET_SPELL_AUTOCAST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(13 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/cmsg_pet_spell_autocast.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_pet_spell_autocast0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_PET_SPELL_AUTOCAST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_PET_SPELL_AUTOCAST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(13 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/cmsg_pet_spell_autocast.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_pet_spell_autocast0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_PET_SPELL_AUTOCAST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_PET_SPELL_AUTOCAST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(13 + HEADER_SIZE, RAW0.len());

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
    use crate::Guid;
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 19] = [ 0x00, 0x11, 0xF3, 0x02, 0x00, 0x00, 0x19, 0x00, 0x00,
         0x2A, 0x00, 0x00, 0x40, 0xF1, 0x26, 0x0C, 0x00, 0x00, 0x01, ];

    pub(crate) fn expected0() -> CMSG_PET_SPELL_AUTOCAST {
        CMSG_PET_SPELL_AUTOCAST {
            guid: Guid::new(0xF14000002A000019),
            id: 0xC26,
            autocast_enabled: true, 
        }

    }

    // Generated from `wow_message_parser/wowm/world/pet/cmsg_pet_spell_autocast.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_pet_spell_autocast0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_PET_SPELL_AUTOCAST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_PET_SPELL_AUTOCAST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(13 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/cmsg_pet_spell_autocast.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_pet_spell_autocast0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_PET_SPELL_AUTOCAST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_PET_SPELL_AUTOCAST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(13 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/cmsg_pet_spell_autocast.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_pet_spell_autocast0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_PET_SPELL_AUTOCAST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_PET_SPELL_AUTOCAST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(13 + HEADER_SIZE, RAW0.len());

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
    use crate::Guid;
    use crate::wrath::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 19] = [ 0x00, 0x11, 0xF3, 0x02, 0x00, 0x00, 0x19, 0x00, 0x00,
         0x2A, 0x00, 0x00, 0x40, 0xF1, 0x26, 0x0C, 0x00, 0x00, 0x01, ];

    pub(crate) fn expected0() -> CMSG_PET_SPELL_AUTOCAST {
        CMSG_PET_SPELL_AUTOCAST {
            guid: Guid::new(0xF14000002A000019),
            id: 0xC26,
            autocast_enabled: true, 
        }

    }

    // Generated from `wow_message_parser/wowm/world/pet/cmsg_pet_spell_autocast.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_pet_spell_autocast0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_PET_SPELL_AUTOCAST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_PET_SPELL_AUTOCAST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(13 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/cmsg_pet_spell_autocast.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_pet_spell_autocast0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_PET_SPELL_AUTOCAST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_PET_SPELL_AUTOCAST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(13 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/cmsg_pet_spell_autocast.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_pet_spell_autocast0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_PET_SPELL_AUTOCAST(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_PET_SPELL_AUTOCAST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(13 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

