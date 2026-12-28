use std::io::{Read, Write};

use crate::Guid;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/resurrect/smsg_area_spirit_healer_time.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/resurrect/smsg_area_spirit_healer_time.wowm#L1):
/// ```text
/// smsg SMSG_AREA_SPIRIT_HEALER_TIME = 0x02E4 {
///     Guid guid;
///     u32 next_resurrect_time;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_AREA_SPIRIT_HEALER_TIME {
    pub guid: Guid,
    pub next_resurrect_time: u32,
}

impl crate::private::Sealed for SMSG_AREA_SPIRIT_HEALER_TIME {}
impl SMSG_AREA_SPIRIT_HEALER_TIME {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 12 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // guid: Guid
        let guid = crate::util::read_guid(&mut r)?;

        // next_resurrect_time: u32
        let next_resurrect_time = crate::util::read_u32_le(&mut r)?;

        Ok(Self {
            guid,
            next_resurrect_time,
        })
    }

}

impl crate::Message for SMSG_AREA_SPIRIT_HEALER_TIME {
    const OPCODE: u32 = 0x02e4;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_AREA_SPIRIT_HEALER_TIME"
    }

    fn size_without_header(&self) -> u32 {
        12
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // guid: Guid
        w.write_all(&self.guid.guid().to_le_bytes())?;

        // next_resurrect_time: u32
        w.write_all(&self.next_resurrect_time.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(740, "SMSG_AREA_SPIRIT_HEALER_TIME", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_AREA_SPIRIT_HEALER_TIME {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_AREA_SPIRIT_HEALER_TIME {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_AREA_SPIRIT_HEALER_TIME {}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 16] = [ 0x00, 0x0E, 0xE4, 0x02, 0xF1, 0x49, 0x02, 0x3D, 0x33,
         0x00, 0x30, 0xF1, 0x01, 0x37, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_AREA_SPIRIT_HEALER_TIME {
        SMSG_AREA_SPIRIT_HEALER_TIME {
            guid: Guid::new(0xF13000333D0249F1),
            next_resurrect_time: 0x3701,
        }

    }

    // Generated from `wow_message_parser/wowm/world/resurrect/smsg_area_spirit_healer_time.wowm` line 8.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_area_spirit_healer_time0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_AREA_SPIRIT_HEALER_TIME(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_AREA_SPIRIT_HEALER_TIME, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/resurrect/smsg_area_spirit_healer_time.wowm` line 8.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_area_spirit_healer_time0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_AREA_SPIRIT_HEALER_TIME(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_AREA_SPIRIT_HEALER_TIME, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/resurrect/smsg_area_spirit_healer_time.wowm` line 8.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_area_spirit_healer_time0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_AREA_SPIRIT_HEALER_TIME(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_AREA_SPIRIT_HEALER_TIME, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 16] = [ 0x00, 0x0E, 0xE4, 0x02, 0xF1, 0x49, 0x02, 0x3D, 0x33,
         0x00, 0x30, 0xF1, 0x01, 0x37, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_AREA_SPIRIT_HEALER_TIME {
        SMSG_AREA_SPIRIT_HEALER_TIME {
            guid: Guid::new(0xF13000333D0249F1),
            next_resurrect_time: 0x3701,
        }

    }

    // Generated from `wow_message_parser/wowm/world/resurrect/smsg_area_spirit_healer_time.wowm` line 8.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_area_spirit_healer_time0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_AREA_SPIRIT_HEALER_TIME(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_AREA_SPIRIT_HEALER_TIME, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/resurrect/smsg_area_spirit_healer_time.wowm` line 8.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_area_spirit_healer_time0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_AREA_SPIRIT_HEALER_TIME(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_AREA_SPIRIT_HEALER_TIME, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/resurrect/smsg_area_spirit_healer_time.wowm` line 8.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_area_spirit_healer_time0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_AREA_SPIRIT_HEALER_TIME(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_AREA_SPIRIT_HEALER_TIME, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 16] = [ 0x00, 0x0E, 0xE4, 0x02, 0xF1, 0x49, 0x02, 0x3D, 0x33,
         0x00, 0x30, 0xF1, 0x01, 0x37, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_AREA_SPIRIT_HEALER_TIME {
        SMSG_AREA_SPIRIT_HEALER_TIME {
            guid: Guid::new(0xF13000333D0249F1),
            next_resurrect_time: 0x3701,
        }

    }

    // Generated from `wow_message_parser/wowm/world/resurrect/smsg_area_spirit_healer_time.wowm` line 8.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_area_spirit_healer_time0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_AREA_SPIRIT_HEALER_TIME(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_AREA_SPIRIT_HEALER_TIME, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/resurrect/smsg_area_spirit_healer_time.wowm` line 8.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_area_spirit_healer_time0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_AREA_SPIRIT_HEALER_TIME(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_AREA_SPIRIT_HEALER_TIME, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/resurrect/smsg_area_spirit_healer_time.wowm` line 8.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_area_spirit_healer_time0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_AREA_SPIRIT_HEALER_TIME(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_AREA_SPIRIT_HEALER_TIME, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(12 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

