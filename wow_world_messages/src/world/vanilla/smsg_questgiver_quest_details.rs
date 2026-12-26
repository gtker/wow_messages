use std::io::{Read, Write};

use crate::Guid;
use crate::shared::gold_vanilla_tbc_wrath::Gold;
use crate::vanilla::{
    QuestDetailsEmote, QuestGiverReward,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/quest/smsg_questgiver_quest_details.wowm:16`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/quest/smsg_questgiver_quest_details.wowm#L16):
/// ```text
/// smsg SMSG_QUESTGIVER_QUEST_DETAILS = 0x0188 {
///     Guid guid;
///     u32 quest_id;
///     CString title;
///     CString details;
///     CString objectives;
///     Bool32 auto_finish;
///     u32 amount_of_choice_item_rewards;
///     QuestGiverReward[amount_of_choice_item_rewards] choice_item_rewards;
///     u32 amount_of_item_rewards;
///     QuestGiverReward[amount_of_item_rewards] item_rewards;
///     Gold money_reward;
///     Spell reward_spell;
///     u32 amount_of_emotes;
///     QuestDetailsEmote[amount_of_emotes] emotes;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_QUESTGIVER_QUEST_DETAILS {
    pub guid: Guid,
    pub quest_id: u32,
    pub title: String,
    pub details: String,
    pub objectives: String,
    pub auto_finish: bool,
    pub choice_item_rewards: Vec<QuestGiverReward>,
    pub item_rewards: Vec<QuestGiverReward>,
    pub money_reward: Gold,
    pub reward_spell: u32,
    pub emotes: Vec<QuestDetailsEmote>,
}

impl crate::private::Sealed for SMSG_QUESTGIVER_QUEST_DETAILS {}
impl SMSG_QUESTGIVER_QUEST_DETAILS {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(39..=65535).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // guid: Guid
        let guid = crate::util::read_guid(&mut r)?;

        // quest_id: u32
        let quest_id = crate::util::read_u32_le(&mut r)?;

        // title: CString
        let title = {
            let title = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(title)?
        };

        // details: CString
        let details = {
            let details = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(details)?
        };

        // objectives: CString
        let objectives = {
            let objectives = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(objectives)?
        };

        // auto_finish: Bool32
        let auto_finish = crate::util::read_bool_u32(&mut r)?;

        // amount_of_choice_item_rewards: u32
        let amount_of_choice_item_rewards = crate::util::read_u32_le(&mut r)?;

        // choice_item_rewards: QuestGiverReward[amount_of_choice_item_rewards]
        let choice_item_rewards = {
            let mut choice_item_rewards = Vec::with_capacity(amount_of_choice_item_rewards as usize);

            let allocation_size = u64::from(amount_of_choice_item_rewards) * 12;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_choice_item_rewards {
                choice_item_rewards.push(QuestGiverReward::read(&mut r)?);
            }
            choice_item_rewards
        };

        // amount_of_item_rewards: u32
        let amount_of_item_rewards = crate::util::read_u32_le(&mut r)?;

        // item_rewards: QuestGiverReward[amount_of_item_rewards]
        let item_rewards = {
            let mut item_rewards = Vec::with_capacity(amount_of_item_rewards as usize);

            let allocation_size = u64::from(amount_of_item_rewards) * 12;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_item_rewards {
                item_rewards.push(QuestGiverReward::read(&mut r)?);
            }
            item_rewards
        };

        // money_reward: Gold
        let money_reward = Gold::new(crate::util::read_u32_le(&mut r)?);

        // reward_spell: Spell
        let reward_spell = crate::util::read_u32_le(&mut r)?;

        // amount_of_emotes: u32
        let amount_of_emotes = crate::util::read_u32_le(&mut r)?;

        // emotes: QuestDetailsEmote[amount_of_emotes]
        let emotes = {
            let mut emotes = Vec::with_capacity(amount_of_emotes as usize);

            let allocation_size = u64::from(amount_of_emotes) * 8;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_emotes {
                emotes.push(QuestDetailsEmote::read(&mut r)?);
            }
            emotes
        };

