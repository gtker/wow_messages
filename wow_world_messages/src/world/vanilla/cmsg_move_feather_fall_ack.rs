use std::io::{Read, Write};

use crate::Guid;
use crate::vanilla::MovementInfo;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/cmsg/cmsg_move_feather_fall_ack.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/cmsg/cmsg_move_feather_fall_ack.wowm#L1):
/// ```text
/// cmsg CMSG_MOVE_FEATHER_FALL_ACK = 0x02CF {
///     Guid guid;
///     u32 movement_counter;
///     MovementInfo info;
///     u32 apply;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct CMSG_MOVE_FEATHER_FALL_ACK {
    pub guid: Guid,
    pub movement_counter: u32,
    pub info: MovementInfo,
    pub apply: u32,
}

impl crate::private::Sealed for CMSG_MOVE_FEATHER_FALL_ACK {}
impl CMSG_MOVE_FEATHER_FALL_ACK {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(44..=92).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // guid: Guid
        let guid = crate::util::read_guid(&mut r)?;

        // movement_counter: u32
        let movement_counter = crate::util::read_u32_le(&mut r)?;

        // info: MovementInfo
        let info = MovementInfo::read(&mut r)?;

        // apply: u32
        let apply = crate::util::read_u32_le(&mut r)?;

        Ok(Self {
            guid,
            movement_counter,
            info,
            apply,
        })
    }

}

impl crate::Message for CMSG_MOVE_FEATHER_FALL_ACK {
    const OPCODE: u32 = 0x02cf;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_MOVE_FEATHER_FALL_ACK"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // guid: Guid
        w.write_all(&self.guid.guid().to_le_bytes())?;

        // movement_counter: u32
        w.write_all(&self.movement_counter.to_le_bytes())?;

        // info: MovementInfo
        self.info.write_into_vec(&mut w)?;

        // apply: u32
        w.write_all(&self.apply.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(719, "CMSG_MOVE_FEATHER_FALL_ACK", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_MOVE_FEATHER_FALL_ACK {}

impl CMSG_MOVE_FEATHER_FALL_ACK {
    pub(crate) const fn size(&self) -> usize {
        8 // guid: Guid
        + 4 // movement_counter: u32
        + self.info.size() // info: MovementInfo
        + 4 // apply: u32
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 50] = [ 0x00, 0x30, 0xCF, 0x02, 0x00, 0x00, 0x02, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x20, 0x76, 0xDC, 0x40, 0x02, 0xF0, 0x8C, 0x09, 0xC6, 0xBB, 0xF4, 0x25,
         0x44, 0x3B, 0x67, 0xC0, 0x42, 0x43, 0xE3, 0x44, 0x40, 0x0C, 0x01, 0x00,
         0x00, 0x00, 0x00, 0x80, 0x3F, ];

    pub(crate) fn expected0() -> CMSG_MOVE_FEATHER_FALL_ACK {
        CMSG_MOVE_FEATHER_FALL_ACK {
            guid: Guid::new(0x2),
            movement_counter: 0x0,
            info: MovementInfo {
                flags: MovementInfo_MovementFlags::empty()
                    .set_safe_fall()
                    ,
                timestamp: 0x240DC76,
                position: Vector4d {
                    x: -8803.234_f32,
                    y: 663.8239_f32,
                    z: 96.20162_f32,
                    orientation: 3.076371_f32,
                },
                fall_time: 0.000000000000000000000000000000000000000000376_f32,
            },
            apply: 0x3F800000,
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_feather_fall_ack.wowm` line 10.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_move_feather_fall_ack0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_MOVE_FEATHER_FALL_ACK(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_MOVE_FEATHER_FALL_ACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_feather_fall_ack.wowm` line 10.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_move_feather_fall_ack0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_MOVE_FEATHER_FALL_ACK(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_MOVE_FEATHER_FALL_ACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_feather_fall_ack.wowm` line 10.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_move_feather_fall_ack0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_MOVE_FEATHER_FALL_ACK(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_MOVE_FEATHER_FALL_ACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

