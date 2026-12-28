use std::io::{Read, Write};

use wow_world_base::shared::timer_type_vanilla_tbc_wrath::TimerType;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/spell/smsg_start_mirror_timer.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/spell/smsg_start_mirror_timer.wowm#L1):
/// ```text
/// smsg SMSG_START_MIRROR_TIMER = 0x01D9 {
///     TimerType timer;
///     u32 time_remaining;
///     u32 duration;
///     u32 scale;
///     Bool is_frozen;
///     Spell id;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_START_MIRROR_TIMER {
    pub timer: TimerType,
    pub time_remaining: u32,
    pub duration: u32,
    pub scale: u32,
    pub is_frozen: bool,
    pub id: u32,
}

impl crate::private::Sealed for SMSG_START_MIRROR_TIMER {}
impl SMSG_START_MIRROR_TIMER {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 21 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // timer: TimerType
        let timer = crate::util::read_u32_le(&mut r)?.try_into()?;

        // time_remaining: u32
        let time_remaining = crate::util::read_u32_le(&mut r)?;

        // duration: u32
        let duration = crate::util::read_u32_le(&mut r)?;

        // scale: u32
        let scale = crate::util::read_u32_le(&mut r)?;

        // is_frozen: Bool
        let is_frozen = crate::util::read_bool_u8(&mut r)?;

        // id: Spell
        let id = crate::util::read_u32_le(&mut r)?;

        Ok(Self {
            timer,
            time_remaining,
            duration,
            scale,
            is_frozen,
            id,
        })
    }

}

impl crate::Message for SMSG_START_MIRROR_TIMER {
    const OPCODE: u32 = 0x01d9;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_START_MIRROR_TIMER"
    }

    fn size_without_header(&self) -> u32 {
        21
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // timer: TimerType
        w.write_all(&(self.timer.as_int().to_le_bytes()))?;

        // time_remaining: u32
        w.write_all(&self.time_remaining.to_le_bytes())?;

        // duration: u32
        w.write_all(&self.duration.to_le_bytes())?;

        // scale: u32
        w.write_all(&self.scale.to_le_bytes())?;

        // is_frozen: Bool
        w.write_all(u8::from(self.is_frozen).to_le_bytes().as_slice())?;

        // id: Spell
        w.write_all(&self.id.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(473, "SMSG_START_MIRROR_TIMER", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_START_MIRROR_TIMER {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_START_MIRROR_TIMER {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_START_MIRROR_TIMER {}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 25] = [ 0x00, 0x17, 0xD9, 0x01, 0x01, 0x00, 0x00, 0x00, 0x60,
         0xEA, 0x00, 0x00, 0x60, 0xEA, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x00,
         0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_START_MIRROR_TIMER {
        SMSG_START_MIRROR_TIMER {
            timer: TimerType::Breath,
            time_remaining: 0xEA60,
            duration: 0xEA60,
            scale: 0xFFFFFFFF,
            is_frozen: false, 
            id: 0x0,
        }

    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_start_mirror_timer.wowm` line 12.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_start_mirror_timer0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_START_MIRROR_TIMER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_START_MIRROR_TIMER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(21 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_start_mirror_timer.wowm` line 12.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_start_mirror_timer0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_START_MIRROR_TIMER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_START_MIRROR_TIMER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(21 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_start_mirror_timer.wowm` line 12.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_start_mirror_timer0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_START_MIRROR_TIMER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_START_MIRROR_TIMER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(21 + HEADER_SIZE, RAW0.len());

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
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 25] = [ 0x00, 0x17, 0xD9, 0x01, 0x01, 0x00, 0x00, 0x00, 0x60,
         0xEA, 0x00, 0x00, 0x60, 0xEA, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x00,
         0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_START_MIRROR_TIMER {
        SMSG_START_MIRROR_TIMER {
            timer: TimerType::Breath,
            time_remaining: 0xEA60,
            duration: 0xEA60,
            scale: 0xFFFFFFFF,
            is_frozen: false, 
            id: 0x0,
        }

    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_start_mirror_timer.wowm` line 12.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_start_mirror_timer0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_START_MIRROR_TIMER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_START_MIRROR_TIMER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(21 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_start_mirror_timer.wowm` line 12.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_start_mirror_timer0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_START_MIRROR_TIMER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_START_MIRROR_TIMER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(21 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_start_mirror_timer.wowm` line 12.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_start_mirror_timer0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_START_MIRROR_TIMER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_START_MIRROR_TIMER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(21 + HEADER_SIZE, RAW0.len());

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
    use crate::wrath::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 25] = [ 0x00, 0x17, 0xD9, 0x01, 0x01, 0x00, 0x00, 0x00, 0x60,
         0xEA, 0x00, 0x00, 0x60, 0xEA, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x00,
         0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_START_MIRROR_TIMER {
        SMSG_START_MIRROR_TIMER {
            timer: TimerType::Breath,
            time_remaining: 0xEA60,
            duration: 0xEA60,
            scale: 0xFFFFFFFF,
            is_frozen: false, 
            id: 0x0,
        }

    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_start_mirror_timer.wowm` line 12.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_start_mirror_timer0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_START_MIRROR_TIMER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_START_MIRROR_TIMER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(21 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_start_mirror_timer.wowm` line 12.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_start_mirror_timer0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_START_MIRROR_TIMER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_START_MIRROR_TIMER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(21 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_start_mirror_timer.wowm` line 12.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_start_mirror_timer0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_START_MIRROR_TIMER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_START_MIRROR_TIMER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(21 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

