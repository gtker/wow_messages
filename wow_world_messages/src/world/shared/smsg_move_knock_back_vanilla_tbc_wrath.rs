use std::io::{Read, Write};

use crate::Guid;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/smsg/smsg_move_knock_back.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/smsg/smsg_move_knock_back.wowm#L1):
/// ```text
/// smsg SMSG_MOVE_KNOCK_BACK = 0x00EF {
///     PackedGuid guid;
///     u32 movement_counter;
///     f32 v_cos;
///     f32 v_sin;
///     f32 horizontal_speed;
///     f32 vertical_speed;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct SMSG_MOVE_KNOCK_BACK {
    pub guid: Guid,
    /// mangoszero: Sequence
    /// mangoszero sets to 0
    pub movement_counter: u32,
    /// cmangos/mangoszero/vmangos: x direction
    pub v_cos: f32,
    /// cmangos/mangoszero/vmangos: y direction
    pub v_sin: f32,
    /// cmangos/mangoszero/vmangos: Horizontal speed
    pub horizontal_speed: f32,
    /// cmangos/mangoszero/vmangos: Z Movement speed (vertical)
    pub vertical_speed: f32,
}

impl crate::private::Sealed for SMSG_MOVE_KNOCK_BACK {}
impl SMSG_MOVE_KNOCK_BACK {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(21..=29).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // guid: PackedGuid
        let guid = crate::util::read_packed_guid(&mut r)?;

        // movement_counter: u32
        let movement_counter = crate::util::read_u32_le(&mut r)?;

        // v_cos: f32
        let v_cos = crate::util::read_f32_le(&mut r)?;

        // v_sin: f32
        let v_sin = crate::util::read_f32_le(&mut r)?;

        // horizontal_speed: f32
        let horizontal_speed = crate::util::read_f32_le(&mut r)?;

        // vertical_speed: f32
        let vertical_speed = crate::util::read_f32_le(&mut r)?;

        Ok(Self {
            guid,
            movement_counter,
            v_cos,
            v_sin,
            horizontal_speed,
            vertical_speed,
        })
    }

}

impl crate::Message for SMSG_MOVE_KNOCK_BACK {
    const OPCODE: u32 = 0x00ef;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_MOVE_KNOCK_BACK"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // guid: PackedGuid
        crate::util::write_packed_guid(&self.guid, &mut w)?;

        // movement_counter: u32
        w.write_all(&self.movement_counter.to_le_bytes())?;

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
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(239, "SMSG_MOVE_KNOCK_BACK", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_MOVE_KNOCK_BACK {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_MOVE_KNOCK_BACK {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_MOVE_KNOCK_BACK {}

impl SMSG_MOVE_KNOCK_BACK {
    pub(crate) const fn size(&self) -> usize {
        crate::util::packed_guid_size(&self.guid) // guid: PackedGuid
        + 4 // movement_counter: u32
        + 4 // v_cos: f32
        + 4 // v_sin: f32
        + 4 // horizontal_speed: f32
        + 4 // vertical_speed: f32
    }
}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 26] = [ 0x00, 0x18, 0xEF, 0x00, 0x01, 0x03, 0x01, 0x00, 0x00,
         0x00, 0x09, 0x8C, 0xA8, 0xBE, 0x30, 0xBB, 0x71, 0xBF, 0x00, 0x00, 0xA0,
         0x40, 0x9A, 0x99, 0x29, 0xC1, ];

    pub(crate) fn expected0() -> SMSG_MOVE_KNOCK_BACK {
        SMSG_MOVE_KNOCK_BACK {
            guid: Guid::new(0x3),
            movement_counter: 0x1,
            v_cos: -0.32919338_f32,
            v_sin: -0.9442625_f32,
            horizontal_speed: 5_f32,
            vertical_speed: -10.6_f32,
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_move_knock_back.wowm` line 18.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_move_knock_back0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MOVE_KNOCK_BACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MOVE_KNOCK_BACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_move_knock_back.wowm` line 18.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_move_knock_back0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MOVE_KNOCK_BACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MOVE_KNOCK_BACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_move_knock_back.wowm` line 18.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_move_knock_back0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MOVE_KNOCK_BACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MOVE_KNOCK_BACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 26] = [ 0x00, 0x18, 0xEF, 0x00, 0x01, 0x03, 0x01, 0x00, 0x00,
         0x00, 0x09, 0x8C, 0xA8, 0xBE, 0x30, 0xBB, 0x71, 0xBF, 0x00, 0x00, 0xA0,
         0x40, 0x9A, 0x99, 0x29, 0xC1, ];

    pub(crate) fn expected0() -> SMSG_MOVE_KNOCK_BACK {
        SMSG_MOVE_KNOCK_BACK {
            guid: Guid::new(0x3),
            movement_counter: 0x1,
            v_cos: -0.32919338_f32,
            v_sin: -0.9442625_f32,
            horizontal_speed: 5_f32,
            vertical_speed: -10.6_f32,
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_move_knock_back.wowm` line 18.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_move_knock_back0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MOVE_KNOCK_BACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MOVE_KNOCK_BACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_move_knock_back.wowm` line 18.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_move_knock_back0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MOVE_KNOCK_BACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MOVE_KNOCK_BACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_move_knock_back.wowm` line 18.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_move_knock_back0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MOVE_KNOCK_BACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MOVE_KNOCK_BACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 26] = [ 0x00, 0x18, 0xEF, 0x00, 0x01, 0x03, 0x01, 0x00, 0x00,
         0x00, 0x09, 0x8C, 0xA8, 0xBE, 0x30, 0xBB, 0x71, 0xBF, 0x00, 0x00, 0xA0,
         0x40, 0x9A, 0x99, 0x29, 0xC1, ];

    pub(crate) fn expected0() -> SMSG_MOVE_KNOCK_BACK {
        SMSG_MOVE_KNOCK_BACK {
            guid: Guid::new(0x3),
            movement_counter: 0x1,
            v_cos: -0.32919338_f32,
            v_sin: -0.9442625_f32,
            horizontal_speed: 5_f32,
            vertical_speed: -10.6_f32,
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_move_knock_back.wowm` line 18.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_move_knock_back0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MOVE_KNOCK_BACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MOVE_KNOCK_BACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_move_knock_back.wowm` line 18.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_move_knock_back0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MOVE_KNOCK_BACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MOVE_KNOCK_BACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_move_knock_back.wowm` line 18.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_move_knock_back0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MOVE_KNOCK_BACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MOVE_KNOCK_BACK, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

