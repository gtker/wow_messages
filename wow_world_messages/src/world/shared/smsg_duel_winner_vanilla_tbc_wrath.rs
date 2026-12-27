use std::io::{Read, Write};

use wow_world_base::shared::duel_winner_reason_vanilla_tbc_wrath::DuelWinnerReason;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/duel/smsg_duel_winner.wowm:8`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/duel/smsg_duel_winner.wowm#L8):
/// ```text
/// smsg SMSG_DUEL_WINNER = 0x016B {
///     DuelWinnerReason reason;
///     CString opponent_name;
///     CString initiator_name;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_DUEL_WINNER {
    pub reason: DuelWinnerReason,
    pub opponent_name: String,
    pub initiator_name: String,
}

impl crate::private::Sealed for SMSG_DUEL_WINNER {}
impl SMSG_DUEL_WINNER {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(3..=8193).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // reason: DuelWinnerReason
        let reason = crate::util::read_u8_le(&mut r)?.try_into()?;

        // opponent_name: CString
        let opponent_name = {
            let opponent_name = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(opponent_name)?
        };

        // initiator_name: CString
        let initiator_name = {
            let initiator_name = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(initiator_name)?
        };

        Ok(Self {
            reason,
            opponent_name,
            initiator_name,
        })
    }

}

impl crate::Message for SMSG_DUEL_WINNER {
    const OPCODE: u32 = 0x016b;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_DUEL_WINNER"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // reason: DuelWinnerReason
        w.write_all(&(self.reason.as_int().to_le_bytes()))?;

        // opponent_name: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.opponent_name.as_bytes().iter().next_back(), Some(&0_u8), "String `opponent_name` must not be null-terminated.");
        w.write_all(self.opponent_name.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // initiator_name: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.initiator_name.as_bytes().iter().next_back(), Some(&0_u8), "String `initiator_name` must not be null-terminated.");
        w.write_all(self.initiator_name.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(363, "SMSG_DUEL_WINNER", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_DUEL_WINNER {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_DUEL_WINNER {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_DUEL_WINNER {}

impl SMSG_DUEL_WINNER {
    pub(crate) fn size(&self) -> usize {
        1 // reason: DuelWinnerReason
        + self.opponent_name.len() + 1 // opponent_name: CString
        + self.initiator_name.len() + 1 // initiator_name: CString
    }
}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 24] = [ 0x00, 0x16, 0x6B, 0x01, 0x00, 0x48, 0x75, 0x6D, 0x6D,
         0x61, 0x67, 0x65, 0x00, 0x48, 0x75, 0x6D, 0x77, 0x61, 0x72, 0x6C, 0x6F,
         0x63, 0x6B, 0x00, ];

    pub(crate) fn expected0() -> SMSG_DUEL_WINNER {
        SMSG_DUEL_WINNER {
            reason: DuelWinnerReason::Won,
            opponent_name: String::from("Hummage"),
            initiator_name: String::from("Humwarlock"),
        }

    }

    // Generated from `wow_message_parser/wowm/world/duel/smsg_duel_winner.wowm` line 16.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_duel_winner0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_DUEL_WINNER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_DUEL_WINNER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/duel/smsg_duel_winner.wowm` line 16.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_duel_winner0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_DUEL_WINNER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_DUEL_WINNER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/duel/smsg_duel_winner.wowm` line 16.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_duel_winner0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_DUEL_WINNER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_DUEL_WINNER, got {opcode:#?}"),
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
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 24] = [ 0x00, 0x16, 0x6B, 0x01, 0x00, 0x48, 0x75, 0x6D, 0x6D,
         0x61, 0x67, 0x65, 0x00, 0x48, 0x75, 0x6D, 0x77, 0x61, 0x72, 0x6C, 0x6F,
         0x63, 0x6B, 0x00, ];

    pub(crate) fn expected0() -> SMSG_DUEL_WINNER {
        SMSG_DUEL_WINNER {
            reason: DuelWinnerReason::Won,
            opponent_name: String::from("Hummage"),
            initiator_name: String::from("Humwarlock"),
        }

    }

    // Generated from `wow_message_parser/wowm/world/duel/smsg_duel_winner.wowm` line 16.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_duel_winner0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_DUEL_WINNER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_DUEL_WINNER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/duel/smsg_duel_winner.wowm` line 16.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_duel_winner0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_DUEL_WINNER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_DUEL_WINNER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/duel/smsg_duel_winner.wowm` line 16.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_duel_winner0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_DUEL_WINNER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_DUEL_WINNER, got {opcode:#?}"),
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
    use crate::wrath::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 24] = [ 0x00, 0x16, 0x6B, 0x01, 0x00, 0x48, 0x75, 0x6D, 0x6D,
         0x61, 0x67, 0x65, 0x00, 0x48, 0x75, 0x6D, 0x77, 0x61, 0x72, 0x6C, 0x6F,
         0x63, 0x6B, 0x00, ];

    pub(crate) fn expected0() -> SMSG_DUEL_WINNER {
        SMSG_DUEL_WINNER {
            reason: DuelWinnerReason::Won,
            opponent_name: String::from("Hummage"),
            initiator_name: String::from("Humwarlock"),
        }

    }

    // Generated from `wow_message_parser/wowm/world/duel/smsg_duel_winner.wowm` line 16.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_duel_winner0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_DUEL_WINNER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_DUEL_WINNER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/duel/smsg_duel_winner.wowm` line 16.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_duel_winner0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_DUEL_WINNER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_DUEL_WINNER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/duel/smsg_duel_winner.wowm` line 16.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_duel_winner0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_DUEL_WINNER(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_DUEL_WINNER, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

