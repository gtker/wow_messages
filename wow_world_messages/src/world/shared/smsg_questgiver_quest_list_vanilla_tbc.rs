use std::io::{Read, Write};

use crate::Guid;
use crate::shared::quest_item_vanilla_tbc::QuestItem;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/quest/smsg_questgiver_quest_list.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/quest/smsg_questgiver_quest_list.wowm#L1):
/// ```text
/// smsg SMSG_QUESTGIVER_QUEST_LIST = 0x0185 {
///     Guid npc;
///     CString title;
///     u32 emote_delay;
///     u32 emote;
///     u8 amount_of_entries;
///     QuestItem[amount_of_entries] quest_items;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_QUESTGIVER_QUEST_LIST {
    pub npc: Guid,
    pub title: String,
    /// mangoszero: player emote
    pub emote_delay: u32,
    /// mangoszero: NPC emote
    pub emote: u32,
    pub quest_items: Vec<QuestItem>,
}

impl crate::private::Sealed for SMSG_QUESTGIVER_QUEST_LIST {}
impl SMSG_QUESTGIVER_QUEST_LIST {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(18..=1055761).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // npc: Guid
        let npc = crate::util::read_guid(&mut r)?;

        // title: CString
        let title = {
            let title = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(title)?
        };

        // emote_delay: u32
        let emote_delay = crate::util::read_u32_le(&mut r)?;

        // emote: u32
        let emote = crate::util::read_u32_le(&mut r)?;

        // amount_of_entries: u8
        let amount_of_entries = crate::util::read_u8_le(&mut r)?;

        // quest_items: QuestItem[amount_of_entries]
        let quest_items = {
            let mut quest_items = Vec::with_capacity(amount_of_entries as usize);
            for _ in 0..amount_of_entries {
                quest_items.push(QuestItem::read(&mut r)?);
            }
            quest_items
        };

        Ok(Self {
            npc,
            title,
            emote_delay,
            emote,
            quest_items,
        })
    }

}

impl crate::Message for SMSG_QUESTGIVER_QUEST_LIST {
    const OPCODE: u32 = 0x0185;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_QUESTGIVER_QUEST_LIST"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // npc: Guid
        w.write_all(&self.npc.guid().to_le_bytes())?;

