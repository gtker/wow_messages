use std::io::{Read, Write};

use crate::vanilla::MovementInfo;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/cmsg/cmsg_move_spline_done.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/cmsg/cmsg_move_spline_done.wowm#L1):
/// ```text
/// cmsg CMSG_MOVE_SPLINE_DONE = 0x02C9 {
///     MovementInfo info;
///     u32 movement_counter;
///     u32 unknown1;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct CMSG_MOVE_SPLINE_DONE {
    pub info: MovementInfo,
    pub movement_counter: u32,
    pub unknown1: u32,
}

impl crate::private::Sealed for CMSG_MOVE_SPLINE_DONE {}
impl CMSG_MOVE_SPLINE_DONE {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(36..=84).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // info: MovementInfo
        let info = MovementInfo::read(&mut r)?;

        // movement_counter: u32
        let movement_counter = crate::util::read_u32_le(&mut r)?;

        // unknown1: u32
        let unknown1 = crate::util::read_u32_le(&mut r)?;

        Ok(Self {
            info,
            movement_counter,
            unknown1,
        })
    }

}

impl crate::Message for CMSG_MOVE_SPLINE_DONE {
    const OPCODE: u32 = 0x02c9;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_MOVE_SPLINE_DONE"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // info: MovementInfo
        self.info.write_into_vec(&mut w)?;

        // movement_counter: u32
        w.write_all(&self.movement_counter.to_le_bytes())?;

        // unknown1: u32
        w.write_all(&self.unknown1.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(713, "CMSG_MOVE_SPLINE_DONE", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_MOVE_SPLINE_DONE {}

impl CMSG_MOVE_SPLINE_DONE {
    pub(crate) const fn size(&self) -> usize {
        self.info.size() // info: MovementInfo
        + 4 // movement_counter: u32
        + 4 // unknown1: u32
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
    const RAW0: [u8; 42] = [ 0x00, 0x28, 0xC9, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x7E, 0x71, 0xA4, 0x01, 0x98, 0x67, 0x0C, 0xC6, 0xD9, 0x65, 0x7D,
         0xC2, 0x09, 0xEA, 0xB3, 0x42, 0x55, 0x0B, 0xF6, 0x3F, 0xAB, 0x02, 0x00,
         0x00, 0x51, 0xD7, 0x00, 0x00, 0x00, 0x00, 0x80, 0x3F, ];

    pub(crate) fn expected0() -> CMSG_MOVE_SPLINE_DONE {
        CMSG_MOVE_SPLINE_DONE {
            info: MovementInfo {
                flags: MovementInfo_MovementFlags::empty()
                    ,
                timestamp: 0x1A4717E,
                position: Vector4d {
                    x: -8985.898_f32,
                    y: -63.34946_f32,
                    z: 89.9571_f32,
                    orientation: 1.9222208_f32,
                },
                fall_time: 0.000000000000000000000000000000000000000000957_f32,
            },
            movement_counter: 0xD751,
            unknown1: 0x3F800000,
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_spline_done.wowm` line 16.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_move_spline_done0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_MOVE_SPLINE_DONE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_MOVE_SPLINE_DONE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_spline_done.wowm` line 16.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_move_spline_done0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_MOVE_SPLINE_DONE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_MOVE_SPLINE_DONE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_spline_done.wowm` line 16.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_move_spline_done0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_MOVE_SPLINE_DONE(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_MOVE_SPLINE_DONE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

