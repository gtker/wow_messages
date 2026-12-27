use std::io::{Read, Write};

use crate::Guid;
use crate::vanilla::MovementInfo;

/// Sent to observers after the mover has acknowledged the change.
/// There does not appear to be a CMSG version of this MSG.
/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/msg/msg_move_set_run_back_speed.wowm:3`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/msg/msg_move_set_run_back_speed.wowm#L3):
/// ```text
/// smsg MSG_MOVE_SET_RUN_BACK_SPEED_Server = 0x00CF {
///     PackedGuid player;
///     MovementInfo info;
///     f32 new_speed;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct MSG_MOVE_SET_RUN_BACK_SPEED_Server {
    pub player: Guid,
    pub info: MovementInfo,
    /// In yards per second.
    pub new_speed: f32,
}

impl crate::private::Sealed for MSG_MOVE_SET_RUN_BACK_SPEED_Server {}
impl MSG_MOVE_SET_RUN_BACK_SPEED_Server {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(33..=89).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // player: PackedGuid
        let player = crate::util::read_packed_guid(&mut r)?;

        // info: MovementInfo
        let info = MovementInfo::read(&mut r)?;

        // new_speed: f32
        let new_speed = crate::util::read_f32_le(&mut r)?;

        Ok(Self {
            player,
            info,
            new_speed,
        })
    }

}

impl crate::Message for MSG_MOVE_SET_RUN_BACK_SPEED_Server {
    const OPCODE: u32 = 0x00cf;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "MSG_MOVE_SET_RUN_BACK_SPEED_Server"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // player: PackedGuid
        crate::util::write_packed_guid(&self.player, &mut w)?;

        // info: MovementInfo
        self.info.write_into_vec(&mut w)?;

        // new_speed: f32
        w.write_all(&self.new_speed.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(207, "MSG_MOVE_SET_RUN_BACK_SPEED_Server", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for MSG_MOVE_SET_RUN_BACK_SPEED_Server {}

impl MSG_MOVE_SET_RUN_BACK_SPEED_Server {
    pub(crate) const fn size(&self) -> usize {
        crate::util::packed_guid_size(&self.player) // player: PackedGuid
        + self.info.size() // info: MovementInfo
        + 4 // new_speed: f32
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
    const RAW0: [u8; 38] = [ 0x00, 0x24, 0xCF, 0x00, 0x01, 0x03, 0x00, 0x00, 0x00,
         0x00, 0x20, 0xF1, 0x43, 0x02, 0xF7, 0x6D, 0x0E, 0xC6, 0x4C, 0x15, 0xBC,
         0x43, 0xCB, 0xB2, 0xBA, 0x42, 0x7A, 0x2F, 0xB6, 0x40, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x90, 0x3F, ];

    pub(crate) fn expected0() -> MSG_MOVE_SET_RUN_BACK_SPEED_Server {
        MSG_MOVE_SET_RUN_BACK_SPEED_Server {
            player: Guid::new(0x3),
            info: MovementInfo {
                flags: MovementInfo_MovementFlags::empty()
                    ,
                timestamp: 0x243F120,
                position: Vector4d {
                    x: -9115.491_f32,
                    y: 376.16638_f32,
                    z: 93.349205_f32,
                    orientation: 5.6932955_f32,
                },
                fall_time: 0_f32,
            },
            new_speed: 1.125_f32,
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/msg/msg_move_set_run_back_speed.wowm` line 12.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_move_set_run_back_speed_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_MOVE_SET_RUN_BACK_SPEED(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_MOVE_SET_RUN_BACK_SPEED, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/msg/msg_move_set_run_back_speed.wowm` line 12.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_move_set_run_back_speed_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_MOVE_SET_RUN_BACK_SPEED(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_MOVE_SET_RUN_BACK_SPEED, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/msg/msg_move_set_run_back_speed.wowm` line 12.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_move_set_run_back_speed_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_MOVE_SET_RUN_BACK_SPEED(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_MOVE_SET_RUN_BACK_SPEED, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

