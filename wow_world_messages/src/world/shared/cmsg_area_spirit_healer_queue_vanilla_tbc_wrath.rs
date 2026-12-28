use std::io::{Read, Write};

use crate::Guid;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/resurrect/cmsg_area_spirit_healer_queue.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/resurrect/cmsg_area_spirit_healer_queue.wowm#L1):
/// ```text
/// cmsg CMSG_AREA_SPIRIT_HEALER_QUEUE = 0x02E3 {
///     Guid guid;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CMSG_AREA_SPIRIT_HEALER_QUEUE {
    pub guid: Guid,
}

impl crate::private::Sealed for CMSG_AREA_SPIRIT_HEALER_QUEUE {}
impl CMSG_AREA_SPIRIT_HEALER_QUEUE {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 8 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // guid: Guid
        let guid = crate::util::read_guid(&mut r)?;

        Ok(Self {
            guid,
        })
    }

}

impl crate::Message for CMSG_AREA_SPIRIT_HEALER_QUEUE {
    const OPCODE: u32 = 0x02e3;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_AREA_SPIRIT_HEALER_QUEUE"
    }

    fn size_without_header(&self) -> u32 {
        8
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // guid: Guid
        w.write_all(&self.guid.guid().to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(739, "CMSG_AREA_SPIRIT_HEALER_QUEUE", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_AREA_SPIRIT_HEALER_QUEUE {}

#[cfg(feature = "tbc")]
impl crate::tbc::ClientMessage for CMSG_AREA_SPIRIT_HEALER_QUEUE {}

#[cfg(feature = "wrath")]
impl crate::wrath::ClientMessage for CMSG_AREA_SPIRIT_HEALER_QUEUE {}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 14] = [ 0x00, 0x0C, 0xE3, 0x02, 0x00, 0x00, 0xF1, 0x49, 0x02,
         0x3D, 0x33, 0x00, 0x30, 0xF1, ];

    pub(crate) fn expected0() -> CMSG_AREA_SPIRIT_HEALER_QUEUE {
        CMSG_AREA_SPIRIT_HEALER_QUEUE {
            guid: Guid::new(0xF13000333D0249F1),
        }

    }

    // Generated from `wow_message_parser/wowm/world/resurrect/cmsg_area_spirit_healer_queue.wowm` line 7.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_area_spirit_healer_queue0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AREA_SPIRIT_HEALER_QUEUE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AREA_SPIRIT_HEALER_QUEUE, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/resurrect/cmsg_area_spirit_healer_queue.wowm` line 7.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_area_spirit_healer_queue0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AREA_SPIRIT_HEALER_QUEUE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AREA_SPIRIT_HEALER_QUEUE, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/resurrect/cmsg_area_spirit_healer_queue.wowm` line 7.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_area_spirit_healer_queue0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AREA_SPIRIT_HEALER_QUEUE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AREA_SPIRIT_HEALER_QUEUE, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 14] = [ 0x00, 0x0C, 0xE3, 0x02, 0x00, 0x00, 0xF1, 0x49, 0x02,
         0x3D, 0x33, 0x00, 0x30, 0xF1, ];

    pub(crate) fn expected0() -> CMSG_AREA_SPIRIT_HEALER_QUEUE {
        CMSG_AREA_SPIRIT_HEALER_QUEUE {
            guid: Guid::new(0xF13000333D0249F1),
        }

    }

    // Generated from `wow_message_parser/wowm/world/resurrect/cmsg_area_spirit_healer_queue.wowm` line 7.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_area_spirit_healer_queue0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AREA_SPIRIT_HEALER_QUEUE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AREA_SPIRIT_HEALER_QUEUE, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/resurrect/cmsg_area_spirit_healer_queue.wowm` line 7.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_area_spirit_healer_queue0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AREA_SPIRIT_HEALER_QUEUE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AREA_SPIRIT_HEALER_QUEUE, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/resurrect/cmsg_area_spirit_healer_queue.wowm` line 7.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_area_spirit_healer_queue0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AREA_SPIRIT_HEALER_QUEUE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AREA_SPIRIT_HEALER_QUEUE, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 14] = [ 0x00, 0x0C, 0xE3, 0x02, 0x00, 0x00, 0xF1, 0x49, 0x02,
         0x3D, 0x33, 0x00, 0x30, 0xF1, ];

    pub(crate) fn expected0() -> CMSG_AREA_SPIRIT_HEALER_QUEUE {
        CMSG_AREA_SPIRIT_HEALER_QUEUE {
            guid: Guid::new(0xF13000333D0249F1),
        }

    }

    // Generated from `wow_message_parser/wowm/world/resurrect/cmsg_area_spirit_healer_queue.wowm` line 7.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_area_spirit_healer_queue0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AREA_SPIRIT_HEALER_QUEUE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AREA_SPIRIT_HEALER_QUEUE, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/resurrect/cmsg_area_spirit_healer_queue.wowm` line 7.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_area_spirit_healer_queue0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AREA_SPIRIT_HEALER_QUEUE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AREA_SPIRIT_HEALER_QUEUE, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/resurrect/cmsg_area_spirit_healer_queue.wowm` line 7.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_area_spirit_healer_queue0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AREA_SPIRIT_HEALER_QUEUE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AREA_SPIRIT_HEALER_QUEUE, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