        // title: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.title.as_bytes().iter().next_back(), Some(&0_u8), "String `title` must not be null-terminated.");
        w.write_all(self.title.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // emote_delay: u32
        w.write_all(&self.emote_delay.to_le_bytes())?;

        // emote: u32
        w.write_all(&self.emote.to_le_bytes())?;

        // amount_of_entries: u8
        w.write_all(&(self.quest_items.len() as u8).to_le_bytes())?;

        // quest_items: QuestItem[amount_of_entries]
        for i in self.quest_items.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(389, "SMSG_QUESTGIVER_QUEST_LIST", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_QUESTGIVER_QUEST_LIST {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_QUESTGIVER_QUEST_LIST {}

impl SMSG_QUESTGIVER_QUEST_LIST {
    pub(crate) fn size(&self) -> usize {
        8 // npc: Guid
        + self.title.len() + 1 // title: CString
        + 4 // emote_delay: u32
        + 4 // emote: u32
        + 1 // amount_of_entries: u8
        + self.quest_items.iter().fold(0, |acc, x| acc + x.size()) // quest_items: QuestItem[amount_of_entries]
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
    const RAW0: [u8; 157] = [ 0x00, 0x9B, 0x85, 0x01, 0xDD, 0x11, 0x00, 0xD9, 0x23,
         0x00, 0x30, 0xF1, 0x53, 0x74, 0x61, 0x6E, 0x64, 0x20, 0x61, 0x74, 0x20,
         0x61, 0x74, 0x74, 0x65, 0x6E, 0x74, 0x69, 0x6F, 0x6E, 0x2C, 0x20, 0x73,
         0x6F, 0x6C, 0x64, 0x69, 0x65, 0x72, 0x21, 0x24, 0x42, 0x24, 0x42, 0x57,
         0x49, 0x4E, 0x4B, 0x59, 0x21, 0x20, 0x53, 0x4F, 0x55, 0x4E, 0x44, 0x20,
         0x4F, 0x46, 0x46, 0x21, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00,
         0x00, 0x03, 0xEF, 0x0E, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x34, 0x00,
         0x00, 0x00, 0x45, 0x78, 0x74, 0x69, 0x6E, 0x67, 0x75, 0x69, 0x73, 0x68,
         0x20, 0x74, 0x68, 0x65, 0x20, 0x46, 0x69, 0x72, 0x65, 0x67, 0x75, 0x74,
         0x00, 0xBB, 0x10, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x38, 0x00, 0x00,
         0x00, 0x46, 0x49, 0x46, 0x54, 0x59, 0x21, 0x20, 0x59, 0x45, 0x50, 0x21,
         0x00, 0xBE, 0x10, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x38, 0x00, 0x00,
         0x00, 0x54, 0x68, 0x65, 0x20, 0x47, 0x6F, 0x6F, 0x64, 0x20, 0x53, 0x74,
         0x75, 0x66, 0x66, 0x00, ];

    pub(crate) fn expected0() -> SMSG_QUESTGIVER_QUEST_LIST {
        SMSG_QUESTGIVER_QUEST_LIST {
            npc: Guid::new(0xF1300023D90011DD),
            title: String::from("Stand at attention, soldier!$B$BWINKY! SOUND OFF!"),
            emote_delay: 0x0,
            emote: 0x5,
            quest_items: vec![
                QuestItem {
                    quest_id: 0xEEF,
                    quest_icon: 0x5,
                    level: Level::try_from(0x34).unwrap(),
                    title: String::from("Extinguish the Firegut"),
                },
                QuestItem {
                    quest_id: 0x10BB,
                    quest_icon: 0x5,
                    level: Level::try_from(0x38).unwrap(),
                    title: String::from("FIFTY! YEP!"),
                },
                QuestItem {
                    quest_id: 0x10BE,
                    quest_icon: 0x5,
                    level: Level::try_from(0x38).unwrap(),
                    title: String::from("The Good Stuff"),
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_list.wowm` line 31.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_questgiver_quest_list0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_QUEST_LIST(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_QUEST_LIST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_list.wowm` line 31.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_questgiver_quest_list0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_QUEST_LIST(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_QUEST_LIST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_list.wowm` line 31.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_questgiver_quest_list0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_QUEST_LIST(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_QUEST_LIST, got {opcode:#?}"),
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
    const RAW0: [u8; 157] = [ 0x00, 0x9B, 0x85, 0x01, 0xDD, 0x11, 0x00, 0xD9, 0x23,
         0x00, 0x30, 0xF1, 0x53, 0x74, 0x61, 0x6E, 0x64, 0x20, 0x61, 0x74, 0x20,
         0x61, 0x74, 0x74, 0x65, 0x6E, 0x74, 0x69, 0x6F, 0x6E, 0x2C, 0x20, 0x73,
         0x6F, 0x6C, 0x64, 0x69, 0x65, 0x72, 0x21, 0x24, 0x42, 0x24, 0x42, 0x57,
         0x49, 0x4E, 0x4B, 0x59, 0x21, 0x20, 0x53, 0x4F, 0x55, 0x4E, 0x44, 0x20,
         0x4F, 0x46, 0x46, 0x21, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00,
         0x00, 0x03, 0xEF, 0x0E, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x34, 0x00,
         0x00, 0x00, 0x45, 0x78, 0x74, 0x69, 0x6E, 0x67, 0x75, 0x69, 0x73, 0x68,
         0x20, 0x74, 0x68, 0x65, 0x20, 0x46, 0x69, 0x72, 0x65, 0x67, 0x75, 0x74,
         0x00, 0xBB, 0x10, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x38, 0x00, 0x00,
         0x00, 0x46, 0x49, 0x46, 0x54, 0x59, 0x21, 0x20, 0x59, 0x45, 0x50, 0x21,
         0x00, 0xBE, 0x10, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x38, 0x00, 0x00,
         0x00, 0x54, 0x68, 0x65, 0x20, 0x47, 0x6F, 0x6F, 0x64, 0x20, 0x53, 0x74,
         0x75, 0x66, 0x66, 0x00, ];

    pub(crate) fn expected0() -> SMSG_QUESTGIVER_QUEST_LIST {
        SMSG_QUESTGIVER_QUEST_LIST {
            npc: Guid::new(0xF1300023D90011DD),
            title: String::from("Stand at attention, soldier!$B$BWINKY! SOUND OFF!"),
            emote_delay: 0x0,
            emote: 0x5,
            quest_items: vec![
                QuestItem {
                    quest_id: 0xEEF,
                    quest_icon: 0x5,
                    level: Level::try_from(0x34).unwrap(),
                    title: String::from("Extinguish the Firegut"),
                },
                QuestItem {
                    quest_id: 0x10BB,
                    quest_icon: 0x5,
                    level: Level::try_from(0x38).unwrap(),
                    title: String::from("FIFTY! YEP!"),
                },
                QuestItem {
                    quest_id: 0x10BE,
                    quest_icon: 0x5,
                    level: Level::try_from(0x38).unwrap(),
                    title: String::from("The Good Stuff"),
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_list.wowm` line 31.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_questgiver_quest_list0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_QUEST_LIST(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_QUEST_LIST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_list.wowm` line 31.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_questgiver_quest_list0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_QUEST_LIST(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_QUEST_LIST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_list.wowm` line 31.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_questgiver_quest_list0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_QUEST_LIST(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_QUEST_LIST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

