use std::io::{Read, Write};

use crate::vanilla::Map;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/raid/smsg_instance_reset.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/raid/smsg_instance_reset.wowm#L1):
/// ```text
/// smsg SMSG_INSTANCE_RESET = 0x031E {
///     Map map;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_INSTANCE_RESET {
    pub map: Map,
}

impl crate::private::Sealed for SMSG_INSTANCE_RESET {}
impl SMSG_INSTANCE_RESET {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 4 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // map: Map
        let map = crate::util::read_u32_le(&mut r)?.try_into()?;

        Ok(Self {
            map,
        })
    }

}

impl crate::Message for SMSG_INSTANCE_RESET {
    const OPCODE: u32 = 0x031e;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_INSTANCE_RESET"
    }

    fn size_without_header(&self) -> u32 {
        4
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // map: Map
        w.write_all(&(self.map.as_int().to_le_bytes()))?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(798, "SMSG_INSTANCE_RESET", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_INSTANCE_RESET {}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 8] = [ 0x00, 0x06, 0x1E, 0x03, 0xE6, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_INSTANCE_RESET {
        SMSG_INSTANCE_RESET {
            map: Map::BlackrockDepths,
        }

    }

    // Generated from `wow_message_parser/wowm/world/raid/smsg_instance_reset.wowm` line 7.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_instance_reset0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INSTANCE_RESET(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INSTANCE_RESET, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(4 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/raid/smsg_instance_reset.wowm` line 7.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_instance_reset0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INSTANCE_RESET(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INSTANCE_RESET, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(4 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/raid/smsg_instance_reset.wowm` line 7.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_instance_reset0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INSTANCE_RESET(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INSTANCE_RESET, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(4 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

