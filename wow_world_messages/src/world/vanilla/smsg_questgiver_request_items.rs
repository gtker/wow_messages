use std::io::{Read, Write};

use crate::Guid;
use crate::shared::gold_vanilla_tbc_wrath::Gold;
use crate::vanilla::{
    QuestCompletable, QuestItemRequirement,
};

/// mangoszero/vmangos: Quests that don't require items use the `RequestItemsText` field to store the text that is shown when you talk to the quest giver while the quest is incomplete. Therefore the text should not be shown for them when the quest is complete. For quests that do require items, it is self explanatory.
/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/quest/smsg_questgiver_request_item.wowm:17`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/quest/smsg_questgiver_request_item.wowm#L17):
/// ```text
/// smsg SMSG_QUESTGIVER_REQUEST_ITEMS = 0x018B {
///     Guid npc;
///     u32 quest_id;
///     CString title;
///     CString request_items_text;
///     u32 emote_delay;
///     u32 emote;
///     Bool32 auto_finish;
///     Gold required_money;
///     u32 amount_of_required_items;
///     QuestItemRequirement[amount_of_required_items] required_items;
///     u32 unknown1;
///     QuestCompletable completable;
///     u32 flags2;
///     u32 flags3;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_QUESTGIVER_REQUEST_ITEMS {
    pub npc: Guid,
    pub quest_id: u32,
    pub title: String,
    pub request_items_text: String,
    pub emote_delay: u32,
    pub emote: u32,
    pub auto_finish: bool,
    pub required_money: Gold,
    pub required_items: Vec<QuestItemRequirement>,
    /// cmangos/vmangos/mangoszero: All emulators set to 0x02
    pub unknown1: u32,
    pub completable: QuestCompletable,
    /// cmangos/vmangos/mangoszero: set to 0x04
    pub flags2: u32,
    /// cmangos/vmangos/mangoszero: set to 0x08
    pub flags3: u32,
}

impl crate::private::Sealed for SMSG_QUESTGIVER_REQUEST_ITEMS {}
impl SMSG_QUESTGIVER_REQUEST_ITEMS {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(50..=65535).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // npc: Guid
        let npc = crate::util::read_guid(&mut r)?;

        // quest_id: u32
        let quest_id = crate::util::read_u32_le(&mut r)?;

        // title: CString
        let title = {
            let title = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(title)?
        };

        // request_items_text: CString
        let request_items_text = {
            let request_items_text = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(request_items_text)?
        };

        // emote_delay: u32
        let emote_delay = crate::util::read_u32_le(&mut r)?;

        // emote: u32
        let emote = crate::util::read_u32_le(&mut r)?;

        // auto_finish: Bool32
        let auto_finish = crate::util::read_bool_u32(&mut r)?;

        // required_money: Gold
        let required_money = Gold::new(crate::util::read_u32_le(&mut r)?);

        // amount_of_required_items: u32
        let amount_of_required_items = crate::util::read_u32_le(&mut r)?;

        // required_items: QuestItemRequirement[amount_of_required_items]
        let required_items = {
            let mut required_items = Vec::with_capacity(amount_of_required_items as usize);

            let allocation_size = u64::from(amount_of_required_items) * 12;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_required_items {
                required_items.push(QuestItemRequirement::read(&mut r)?);
            }
            required_items
        };

        // unknown1: u32
        let unknown1 = crate::util::read_u32_le(&mut r)?;

        // completable: QuestCompletable
        let completable = crate::util::read_u32_le(&mut r)?.try_into()?;

        // flags2: u32
        let flags2 = crate::util::read_u32_le(&mut r)?;

        // flags3: u32
        let flags3 = crate::util::read_u32_le(&mut r)?;

        Ok(Self {
            npc,
            quest_id,
            title,
            request_items_text,
            emote_delay,
            emote,
            auto_finish,
            required_money,
            required_items,
            unknown1,
            completable,
            flags2,
            flags3,
        })
    }

}

impl crate::Message for SMSG_QUESTGIVER_REQUEST_ITEMS {
    const OPCODE: u32 = 0x018b;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_QUESTGIVER_REQUEST_ITEMS"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // npc: Guid
        w.write_all(&self.npc.guid().to_le_bytes())?;

        // quest_id: u32
        w.write_all(&self.quest_id.to_le_bytes())?;

