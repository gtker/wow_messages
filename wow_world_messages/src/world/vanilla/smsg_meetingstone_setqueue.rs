use std::io::{Read, Write};

use crate::vanilla::{
    Area, MeetingStoneStatus,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/meetingstone/smsg_meetingstone_setqueue.wowm:14`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/meetingstone/smsg_meetingstone_setqueue.wowm#L14):
/// ```text
/// smsg SMSG_MEETINGSTONE_SETQUEUE = 0x0295 {
///     (u32)Area area;
///     MeetingStoneStatus status;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_MEETINGSTONE_SETQUEUE {
    pub area: Area,
    pub status: MeetingStoneStatus,
}

impl crate::private::Sealed for SMSG_MEETINGSTONE_SETQUEUE {}
impl SMSG_MEETINGSTONE_SETQUEUE {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 5 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // area: Area
        let area = (crate::util::read_u32_le(&mut r)? as u16).try_into()?;

        // status: MeetingStoneStatus
        let status = crate::util::read_u8_le(&mut r)?.try_into()?;

        Ok(Self {
            area,
            status,
        })
    }

}

impl crate::Message for SMSG_MEETINGSTONE_SETQUEUE {
    const OPCODE: u32 = 0x0295;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_MEETINGSTONE_SETQUEUE"
    }

    fn size_without_header(&self) -> u32 {
        5
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // area: Area
        w.write_all(&u32::from(self.area.as_int()).to_le_bytes())?;

        // status: MeetingStoneStatus
        w.write_all(&(self.status.as_int().to_le_bytes()))?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(661, "SMSG_MEETINGSTONE_SETQUEUE", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_MEETINGSTONE_SETQUEUE {}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::SMSG_MEETINGSTONE_SETQUEUE;
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 9] = [ 0x00, 0x07, 0x95, 0x02, 0x00, 0x00, 0x00, 0x00, 0x05, ];

    pub(crate) fn expected0() -> SMSG_MEETINGSTONE_SETQUEUE {
        SMSG_MEETINGSTONE_SETQUEUE {
            area: Area::None,
            status: MeetingStoneStatus::None,
        }

    }

    // Generated from `wow_message_parser/wowm/world/meetingstone/smsg_meetingstone_setqueue.wowm` line 22.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_meetingstone_setqueue0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MEETINGSTONE_SETQUEUE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MEETINGSTONE_SETQUEUE, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(5 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/meetingstone/smsg_meetingstone_setqueue.wowm` line 22.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_meetingstone_setqueue0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MEETINGSTONE_SETQUEUE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MEETINGSTONE_SETQUEUE, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(5 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/meetingstone/smsg_meetingstone_setqueue.wowm` line 22.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_meetingstone_setqueue0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MEETINGSTONE_SETQUEUE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MEETINGSTONE_SETQUEUE, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(5 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

