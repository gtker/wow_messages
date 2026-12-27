use std::io::{Read, Write};

use crate::Guid;
use crate::vanilla::MovementInfo;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/cmsg/cmsg_force_move_unroot_ack.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/cmsg/cmsg_force_move_unroot_ack.wowm#L1):
/// ```text
/// cmsg CMSG_FORCE_MOVE_UNROOT_ACK = 0x00EB {
///     Guid guid;
///     u32 movement_counter;
///     MovementInfo info;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct CMSG_FORCE_MOVE_UNROOT_ACK {
    pub guid: Guid,
    pub movement_counter: u32,
    pub info: MovementInfo,
}

impl crate::private::Sealed for CMSG_FORCE_MOVE_UNROOT_ACK {}
impl CMSG_FORCE_MOVE_UNROOT_ACK {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(40..=88).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // guid: Guid
        let guid = crate::util::read_guid(&mut r)?;

        // movement_counter: u32
        let movement_counter = crate::util::read_u32_le(&mut r)?;

        // info: MovementInfo
        let info = MovementInfo::read(&mut r)?;

        Ok(Self {
            guid,
            movement_counter,
            info,
        })
    }

}

impl crate::Message for CMSG_FORCE_MOVE_UNROOT_ACK {
    const OPCODE: u32 = 0x00eb;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_FORCE_MOVE_UNROOT_ACK"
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

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(235, "CMSG_FORCE_MOVE_UNROOT_ACK", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_FORCE_MOVE_UNROOT_ACK {}

impl CMSG_FORCE_MOVE_UNROOT_ACK {
    pub(crate) const fn size(&self) -> usize {
        8 // guid: Guid
        + 4 // movement_counter: u32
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
    const RAW0: [u8; 62] = [ 0x00, 0x3C, 0xEB, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x20, 0x00,
         0x00, 0x32, 0xB0, 0x03, 0x02, 0x20, 0x23, 0x0A, 0xC6, 0xC1, 0xE1, 0x19,
         0x44, 0x74, 0xA5, 0xB9, 0x42, 0x35, 0x99, 0x75, 0x40, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x13, 0x7A, 0x44, 0xBF, 0xBF, 0x1C, 0x24,
         0xBF, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> CMSG_FORCE_MOVE_UNROOT_ACK {
        CMSG_FORCE_MOVE_UNROOT_ACK {
            guid: Guid::new(0x3),
            movement_counter: 0x4,
            info: MovementInfo {
                flags: MovementInfo_MovementFlags::empty()
                    .set_jumping(MovementInfo_MovementFlags_Jumping {
                        cos_angle: -0.7674877_f32,
                        sin_angle: -0.64106363_f32,
                        xy_speed: 0_f32,
                        z_speed: 0_f32,
                    })
                    ,
                timestamp: 0x203B032,
                position: Vector4d {
                    x: -8840.781_f32,
                    y: 615.5274_f32,
                    z: 92.82315_f32,
                    orientation: 3.837476_f32,
                },
                fall_time: 0_f32,
            },
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_force_move_unroot_ack.wowm` line 25.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_force_move_unroot_ack0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_FORCE_MOVE_UNROOT_ACK(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_FORCE_MOVE_UNROOT_ACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_force_move_unroot_ack.wowm` line 25.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_force_move_unroot_ack0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_FORCE_MOVE_UNROOT_ACK(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_FORCE_MOVE_UNROOT_ACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_force_move_unroot_ack.wowm` line 25.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_force_move_unroot_ack0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_FORCE_MOVE_UNROOT_ACK(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_FORCE_MOVE_UNROOT_ACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

