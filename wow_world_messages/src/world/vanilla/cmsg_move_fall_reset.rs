use std::io::{Read, Write};

use crate::vanilla::MovementInfo;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/cmsg/cmsg_move_fall_reset.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/cmsg/cmsg_move_fall_reset.wowm#L1):
/// ```text
/// cmsg CMSG_MOVE_FALL_RESET = 0x02CA {
///     MovementInfo info;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct CMSG_MOVE_FALL_RESET {
    pub info: MovementInfo,
}

impl crate::private::Sealed for CMSG_MOVE_FALL_RESET {}
impl CMSG_MOVE_FALL_RESET {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(28..=76).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // info: MovementInfo
        let info = MovementInfo::read(&mut r)?;

        Ok(Self {
            info,
        })
    }

}

impl crate::Message for CMSG_MOVE_FALL_RESET {
    const OPCODE: u32 = 0x02ca;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_MOVE_FALL_RESET"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // info: MovementInfo
        self.info.write_into_vec(&mut w)?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(714, "CMSG_MOVE_FALL_RESET", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_MOVE_FALL_RESET {}

impl CMSG_MOVE_FALL_RESET {
    pub(crate) const fn size(&self) -> usize {
        self.info.size() // info: MovementInfo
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
    const RAW0: [u8; 50] = [ 0x00, 0x30, 0xCA, 0x02, 0x00, 0x00, 0x01, 0x60, 0x00,
         0x00, 0x48, 0x2C, 0xD0, 0x01, 0x55, 0x8A, 0x07, 0xC6, 0x71, 0x89, 0x07,
         0x44, 0x49, 0x5B, 0xC5, 0x42, 0x4E, 0xCE, 0x18, 0x3F, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0xB9, 0xBB, 0x53, 0x3F, 0x72, 0xE4, 0x0F,
         0x3F, 0x33, 0x33, 0x33, 0x41, ];

    pub(crate) fn expected0() -> CMSG_MOVE_FALL_RESET {
        CMSG_MOVE_FALL_RESET {
            info: MovementInfo {
                flags: MovementInfo_MovementFlags::empty()
                    .set_forward()
                    .set_jumping(MovementInfo_MovementFlags_Jumping {
                        cos_angle: 0.8270832_f32,
                        sin_angle: 0.56207955_f32,
                        xy_speed: 11.2_f32,
                        z_speed: 0_f32,
                    })
                    .set_fallingfar()
                    ,
                timestamp: 0x1D02C48,
                position: Vector4d {
                    x: -8674.583_f32,
                    y: 542.1475_f32,
                    z: 98.67829_f32,
                    orientation: 0.59689796_f32,
                },
                fall_time: 0_f32,
            },
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_fall_reset.wowm` line 19.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_move_fall_reset0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_MOVE_FALL_RESET(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_MOVE_FALL_RESET, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_fall_reset.wowm` line 19.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_move_fall_reset0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_MOVE_FALL_RESET(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_MOVE_FALL_RESET, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_fall_reset.wowm` line 19.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_move_fall_reset0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_MOVE_FALL_RESET(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_MOVE_FALL_RESET, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

