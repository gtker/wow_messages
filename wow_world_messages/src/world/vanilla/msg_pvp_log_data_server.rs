use std::io::{Read, Write};

use crate::vanilla::{
    BattlegroundEndStatus, BattlegroundPlayer, BattlegroundWinner,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/pvp/msg_pvp_log_data_server.wowm:32`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/pvp/msg_pvp_log_data_server.wowm#L32):
/// ```text
/// smsg MSG_PVP_LOG_DATA_Server = 0x02E0 {
///     BattlegroundEndStatus status;
///     if (status == ENDED) {
///         BattlegroundWinner winner;
///     }
///     u32 amount_of_players;
///     BattlegroundPlayer[amount_of_players] players;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct MSG_PVP_LOG_DATA_Server {
    pub status: MSG_PVP_LOG_DATA_Server_BattlegroundEndStatus,
    pub players: Vec<BattlegroundPlayer>,
}

impl crate::private::Sealed for MSG_PVP_LOG_DATA_Server {}
impl MSG_PVP_LOG_DATA_Server {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(5..=65535).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // status: BattlegroundEndStatus
        let status = crate::util::read_u8_le(&mut r)?.try_into()?;

        let status_if = match status {
            BattlegroundEndStatus::NotEnded => MSG_PVP_LOG_DATA_Server_BattlegroundEndStatus::NotEnded,
            BattlegroundEndStatus::Ended => {
                // winner: BattlegroundWinner
                let winner = crate::util::read_u8_le(&mut r)?.try_into()?;

                MSG_PVP_LOG_DATA_Server_BattlegroundEndStatus::Ended {
                    winner,
                }
            }
        };

        // amount_of_players: u32
        let amount_of_players = crate::util::read_u32_le(&mut r)?;

        // players: BattlegroundPlayer[amount_of_players]
        let players = {
            let mut players = Vec::with_capacity(amount_of_players as usize);

            let allocation_size = u64::from(amount_of_players) * 32;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_players {
                players.push(BattlegroundPlayer::read(&mut r)?);
            }
            players
        };

        Ok(Self {
            status: status_if,
            players,
        })
    }

}

impl crate::Message for MSG_PVP_LOG_DATA_Server {
    const OPCODE: u32 = 0x02e0;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "MSG_PVP_LOG_DATA_Server"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // status: BattlegroundEndStatus
        w.write_all(&(self.status.as_int().to_le_bytes()))?;

        match &self.status {
            MSG_PVP_LOG_DATA_Server_BattlegroundEndStatus::Ended {
                winner,
            } => {
                // winner: BattlegroundWinner
                w.write_all(&(winner.as_int().to_le_bytes()))?;

            }
            _ => {}
        }

        // amount_of_players: u32
        w.write_all(&(self.players.len() as u32).to_le_bytes())?;

        // players: BattlegroundPlayer[amount_of_players]
        for i in self.players.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(736, "MSG_PVP_LOG_DATA_Server", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for MSG_PVP_LOG_DATA_Server {}

impl MSG_PVP_LOG_DATA_Server {
    pub(crate) fn size(&self) -> usize {
        self.status.size() // status: MSG_PVP_LOG_DATA_Server_BattlegroundEndStatus
        + 4 // amount_of_players: u32
        + self.players.iter().fold(0, |acc, x| acc + x.size()) // players: BattlegroundPlayer[amount_of_players]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MSG_PVP_LOG_DATA_Server_BattlegroundEndStatus {
    NotEnded,
    Ended {
        winner: BattlegroundWinner,
    },
}

impl Default for MSG_PVP_LOG_DATA_Server_BattlegroundEndStatus {
    fn default() -> Self {
        // First enumerator without any fields
        Self::NotEnded
    }
}

impl MSG_PVP_LOG_DATA_Server_BattlegroundEndStatus {
    pub(crate) const fn as_int(&self) -> u8 {
        match self {
            Self::NotEnded => 0,
            Self::Ended { .. } => 1,
        }
    }

}

impl std::fmt::Display for MSG_PVP_LOG_DATA_Server_BattlegroundEndStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotEnded => f.write_str("NotEnded"),
            Self::Ended{ .. } => f.write_str("Ended"),
        }
    }
}

impl MSG_PVP_LOG_DATA_Server_BattlegroundEndStatus {
    pub(crate) const fn size(&self) -> usize {
        match self {
            Self::Ended {
                ..
            } => {
                1
                + 1 // winner: BattlegroundWinner
            }
            _ => 1,
        }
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
    const RAW0: [u8; 89] = [ 0x00, 0x57, 0xE0, 0x02, 0x00, 0x02, 0x00, 0x00, 0x00,
         0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x30, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> MSG_PVP_LOG_DATA_Server {
        MSG_PVP_LOG_DATA_Server {
            status: MSG_PVP_LOG_DATA_Server_BattlegroundEndStatus::NotEnded,
            players: vec![
                BattlegroundPlayer {
                    player: Guid::new(0x5),
                    rank: PvpRank::NoRank,
                    killing_blows: 0x0,
                    honorable_kills: 0x0,
                    deaths: 0x0,
                    bonus_honor: 0x30,
                    fields: vec![ 0x01, 0x00, ],
                },
                BattlegroundPlayer {
                    player: Guid::new(0x9),
                    rank: PvpRank::NoRank,
                    killing_blows: 0x0,
                    honorable_kills: 0x0,
                    deaths: 0x0,
                    bonus_honor: 0x0,
                    fields: vec![ 0x00, 0x00, ],
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/pvp/msg_pvp_log_data_server.wowm` line 46.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_pvp_log_data_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_PVP_LOG_DATA(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_PVP_LOG_DATA, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pvp/msg_pvp_log_data_server.wowm` line 46.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_pvp_log_data_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_PVP_LOG_DATA(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_PVP_LOG_DATA, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pvp/msg_pvp_log_data_server.wowm` line 46.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_pvp_log_data_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_PVP_LOG_DATA(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_PVP_LOG_DATA, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