        // title: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.title.as_bytes().iter().next_back(), Some(&0_u8), "String `title` must not be null-terminated.");
        w.write_all(self.title.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // request_items_text: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.request_items_text.as_bytes().iter().next_back(), Some(&0_u8), "String `request_items_text` must not be null-terminated.");
        w.write_all(self.request_items_text.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // emote_delay: u32
        w.write_all(&self.emote_delay.to_le_bytes())?;

        // emote: u32
        w.write_all(&self.emote.to_le_bytes())?;

        // auto_finish: Bool32
        w.write_all(u32::from(self.auto_finish).to_le_bytes().as_slice())?;

        // required_money: Gold
        w.write_all((self.required_money.as_int()).to_le_bytes().as_slice())?;

        // amount_of_required_items: u32
        w.write_all(&(self.required_items.len() as u32).to_le_bytes())?;

        // required_items: QuestItemRequirement[amount_of_required_items]
        for i in self.required_items.iter() {
            i.write_into_vec(&mut w)?;
        }

        // unknown1: u32
        w.write_all(&self.unknown1.to_le_bytes())?;

        // completable: QuestCompletable
        w.write_all(&(self.completable.as_int().to_le_bytes()))?;

        // flags2: u32
        w.write_all(&self.flags2.to_le_bytes())?;

        // flags3: u32
        w.write_all(&self.flags3.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(395, "SMSG_QUESTGIVER_REQUEST_ITEMS", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_QUESTGIVER_REQUEST_ITEMS {}

impl SMSG_QUESTGIVER_REQUEST_ITEMS {
    pub(crate) fn size(&self) -> usize {
        8 // npc: Guid
        + 4 // quest_id: u32
        + self.title.len() + 1 // title: CString
        + self.request_items_text.len() + 1 // request_items_text: CString
        + 4 // emote_delay: u32
        + 4 // emote: u32
        + 4 // auto_finish: Bool32
        + 4 // required_money: Gold
        + 4 // amount_of_required_items: u32
        + self.required_items.len() * 12 // required_items: QuestItemRequirement[amount_of_required_items]
        + 4 // unknown1: u32
        + 4 // completable: QuestCompletable
        + 4 // flags2: u32
        + 4 // flags3: u32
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
    const RAW0: [u8; 135] = [ 0x00, 0x85, 0x8B, 0x01, 0x94, 0x39, 0x00, 0xF7, 0x3B,
         0x00, 0x30, 0xF1, 0xB4, 0x20, 0x00, 0x00, 0x46, 0x69, 0x67, 0x68, 0x74,
         0x20, 0x66, 0x6F, 0x72, 0x20, 0x57, 0x61, 0x72, 0x73, 0x6F, 0x6E, 0x67,
         0x20, 0x47, 0x75, 0x6C, 0x63, 0x68, 0x00, 0x59, 0x6F, 0x75, 0x27, 0x76,
         0x65, 0x20, 0x63, 0x6F, 0x6D, 0x65, 0x20, 0x62, 0x61, 0x63, 0x6B, 0x20,
         0x77, 0x69, 0x74, 0x68, 0x20, 0x6E, 0x65, 0x77, 0x73, 0x20, 0x66, 0x72,
         0x6F, 0x6D, 0x20, 0x74, 0x68, 0x65, 0x20, 0x66, 0x72, 0x6F, 0x6E, 0x74,
         0x2C, 0x20, 0x24, 0x4E, 0x3F, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
         0x00, 0x00, 0x4E, 0x50, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0xFB, 0x4E,
         0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x04, 0x00,
         0x00, 0x00, 0x08, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_QUESTGIVER_REQUEST_ITEMS {
        SMSG_QUESTGIVER_REQUEST_ITEMS {
            npc: Guid::new(0xF130003BF7003994),
            quest_id: 0x20B4,
            title: String::from("Fight for Warsong Gulch"),
            request_items_text: String::from("You've come back with news from the front, $N?"),
            emote_delay: 0x0,
            emote: 0x1,
            auto_finish: false, 
            required_money: Gold::try_from(0x0).unwrap(),
            required_items: vec![
                QuestItemRequirement {
                    item: 0x504E,
                    item_count: 0x3,
                    item_display_id: 0x4EFB,
                },
            ],
            unknown1: 0x2,
            completable: QuestCompletable::Completeable,
            flags2: 0x4,
            flags3: 0x8,
        }

    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_request_item.wowm` line 89.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_questgiver_request_items0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_REQUEST_ITEMS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_REQUEST_ITEMS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_request_item.wowm` line 89.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_questgiver_request_items0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_REQUEST_ITEMS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_REQUEST_ITEMS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_request_item.wowm` line 89.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_questgiver_request_items0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_REQUEST_ITEMS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_REQUEST_ITEMS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

