use std::io::{Read, Write};

use crate::shared::battleground_player_position_vanilla_tbc_wrath::BattlegroundPlayerPosition;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm:13`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm#L13):
/// ```text
/// smsg MSG_BATTLEGROUND_PLAYER_POSITIONS_Server = 0x02E9 {
///     u32 amount_of_teammates;
///     BattlegroundPlayerPosition[amount_of_teammates] teammates;
///     u8 amount_of_carriers;
///     BattlegroundPlayerPosition[amount_of_carriers] carriers;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {
    pub teammates: Vec<BattlegroundPlayerPosition>,
    pub carriers: Vec<BattlegroundPlayerPosition>,
}

impl crate::private::Sealed for MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {}
impl MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(5..=16777215).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // amount_of_teammates: u32
        let amount_of_teammates = crate::util::read_u32_le(&mut r)?;

        // teammates: BattlegroundPlayerPosition[amount_of_teammates]
        let teammates = {
            let mut teammates = Vec::with_capacity(amount_of_teammates as usize);

            let allocation_size = u64::from(amount_of_teammates) * 16;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE_WRATH {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_teammates {
                teammates.push(BattlegroundPlayerPosition::read(&mut r)?);
            }
            teammates
        };

        // amount_of_carriers: u8
        let amount_of_carriers = crate::util::read_u8_le(&mut r)?;

        // carriers: BattlegroundPlayerPosition[amount_of_carriers]
        let carriers = {
            let mut carriers = Vec::with_capacity(amount_of_carriers as usize);
            for _ in 0..amount_of_carriers {
                carriers.push(BattlegroundPlayerPosition::read(&mut r)?);
            }
            carriers
        };

        Ok(Self {
            teammates,
            carriers,
        })
    }

}

impl crate::Message for MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {
    const OPCODE: u32 = 0x02e9;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "MSG_BATTLEGROUND_PLAYER_POSITIONS_Server"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // amount_of_teammates: u32
        w.write_all(&(self.teammates.len() as u32).to_le_bytes())?;

        // teammates: BattlegroundPlayerPosition[amount_of_teammates]
        for i in self.teammates.iter() {
            i.write_into_vec(&mut w)?;
        }

        // amount_of_carriers: u8
        w.write_all(&(self.carriers.len() as u8).to_le_bytes())?;

        // carriers: BattlegroundPlayerPosition[amount_of_carriers]
        for i in self.carriers.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(745, "MSG_BATTLEGROUND_PLAYER_POSITIONS_Server", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {}

impl MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {
    pub(crate) fn size(&self) -> usize {
        4 // amount_of_teammates: u32
        + self.teammates.len() * 16 // teammates: BattlegroundPlayerPosition[amount_of_teammates]
        + 1 // amount_of_carriers: u8
        + self.carriers.len() * 16 // carriers: BattlegroundPlayerPosition[amount_of_carriers]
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
    const RAW0: [u8; 9] = [ 0x00, 0x07, 0xE9, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {
        MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {
            teammates: vec![ ],
            carriers: vec![ ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm` line 30.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_battleground_player_positions_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_BATTLEGROUND_PLAYER_POSITIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_BATTLEGROUND_PLAYER_POSITIONS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm` line 30.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_battleground_player_positions_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_BATTLEGROUND_PLAYER_POSITIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_BATTLEGROUND_PLAYER_POSITIONS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm` line 30.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_battleground_player_positions_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_BATTLEGROUND_PLAYER_POSITIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_BATTLEGROUND_PLAYER_POSITIONS, got {opcode:#?}"),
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
    const RAW0: [u8; 9] = [ 0x00, 0x07, 0xE9, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {
        MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {
            teammates: vec![ ],
            carriers: vec![ ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm` line 30.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_battleground_player_positions_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_BATTLEGROUND_PLAYER_POSITIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_BATTLEGROUND_PLAYER_POSITIONS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm` line 30.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_battleground_player_positions_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_BATTLEGROUND_PLAYER_POSITIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_BATTLEGROUND_PLAYER_POSITIONS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm` line 30.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_battleground_player_positions_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_BATTLEGROUND_PLAYER_POSITIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_BATTLEGROUND_PLAYER_POSITIONS, got {opcode:#?}"),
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
    const RAW0: [u8; 9] = [ 0x00, 0x07, 0xE9, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {
        MSG_BATTLEGROUND_PLAYER_POSITIONS_Server {
            teammates: vec![ ],
            carriers: vec![ ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm` line 30.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_battleground_player_positions_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_BATTLEGROUND_PLAYER_POSITIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_BATTLEGROUND_PLAYER_POSITIONS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm` line 30.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_battleground_player_positions_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_BATTLEGROUND_PLAYER_POSITIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_BATTLEGROUND_PLAYER_POSITIONS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm` line 30.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_battleground_player_positions_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_BATTLEGROUND_PLAYER_POSITIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_BATTLEGROUND_PLAYER_POSITIONS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

