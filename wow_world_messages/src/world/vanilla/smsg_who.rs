use std::io::{Read, Write};

use crate::vanilla::WhoPlayer;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/social/smsg_who.wowm:24`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/social/smsg_who.wowm#L24):
/// ```text
/// smsg SMSG_WHO = 0x0063 {
///     u32 listed_players;
///     u32 online_players;
///     WhoPlayer[listed_players] players;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_WHO {
    pub online_players: u32,
    pub players: Vec<WhoPlayer>,
}

impl crate::private::Sealed for SMSG_WHO {}
impl SMSG_WHO {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(8..=65535).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // listed_players: u32
        let listed_players = crate::util::read_u32_le(&mut r)?;

        // online_players: u32
        let online_players = crate::util::read_u32_le(&mut r)?;

        // players: WhoPlayer[listed_players]
        let players = {
            let mut players = Vec::with_capacity(listed_players as usize);

            let allocation_size = u64::from(listed_players) * 18;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..listed_players {
                players.push(WhoPlayer::read(&mut r)?);
            }
            players
        };

        Ok(Self {
            online_players,
            players,
        })
    }

}

impl crate::Message for SMSG_WHO {
    const OPCODE: u32 = 0x0063;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_WHO"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // listed_players: u32
        w.write_all(&(self.players.len() as u32).to_le_bytes())?;

        // online_players: u32
        w.write_all(&self.online_players.to_le_bytes())?;

        // players: WhoPlayer[listed_players]
        for i in self.players.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(99, "SMSG_WHO", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_WHO {}

impl SMSG_WHO {
    pub(crate) fn size(&self) -> usize {
        4 // listed_players: u32
        + 4 // online_players: u32
        + self.players.iter().fold(0, |acc, x| acc + x.size()) // players: WhoPlayer[listed_players]
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 91] = [ 0x00, 0x59, 0x63, 0x00, 0x02, 0x00, 0x00, 0x00, 0x02,
         0x00, 0x00, 0x00, 0x4E, 0x65, 0x72, 0x6F, 0x67, 0x75, 0x65, 0x00, 0x4D,
         0x79, 0x20, 0x47, 0x75, 0x69, 0x6C, 0x64, 0x20, 0x4E, 0x61, 0x6D, 0x65,
         0x00, 0x3C, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00,
         0x00, 0xEF, 0x05, 0x00, 0x00, 0x48, 0x75, 0x6D, 0x77, 0x61, 0x72, 0x6C,
         0x6F, 0x63, 0x6B, 0x00, 0x4D, 0x79, 0x20, 0x47, 0x75, 0x69, 0x6C, 0x64,
         0x20, 0x4E, 0x61, 0x6D, 0x65, 0x00, 0x3C, 0x00, 0x00, 0x00, 0x09, 0x00,
         0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x0C, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_WHO {
        SMSG_WHO {
            online_players: 0x2,
            players: vec![
                WhoPlayer {
                    name: String::from("Nerogue"),
                    guild: String::from("My Guild Name"),
                    level: Level::try_from(0x3C).unwrap(),
                    class: Class::Rogue,
                    race: Race::NightElf,
                    area: Area::StormwindCity,
                },
                WhoPlayer {
                    name: String::from("Humwarlock"),
                    guild: String::from("My Guild Name"),
                    level: Level::try_from(0x3C).unwrap(),
                    class: Class::Warlock,
                    race: Race::Human,
                    area: Area::ElwynnForest,
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/social/smsg_who.wowm` line 32.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_who0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_WHO(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_WHO, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/social/smsg_who.wowm` line 32.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_who0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_WHO(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_WHO, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/social/smsg_who.wowm` line 32.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_who0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_WHO(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_WHO, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

