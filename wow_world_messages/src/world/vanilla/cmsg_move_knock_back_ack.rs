use std::io::{Read, Write};

use crate::Guid;
use crate::vanilla::MovementInfo;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/cmsg/cmsg_move_knock_back_ack.wowm:3`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/cmsg/cmsg_move_knock_back_ack.wowm#L3):
/// ```text
/// cmsg CMSG_MOVE_KNOCK_BACK_ACK = 0x00F0 {
///     Guid guid;
///     u32 counter;
///     MovementInfo info;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct CMSG_MOVE_KNOCK_BACK_ACK {
    pub guid: Guid,
    pub counter: u32,
    pub info: MovementInfo,
}

impl crate::private::Sealed for CMSG_MOVE_KNOCK_BACK_ACK {}
impl CMSG_MOVE_KNOCK_BACK_ACK {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(40..=88).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // guid: Guid
        let guid = crate::util::read_guid(&mut r)?;

        // counter: u32
        let counter = crate::util::read_u32_le(&mut r)?;

        // info: MovementInfo
        let info = MovementInfo::read(&mut r)?;

        Ok(Self {
            guid,
            counter,
            info,
        })
    }

}

impl crate::Message for CMSG_MOVE_KNOCK_BACK_ACK {
    const OPCODE: u32 = 0x00f0;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_MOVE_KNOCK_BACK_ACK"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // guid: Guid
        w.write_all(&self.guid.guid().to_le_bytes())?;

        // counter: u32
        w.write_all(&self.counter.to_le_bytes())?;

        // info: MovementInfo
        self.info.write_into_vec(&mut w)?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(240, "CMSG_MOVE_KNOCK_BACK_ACK", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_MOVE_KNOCK_BACK_ACK {}

impl CMSG_MOVE_KNOCK_BACK_ACK {
    pub(crate) const fn size(&self) -> usize {
        8 // guid: Guid
        + 4 // counter: u32
        + self.info.size() // info: MovementInfo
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
    const RAW0: [u8; 62] = [ 0x00, 0x3C, 0xF0, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x20, 0x00,
         0x00, 0x84, 0xD2, 0xCA, 0x00, 0x20, 0x4B, 0x15, 0x44, 0xC3, 0x37, 0x94,
         0xC4, 0xA6, 0xDF, 0x43, 0xC3, 0x45, 0xA6, 0xC2, 0x40, 0x00, 0x00, 0x00,
         0x00, 0x9A, 0x99, 0x29, 0xC1, 0x09, 0x8C, 0xA8, 0xBE, 0x30, 0xBB, 0x71,
         0xBF, 0x00, 0x00, 0xA0, 0x40, ];

    pub(crate) fn expected0() -> CMSG_MOVE_KNOCK_BACK_ACK {
        CMSG_MOVE_KNOCK_BACK_ACK {
            guid: Guid::new(0x3),
            counter: 0x1,
            info: MovementInfo {
                flags: MovementInfo_MovementFlags::empty()
                    .set_forward()
                    .set_jumping(MovementInfo_MovementFlags_Jumping {
                        cos_angle: -0.32919338_f32,
                        sin_angle: -0.9442625_f32,
                        xy_speed: 5_f32,
                        z_speed: -10.6_f32,
                    })
                    ,
                timestamp: 0xCAD284,
                position: Vector4d {
                    x: 597.1738_f32,
                    y: -1185.7426_f32,
                    z: -195.87363_f32,
                    orientation: 6.0827966_f32,
                },
                fall_time: 0_f32,
            },
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_knock_back_ack.wowm` line 9.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_move_knock_back_ack0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_MOVE_KNOCK_BACK_ACK(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_MOVE_KNOCK_BACK_ACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_knock_back_ack.wowm` line 9.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_move_knock_back_ack0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_MOVE_KNOCK_BACK_ACK(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_MOVE_KNOCK_BACK_ACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_knock_back_ack.wowm` line 9.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_move_knock_back_ack0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_MOVE_KNOCK_BACK_ACK(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_MOVE_KNOCK_BACK_ACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