        Ok(Self {
            guid,
            quest_id,
            title,
            details,
            objectives,
            auto_finish,
            choice_item_rewards,
            item_rewards,
            money_reward,
            reward_spell,
            emotes,
        })
    }

}

impl crate::Message for SMSG_QUESTGIVER_QUEST_DETAILS {
    const OPCODE: u32 = 0x0188;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_QUESTGIVER_QUEST_DETAILS"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // guid: Guid
        w.write_all(&self.guid.guid().to_le_bytes())?;

        // quest_id: u32
        w.write_all(&self.quest_id.to_le_bytes())?;

        // title: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.title.as_bytes().iter().next_back(), Some(&0_u8), "String `title` must not be null-terminated.");
        w.write_all(self.title.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // details: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.details.as_bytes().iter().next_back(), Some(&0_u8), "String `details` must not be null-terminated.");
        w.write_all(self.details.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // objectives: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.objectives.as_bytes().iter().next_back(), Some(&0_u8), "String `objectives` must not be null-terminated.");
        w.write_all(self.objectives.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // auto_finish: Bool32
        w.write_all(u32::from(self.auto_finish).to_le_bytes().as_slice())?;

        // amount_of_choice_item_rewards: u32
        w.write_all(&(self.choice_item_rewards.len() as u32).to_le_bytes())?;

        // choice_item_rewards: QuestGiverReward[amount_of_choice_item_rewards]
        for i in self.choice_item_rewards.iter() {
            i.write_into_vec(&mut w)?;
        }

        // amount_of_item_rewards: u32
        w.write_all(&(self.item_rewards.len() as u32).to_le_bytes())?;

        // item_rewards: QuestGiverReward[amount_of_item_rewards]
        for i in self.item_rewards.iter() {
            i.write_into_vec(&mut w)?;
        }

        // money_reward: Gold
        w.write_all((self.money_reward.as_int()).to_le_bytes().as_slice())?;

        // reward_spell: Spell
        w.write_all(&self.reward_spell.to_le_bytes())?;

        // amount_of_emotes: u32
        w.write_all(&(self.emotes.len() as u32).to_le_bytes())?;

        // emotes: QuestDetailsEmote[amount_of_emotes]
        for i in self.emotes.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(392, "SMSG_QUESTGIVER_QUEST_DETAILS", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_QUESTGIVER_QUEST_DETAILS {}

impl SMSG_QUESTGIVER_QUEST_DETAILS {
    pub(crate) fn size(&self) -> usize {
        8 // guid: Guid
        + 4 // quest_id: u32
        + self.title.len() + 1 // title: CString
        + self.details.len() + 1 // details: CString
        + self.objectives.len() + 1 // objectives: CString
        + 4 // auto_finish: Bool32
        + 4 // amount_of_choice_item_rewards: u32
        + self.choice_item_rewards.len() * 12 // choice_item_rewards: QuestGiverReward[amount_of_choice_item_rewards]
        + 4 // amount_of_item_rewards: u32
        + self.item_rewards.len() * 12 // item_rewards: QuestGiverReward[amount_of_item_rewards]
        + 4 // money_reward: Gold
        + 4 // reward_spell: Spell
        + 4 // amount_of_emotes: u32
        + self.emotes.len() * 8 // emotes: QuestDetailsEmote[amount_of_emotes]
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use core::time::Duration;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 591] = [ 0x02, 0x4D, 0x88, 0x01, 0x46, 0x38, 0x01, 0x37, 0x03,
         0x00, 0x30, 0xF1, 0x0F, 0x03, 0x00, 0x00, 0x41, 0x20, 0x54, 0x68, 0x72,
         0x65, 0x61, 0x74, 0x20, 0x57, 0x69, 0x74, 0x68, 0x69, 0x6E, 0x00, 0x49,
         0x20, 0x68, 0x6F, 0x70, 0x65, 0x20, 0x79, 0x6F, 0x75, 0x20, 0x73, 0x74,
         0x72, 0x61, 0x70, 0x70, 0x65, 0x64, 0x20, 0x79, 0x6F, 0x75, 0x72, 0x20,
         0x62, 0x65, 0x6C, 0x74, 0x20, 0x6F, 0x6E, 0x20, 0x74, 0x69, 0x67, 0x68,
         0x74, 0x2C, 0x20, 0x79, 0x6F, 0x75, 0x6E, 0x67, 0x20, 0x24, 0x63, 0x2C,
         0x20, 0x62, 0x65, 0x63, 0x61, 0x75, 0x73, 0x65, 0x20, 0x74, 0x68, 0x65,
         0x72, 0x65, 0x20, 0x69, 0x73, 0x20, 0x77, 0x6F, 0x72, 0x6B, 0x20, 0x74,
         0x6F, 0x20, 0x64, 0x6F, 0x20, 0x68, 0x65, 0x72, 0x65, 0x20, 0x69, 0x6E,
         0x20, 0x4E, 0x6F, 0x72, 0x74, 0x68, 0x73, 0x68, 0x69, 0x72, 0x65, 0x2E,
         0x24, 0x42, 0x24, 0x42, 0x41, 0x6E, 0x64, 0x20, 0x49, 0x20, 0x64, 0x6F,
         0x6E, 0x27, 0x74, 0x20, 0x6D, 0x65, 0x61, 0x6E, 0x20, 0x66, 0x61, 0x72,
         0x6D, 0x69, 0x6E, 0x67, 0x2E, 0x24, 0x42, 0x24, 0x42, 0x54, 0x68, 0x65,
         0x20, 0x53, 0x74, 0x6F, 0x72, 0x6D, 0x77, 0x69, 0x6E, 0x64, 0x20, 0x67,
         0x75, 0x61, 0x72, 0x64, 0x73, 0x20, 0x61, 0x72, 0x65, 0x20, 0x68, 0x61,
         0x72, 0x64, 0x20, 0x70, 0x72, 0x65, 0x73, 0x73, 0x65, 0x64, 0x20, 0x74,
         0x6F, 0x20, 0x6B, 0x65, 0x65, 0x70, 0x20, 0x74, 0x68, 0x65, 0x20, 0x70,
         0x65, 0x61, 0x63, 0x65, 0x20, 0x68, 0x65, 0x72, 0x65, 0x2C, 0x20, 0x77,
         0x69, 0x74, 0x68, 0x20, 0x73, 0x6F, 0x20, 0x6D, 0x61, 0x6E, 0x79, 0x20,
         0x6F, 0x66, 0x20, 0x75, 0x73, 0x20, 0x69, 0x6E, 0x20, 0x64, 0x69, 0x73,
         0x74, 0x61, 0x6E, 0x74, 0x20, 0x6C, 0x61, 0x6E, 0x64, 0x73, 0x20, 0x61,
         0x6E, 0x64, 0x20, 0x73, 0x6F, 0x20, 0x6D, 0x61, 0x6E, 0x79, 0x20, 0x74,
         0x68, 0x72, 0x65, 0x61, 0x74, 0x73, 0x20, 0x70, 0x72, 0x65, 0x73, 0x73,
         0x69, 0x6E, 0x67, 0x20, 0x63, 0x6C, 0x6F, 0x73, 0x65, 0x2E, 0x20, 0x20,
         0x41, 0x6E, 0x64, 0x20, 0x73, 0x6F, 0x20, 0x77, 0x65, 0x27, 0x72, 0x65,
         0x20, 0x65, 0x6E, 0x6C, 0x69, 0x73, 0x74, 0x69, 0x6E, 0x67, 0x20, 0x74,
         0x68, 0x65, 0x20, 0x61, 0x69, 0x64, 0x20, 0x6F, 0x66, 0x20, 0x61, 0x6E,
         0x79, 0x6F, 0x6E, 0x65, 0x20, 0x77, 0x69, 0x6C, 0x6C, 0x69, 0x6E, 0x67,
         0x20, 0x74, 0x6F, 0x20, 0x64, 0x65, 0x66, 0x65, 0x6E, 0x64, 0x20, 0x74,
         0x68, 0x65, 0x69, 0x72, 0x20, 0x68, 0x6F, 0x6D, 0x65, 0x2E, 0x20, 0x20,
         0x41, 0x6E, 0x64, 0x20, 0x74, 0x68, 0x65, 0x69, 0x72, 0x20, 0x61, 0x6C,
         0x6C, 0x69, 0x61, 0x6E, 0x63, 0x65, 0x2E, 0x24, 0x42, 0x24, 0x42, 0x49,
         0x66, 0x20, 0x79, 0x6F, 0x75, 0x27, 0x72, 0x65, 0x20, 0x68, 0x65, 0x72,
         0x65, 0x20, 0x74, 0x6F, 0x20, 0x61, 0x6E, 0x73, 0x77, 0x65, 0x72, 0x20,
         0x74, 0x68, 0x65, 0x20, 0x63, 0x61, 0x6C, 0x6C, 0x2C, 0x20, 0x74, 0x68,
         0x65, 0x6E, 0x20, 0x73, 0x70, 0x65, 0x61, 0x6B, 0x20, 0x77, 0x69, 0x74,
         0x68, 0x20, 0x6D, 0x79, 0x20, 0x73, 0x75, 0x70, 0x65, 0x72, 0x69, 0x6F,
         0x72, 0x2C, 0x20, 0x4D, 0x61, 0x72, 0x73, 0x68, 0x61, 0x6C, 0x20, 0x4D,
         0x63, 0x42, 0x72, 0x69, 0x64, 0x65, 0x2E, 0x20, 0x20, 0x48, 0x65, 0x27,
         0x73, 0x20, 0x69, 0x6E, 0x73, 0x69, 0x64, 0x65, 0x20, 0x74, 0x68, 0x65,
         0x20, 0x61, 0x62, 0x62, 0x65, 0x79, 0x20, 0x62, 0x65, 0x68, 0x69, 0x6E,
         0x64, 0x20, 0x6D, 0x65, 0x2E, 0x00, 0x53, 0x70, 0x65, 0x61, 0x6B, 0x20,
         0x77, 0x69, 0x74, 0x68, 0x20, 0x4D, 0x61, 0x72, 0x73, 0x68, 0x61, 0x6C,
         0x20, 0x4D, 0x63, 0x42, 0x72, 0x69, 0x64, 0x65, 0x2E, 0x00, 0x01, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x01, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_QUESTGIVER_QUEST_DETAILS {
        SMSG_QUESTGIVER_QUEST_DETAILS {
            guid: Guid::new(0xF130000337013846),
            quest_id: 0x30F,
            title: String::from("A Threat Within"),
            details: String::from("I hope you strapped your belt on tight, young $c, because there is work to do here in Northshire.$B$BAnd I don't mean farming.$B$BThe Stormwind guards are hard pressed to keep the peace here, with so many of us in distant lands and so many threats pressing close.  And so we're enlisting the aid of anyone willing to defend their home.  And their alliance.$B$BIf you're here to answer the call, then speak with my superior, Marshal McBride.  He's inside the abbey behind me."),
            objectives: String::from("Speak with Marshal McBride."),
            auto_finish: true, 
            choice_item_rewards: vec![ ],
            item_rewards: vec![ ],
            money_reward: Gold::try_from(0x0).unwrap(),
            reward_spell: 0x0,
            emotes: vec![
                QuestDetailsEmote {
                    emote: 0x1,
                    emote_delay: Duration::from_millis(0x0),
                },
                QuestDetailsEmote {
                    emote: 0x1,
                    emote_delay: Duration::from_millis(0x0),
                },
                QuestDetailsEmote {
                    emote: 0x0,
                    emote_delay: Duration::from_millis(0x0),
                },
                QuestDetailsEmote {
                    emote: 0x0,
                    emote_delay: Duration::from_millis(0x0),
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_details.wowm` line 103.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_questgiver_quest_details0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_QUEST_DETAILS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_QUEST_DETAILS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_details.wowm` line 103.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_questgiver_quest_details0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_QUEST_DETAILS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_QUEST_DETAILS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_details.wowm` line 103.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_questgiver_quest_details0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_QUEST_DETAILS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_QUEST_DETAILS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    const RAW1: [u8; 516] = [ 0x02, 0x02, 0x88, 0x01, 0x48, 0x37, 0x01, 0x98, 0x05,
         0x00, 0x30, 0xF1, 0x4C, 0x01, 0x00, 0x00, 0x57, 0x69, 0x6E, 0x65, 0x20,
         0x53, 0x68, 0x6F, 0x70, 0x20, 0x41, 0x64, 0x76, 0x65, 0x72, 0x74, 0x00,
         0x49, 0x66, 0x20, 0x79, 0x6F, 0x75, 0x20, 0x74, 0x61, 0x6C, 0x6B, 0x20,
         0x74, 0x6F, 0x20, 0x61, 0x6E, 0x79, 0x6F, 0x6E, 0x65, 0x20, 0x61, 0x62,
         0x6F, 0x75, 0x74, 0x20, 0x77, 0x69, 0x6E, 0x65, 0x2C, 0x20, 0x74, 0x68,
         0x65, 0x6E, 0x20, 0x79, 0x6F, 0x75, 0x20, 0x6B, 0x6E, 0x6F, 0x77, 0x20,
         0x77, 0x65, 0x20, 0x47, 0x61, 0x6C, 0x6C, 0x69, 0x6E, 0x61, 0x73, 0x20,
         0x73, 0x65, 0x6C, 0x6C, 0x20, 0x74, 0x68, 0x65, 0x20, 0x62, 0x65, 0x73,
         0x74, 0x20, 0x77, 0x69, 0x6E, 0x65, 0x20, 0x69, 0x6E, 0x20, 0x53, 0x74,
         0x6F, 0x72, 0x6D, 0x77, 0x69, 0x6E, 0x64, 0x2E, 0x20, 0x20, 0x41, 0x6E,
         0x64, 0x20, 0x77, 0x65, 0x27, 0x72, 0x65, 0x20, 0x6E, 0x6F, 0x74, 0x20,
         0x66, 0x61, 0x72, 0x2C, 0x20, 0x73, 0x74, 0x69, 0x6C, 0x6C, 0x20, 0x69,
         0x6E, 0x20, 0x74, 0x68, 0x65, 0x20, 0x54, 0x72, 0x61, 0x64, 0x65, 0x20,
         0x44, 0x69, 0x73, 0x74, 0x72, 0x69, 0x63, 0x74, 0x20, 0x61, 0x6C, 0x6F,
         0x6E, 0x67, 0x20, 0x74, 0x68, 0x65, 0x20, 0x63, 0x69, 0x74, 0x79, 0x27,
         0x73, 0x20, 0x6C, 0x6F, 0x76, 0x65, 0x6C, 0x79, 0x20, 0x63, 0x61, 0x6E,
         0x61, 0x6C, 0x73, 0x2E, 0x24, 0x42, 0x24, 0x42, 0x48, 0x65, 0x72, 0x65,
         0x2C, 0x20, 0x74, 0x61, 0x6B, 0x65, 0x20, 0x74, 0x68, 0x69, 0x73, 0x20,
         0x70, 0x61, 0x6D, 0x70, 0x68, 0x6C, 0x65, 0x74, 0x2E, 0x20, 0x20, 0x42,
         0x72, 0x69, 0x6E, 0x67, 0x20, 0x69, 0x74, 0x20, 0x74, 0x6F, 0x20, 0x6D,
         0x79, 0x20, 0x73, 0x69, 0x73, 0x74, 0x65, 0x72, 0x20, 0x53, 0x75, 0x7A,
         0x65, 0x74, 0x74, 0x61, 0x20, 0x61, 0x74, 0x20, 0x6F, 0x75, 0x72, 0x20,
         0x73, 0x68, 0x6F, 0x70, 0x20, 0x66, 0x6F, 0x72, 0x20, 0x61, 0x20, 0x63,
         0x6F, 0x6D, 0x70, 0x6C, 0x69, 0x6D, 0x65, 0x6E, 0x74, 0x61, 0x72, 0x79,
         0x20, 0x62, 0x6F, 0x74, 0x74, 0x6C, 0x65, 0x20, 0x6F, 0x66, 0x20, 0x6F,
         0x75, 0x72, 0x20, 0x66, 0x61, 0x6D, 0x6F, 0x75, 0x73, 0x20, 0x70, 0x69,
         0x6E, 0x6F, 0x74, 0x20, 0x6E, 0x6F, 0x69, 0x72, 0x2E, 0x20, 0x20, 0x59,
         0x6F, 0x75, 0x20, 0x77, 0x6F, 0x6E, 0x27, 0x74, 0x20, 0x72, 0x65, 0x67,
         0x72, 0x65, 0x74, 0x20, 0x69, 0x74, 0x21, 0x00, 0x47, 0x6F, 0x20, 0x74,
         0x6F, 0x20, 0x74, 0x68, 0x65, 0x20, 0x47, 0x61, 0x6C, 0x6C, 0x69, 0x6E,
         0x61, 0x20, 0x57, 0x69, 0x6E, 0x65, 0x72, 0x79, 0x2C, 0x20, 0x61, 0x6E,
         0x64, 0x20, 0x62, 0x72, 0x69, 0x6E, 0x67, 0x20, 0x53, 0x75, 0x7A, 0x65,
         0x74, 0x74, 0x61, 0x20, 0x47, 0x61, 0x6C, 0x6C, 0x69, 0x6E, 0x61, 0x20,
         0x74, 0x68, 0x65, 0x20, 0x57, 0x69, 0x6E, 0x65, 0x20, 0x54, 0x69, 0x63,
         0x6B, 0x65, 0x74, 0x20, 0x66, 0x6F, 0x72, 0x20, 0x61, 0x20, 0x66, 0x72,
         0x65, 0x65, 0x20, 0x62, 0x6F, 0x74, 0x74, 0x6C, 0x65, 0x20, 0x6F, 0x66,
         0x20, 0x77, 0x69, 0x6E, 0x65, 0x2E, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xA3, 0x0A, 0x00, 0x00, 0x01,
         0x00, 0x00, 0x00, 0x9F, 0x46, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, ];

    pub(crate) fn expected1() -> SMSG_QUESTGIVER_QUEST_DETAILS {
        SMSG_QUESTGIVER_QUEST_DETAILS {
            guid: Guid::new(0xF130000598013748),
            quest_id: 0x14C,
            title: String::from("Wine Shop Advert"),
            details: String::from("If you talk to anyone about wine, then you know we Gallinas sell the best wine in Stormwind.  And we're not far, still in the Trade District along the city's lovely canals.$B$BHere, take this pamphlet.  Bring it to my sister Suzetta at our shop for a complimentary bottle of our famous pinot noir.  You won't regret it!"),
            objectives: String::from("Go to the Gallina Winery, and bring Suzetta Gallina the Wine Ticket for a free bottle of wine."),
            auto_finish: true, 
            choice_item_rewards: vec![ ],
            item_rewards: vec![
                QuestGiverReward {
                    item: 0xAA3,
                    item_count: 0x1,
                    display_id: 0x469F,
                },
            ],
            money_reward: Gold::try_from(0x0).unwrap(),
            reward_spell: 0x0,
            emotes: vec![
                QuestDetailsEmote {
                    emote: 0x0,
                    emote_delay: Duration::from_millis(0x0),
                },
                QuestDetailsEmote {
                    emote: 0x0,
                    emote_delay: Duration::from_millis(0x0),
                },
                QuestDetailsEmote {
                    emote: 0x0,
                    emote_delay: Duration::from_millis(0x0),
                },
                QuestDetailsEmote {
                    emote: 0x0,
                    emote_delay: Duration::from_millis(0x0),
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_details.wowm` line 173.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_questgiver_quest_details1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW1)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_QUEST_DETAILS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_QUEST_DETAILS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW1);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_details.wowm` line 173.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_questgiver_quest_details1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW1)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_QUEST_DETAILS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_QUEST_DETAILS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW1);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_details.wowm` line 173.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_questgiver_quest_details1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW1)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_QUEST_DETAILS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_QUEST_DETAILS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW1);
    }

}

