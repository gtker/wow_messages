use std::io::{Read, Write};

use crate::Guid;
use crate::vanilla::PvpRank;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/pvp/msg_inspect_honor_stats_server.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/pvp/msg_inspect_honor_stats_server.wowm#L1):
/// ```text
/// smsg MSG_INSPECT_HONOR_STATS_Server = 0x02D6 {
///     Guid guid;
///     PvpRank highest_rank;
///     u32 today_honorable_and_dishonorable;
///     u16 yesterday_honorable;
///     u16 unknown1;
///     u16 last_week_honorable;
///     u16 unknown2;
///     u16 this_week_honorable;
///     u16 unknown3;
///     u32 lifetime_honorable;
///     u32 lifetime_dishonorable;
///     u32 yesterday_honor;
///     u32 last_week_honor;
///     u32 this_week_honor;
///     (u32)PvpRank last_week_standing;
///     u8 rank_progress_bar;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct MSG_INSPECT_HONOR_STATS_Server {
    pub guid: Guid,
    pub highest_rank: PvpRank,
    pub today_honorable_and_dishonorable: u32,
    pub yesterday_honorable: u16,
    /// vmangos: Unknown (deprecated, yesterday dishonourable?)
    pub unknown1: u16,
    pub last_week_honorable: u16,
    /// vmangos: Unknown (deprecated, last week dishonourable?)
    pub unknown2: u16,
    pub this_week_honorable: u16,
    /// vmangos: Unknown (deprecated, this week dishonourable?)
    pub unknown3: u16,
    pub lifetime_honorable: u32,
    pub lifetime_dishonorable: u32,
    pub yesterday_honor: u32,
    pub last_week_honor: u32,
    pub this_week_honor: u32,
    pub last_week_standing: PvpRank,
    pub rank_progress_bar: u8,
}

impl crate::private::Sealed for MSG_INSPECT_HONOR_STATS_Server {}
impl MSG_INSPECT_HONOR_STATS_Server {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 50 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // guid: Guid
        let guid = crate::util::read_guid(&mut r)?;

        // highest_rank: PvpRank
        let highest_rank = crate::util::read_u8_le(&mut r)?.try_into()?;

        // today_honorable_and_dishonorable: u32
        let today_honorable_and_dishonorable = crate::util::read_u32_le(&mut r)?;

        // yesterday_honorable: u16
        let yesterday_honorable = crate::util::read_u16_le(&mut r)?;

        // unknown1: u16
        let unknown1 = crate::util::read_u16_le(&mut r)?;

        // last_week_honorable: u16
        let last_week_honorable = crate::util::read_u16_le(&mut r)?;

        // unknown2: u16
        let unknown2 = crate::util::read_u16_le(&mut r)?;

        // this_week_honorable: u16
        let this_week_honorable = crate::util::read_u16_le(&mut r)?;

        // unknown3: u16
        let unknown3 = crate::util::read_u16_le(&mut r)?;

        // lifetime_honorable: u32
        let lifetime_honorable = crate::util::read_u32_le(&mut r)?;

        // lifetime_dishonorable: u32
        let lifetime_dishonorable = crate::util::read_u32_le(&mut r)?;

        // yesterday_honor: u32
        let yesterday_honor = crate::util::read_u32_le(&mut r)?;

        // last_week_honor: u32
        let last_week_honor = crate::util::read_u32_le(&mut r)?;

        // this_week_honor: u32
        let this_week_honor = crate::util::read_u32_le(&mut r)?;

        // last_week_standing: PvpRank
        let last_week_standing = (crate::util::read_u32_le(&mut r)? as u8).try_into()?;

        // rank_progress_bar: u8
        let rank_progress_bar = crate::util::read_u8_le(&mut r)?;

        Ok(Self {
            guid,
            highest_rank,
            today_honorable_and_dishonorable,
            yesterday_honorable,
            unknown1,
            last_week_honorable,
            unknown2,
            this_week_honorable,
            unknown3,
            lifetime_honorable,
            lifetime_dishonorable,
            yesterday_honor,
            last_week_honor,
            this_week_honor,
            last_week_standing,
            rank_progress_bar,
        })
    }

}

impl crate::Message for MSG_INSPECT_HONOR_STATS_Server {
    const OPCODE: u32 = 0x02d6;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "MSG_INSPECT_HONOR_STATS_Server"
    }

    fn size_without_header(&self) -> u32 {
        50
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // guid: Guid
        w.write_all(&self.guid.guid().to_le_bytes())?;

        // highest_rank: PvpRank
        w.write_all(&(self.highest_rank.as_int().to_le_bytes()))?;

        // today_honorable_and_dishonorable: u32
        w.write_all(&self.today_honorable_and_dishonorable.to_le_bytes())?;

        // yesterday_honorable: u16
        w.write_all(&self.yesterday_honorable.to_le_bytes())?;

        // unknown1: u16
        w.write_all(&self.unknown1.to_le_bytes())?;

        // last_week_honorable: u16
        w.write_all(&self.last_week_honorable.to_le_bytes())?;

        // unknown2: u16
        w.write_all(&self.unknown2.to_le_bytes())?;

        // this_week_honorable: u16
        w.write_all(&self.this_week_honorable.to_le_bytes())?;

        // unknown3: u16
        w.write_all(&self.unknown3.to_le_bytes())?;

        // lifetime_honorable: u32
        w.write_all(&self.lifetime_honorable.to_le_bytes())?;

        // lifetime_dishonorable: u32
        w.write_all(&self.lifetime_dishonorable.to_le_bytes())?;

        // yesterday_honor: u32
        w.write_all(&self.yesterday_honor.to_le_bytes())?;

        // last_week_honor: u32
        w.write_all(&self.last_week_honor.to_le_bytes())?;

        // this_week_honor: u32
        w.write_all(&self.this_week_honor.to_le_bytes())?;

        // last_week_standing: PvpRank
        w.write_all(&u32::from(self.last_week_standing.as_int()).to_le_bytes())?;

        // rank_progress_bar: u8
        w.write_all(&self.rank_progress_bar.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(726, "MSG_INSPECT_HONOR_STATS_Server", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for MSG_INSPECT_HONOR_STATS_Server {}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 54] = [ 0x00, 0x34, 0xD6, 0x02, 0x05, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x0D, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> MSG_INSPECT_HONOR_STATS_Server {
        MSG_INSPECT_HONOR_STATS_Server {
            guid: Guid::new(0x5),
            highest_rank: PvpRank::NoRank,
            today_honorable_and_dishonorable: 0x2,
            yesterday_honorable: 0x0,
            unknown1: 0x0,
            last_week_honorable: 0x0,
            unknown2: 0x0,
            this_week_honorable: 0x2,
            unknown3: 0x0,
            lifetime_honorable: 0x2,
            lifetime_dishonorable: 0x0,
            yesterday_honor: 0x0,
            last_week_honor: 0x0,
            this_week_honor: 0x10D,
            last_week_standing: PvpRank::NoRank,
            rank_progress_bar: 0x0,
        }

    }

    // Generated from `wow_message_parser/wowm/world/pvp/msg_inspect_honor_stats_server.wowm` line 36.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_inspect_honor_stats_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_INSPECT_HONOR_STATS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_INSPECT_HONOR_STATS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(50 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pvp/msg_inspect_honor_stats_server.wowm` line 36.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_inspect_honor_stats_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_INSPECT_HONOR_STATS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_INSPECT_HONOR_STATS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(50 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pvp/msg_inspect_honor_stats_server.wowm` line 36.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_inspect_honor_stats_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_INSPECT_HONOR_STATS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_INSPECT_HONOR_STATS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(50 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

