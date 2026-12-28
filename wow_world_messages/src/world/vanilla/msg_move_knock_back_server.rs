use std::io::{Read, Write};

use crate::Guid;
use crate::vanilla::MovementInfo;

/// Sent to observers of a knocked back player after [`CMSG_MOVE_KNOCK_BACK_ACK`](crate::vanilla::CMSG_MOVE_KNOCK_BACK_ACK).
/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/msg/msg_move_knock_back.wowm:2`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/msg/msg_move_knock_back.wowm#L2):
/// ```text
/// smsg MSG_MOVE_KNOCK_BACK_Server = 0x00F1 {
///     PackedGuid player;
///     MovementInfo info;
///     f32 v_cos;
///     f32 v_sin;
///     f32 horizontal_speed;
///     f32 vertical_speed;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct MSG_MOVE_KNOCK_BACK_Server {
    pub player: Guid,
    pub info: MovementInfo,
    /// vmangos: x direction
    pub v_cos: f32,
    /// vmangos: y direction
    pub v_sin: f32,
    /// vmangos: horizontal speed
    pub horizontal_speed: f32,
    /// vmangos: vertical speed, negative is up
    pub vertical_speed: f32,
}

impl crate::private::Sealed for MSG_MOVE_KNOCK_BACK_Server {}
impl MSG_MOVE_KNOCK_BACK_Server {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(45..=101).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // player: PackedGuid
        let player = crate::util::read_packed_guid(&mut r)?;

        // info: MovementInfo
        let info = MovementInfo::read(&mut r)?;

        // v_cos: f32
        let v_cos = crate::util::read_f32_le(&mut r)?;

        // v_sin: f32
        let v_sin = crate::util::read_f32_le(&mut r)?;

        // horizontal_speed: f32
        let horizontal_speed = crate::util::read_f32_le(&mut r)?;

        // vertical_speed: f32
        let vertical_speed = crate::util::read_f32_le(&mut r)?;

        Ok(Self {
            player,
            info,
            v_cos,
            v_sin,
            horizontal_speed,
            vertical_speed,
        })
    }

}

impl crate::Message for MSG_MOVE_KNOCK_BACK_Server {
    const OPCODE: u32 = 0x00f1;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "MSG_MOVE_KNOCK_BACK_Server"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // player: PackedGuid
        crate::util::write_packed_guid(&self.player, &mut w)?;

        // info: MovementInfo
        self.info.write_into_vec(&mut w)?;

        // v_cos: f32
        w.write_all(&self.v_cos.to_le_bytes())?;

        // v_sin: f32
        w.write_all(&self.v_sin.to_le_bytes())?;

        // horizontal_speed: f32
        w.write_all(&self.horizontal_speed.to_le_bytes())?;

        // vertical_speed: f32
        w.write_all(&self.vertical_speed.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(241, "MSG_MOVE_KNOCK_BACK_Server", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for MSG_MOVE_KNOCK_BACK_Server {}

impl MSG_MOVE_KNOCK_BACK_Server {
    pub(crate) const fn size(&self) -> usize {
        crate::util::packed_guid_size(&self.player) // player: PackedGuid
        + self.info.size() // info: MovementInfo
        + 4 // v_cos: f32
        + 4 // v_sin: f32
        + 4 // horizontal_speed: f32
        + 4 // vertical_speed: f32
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 66] = [ 0x00, 0x40, 0xF1, 0x00, 0x01, 0x03, 0x05, 0x20, 0x00,
         0x00, 0x04, 0xE5, 0x3C, 0x00, 0xDF, 0xD4, 0x6D, 0x44, 0xCE, 0x6D, 0x1B,
         0xC4, 0x76, 0xA8, 0x49, 0xC3, 0xDE, 0x3E, 0xA5, 0x40, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x20, 0xC1, 0xAD, 0xA9, 0x56, 0xBF, 0xFF, 0x7B, 0x0B,
         0x3F, 0x00, 0x00, 0xA0, 0x40, 0xAD, 0xA9, 0x56, 0xBF, 0xFF, 0x7B, 0x0B,
         0x3F, 0x00, 0x00, 0xA0, 0x40, 0x00, 0x00, 0x20, 0xC1, ];

    pub(crate) fn expected0() -> MSG_MOVE_KNOCK_BACK_Server {
        MSG_MOVE_KNOCK_BACK_Server {
            player: Guid::new(0x3),
            info: MovementInfo {
                flags: MovementInfo_MovementFlags::empty()
                    .set_forward()
                    .set_strafe_left()
                    .set_jumping(MovementInfo_MovementFlags_Jumping {
                        cos_angle: -0.83852655_f32,
                        sin_angle: 0.5448608_f32,
                        xy_speed: 5_f32,
                        z_speed: -10_f32,
                    })
                    ,
                timestamp: 0x3CE504,
                position: Vector4d {
                    x: 951.3261_f32,
                    y: -621.7157_f32,
                    z: -201.65805_f32,
                    orientation: 5.163924_f32,
                },
                fall_time: 0_f32,
            },
            v_cos: -0.83852655_f32,
            v_sin: 0.5448608_f32,
            horizontal_speed: 5_f32,
            vertical_speed: -10_f32,
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/msg/msg_move_knock_back.wowm` line 28.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_move_knock_back_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_MOVE_KNOCK_BACK(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_MOVE_KNOCK_BACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/msg/msg_move_knock_back.wowm` line 28.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_move_knock_back_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_MOVE_KNOCK_BACK(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_MOVE_KNOCK_BACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/msg/msg_move_knock_back.wowm` line 28.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_move_knock_back_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_MOVE_KNOCK_BACK(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_MOVE_KNOCK_BACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

