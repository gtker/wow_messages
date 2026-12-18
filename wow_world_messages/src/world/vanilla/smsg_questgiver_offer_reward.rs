use std::io::{Read, Write};

use crate::Guid;
use crate::shared::gold_vanilla_tbc_wrath::Gold;
use crate::vanilla::{
    NpcTextUpdateEmote, QuestItemRequirement,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/quest/smsg_questgiver_offer_reward.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/quest/smsg_questgiver_offer_reward.wowm#L1):
/// ```text
/// smsg SMSG_QUESTGIVER_OFFER_REWARD = 0x018D {
///     Guid npc;
///     u32 quest_id;
///     CString title;
///     CString offer_reward_text;
///     Bool32 auto_finish;
///     u32 amount_of_emotes;
///     NpcTextUpdateEmote[amount_of_emotes] emotes;
///     u32 amount_of_choice_item_rewards;
///     QuestItemRequirement[amount_of_choice_item_rewards] choice_item_rewards;
///     u32 amount_of_item_rewards;
///     QuestItemRequirement[amount_of_item_rewards] item_rewards;
///     Gold money_reward;
///     Spell reward_spell;
///     Spell reward_spell_cast;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_QUESTGIVER_OFFER_REWARD {
    pub npc: Guid,
    pub quest_id: u32,
    pub title: String,
    pub offer_reward_text: String,
    pub auto_finish: bool,
    pub emotes: Vec<NpcTextUpdateEmote>,
    pub choice_item_rewards: Vec<QuestItemRequirement>,
    pub item_rewards: Vec<QuestItemRequirement>,
    pub money_reward: Gold,
    pub reward_spell: u32,
    /// mangoszero and cmangos disagree about which field is _cast, although they both agree that the _cast field should not be in zero (vanilla). They still both include both fields in the code though.
    pub reward_spell_cast: u32,
}

impl crate::private::Sealed for SMSG_QUESTGIVER_OFFER_REWARD {}
impl SMSG_QUESTGIVER_OFFER_REWARD {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(42..=65535).contains(&body_size) {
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

        // offer_reward_text: CString
        let offer_reward_text = {
            let offer_reward_text = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(offer_reward_text)?
        };

        // auto_finish: Bool32
        let auto_finish = crate::util::read_bool_u32(&mut r)?;

        // amount_of_emotes: u32
        let amount_of_emotes = crate::util::read_u32_le(&mut r)?;

        // emotes: NpcTextUpdateEmote[amount_of_emotes]
        let emotes = {
            let mut emotes = Vec::with_capacity(amount_of_emotes as usize);

            let allocation_size = u64::from(amount_of_emotes) * 8;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_emotes {
                emotes.push(NpcTextUpdateEmote::read(&mut r)?);
            }
            emotes
        };

        // amount_of_choice_item_rewards: u32
        let amount_of_choice_item_rewards = crate::util::read_u32_le(&mut r)?;

        // choice_item_rewards: QuestItemRequirement[amount_of_choice_item_rewards]
        let choice_item_rewards = {
            let mut choice_item_rewards = Vec::with_capacity(amount_of_choice_item_rewards as usize);

            let allocation_size = u64::from(amount_of_choice_item_rewards) * 12;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_choice_item_rewards {
                choice_item_rewards.push(QuestItemRequirement::read(&mut r)?);
            }
            choice_item_rewards
        };

        // amount_of_item_rewards: u32
        let amount_of_item_rewards = crate::util::read_u32_le(&mut r)?;

        // item_rewards: QuestItemRequirement[amount_of_item_rewards]
        let item_rewards = {
            let mut item_rewards = Vec::with_capacity(amount_of_item_rewards as usize);

            let allocation_size = u64::from(amount_of_item_rewards) * 12;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_item_rewards {
                item_rewards.push(QuestItemRequirement::read(&mut r)?);
            }
            item_rewards
        };

        // money_reward: Gold
        let money_reward = Gold::new(crate::util::read_u32_le(&mut r)?);

        // reward_spell: Spell
        let reward_spell = crate::util::read_u32_le(&mut r)?;

        // reward_spell_cast: Spell
        let reward_spell_cast = crate::util::read_u32_le(&mut r)?;

        Ok(Self {
            npc,
            quest_id,
            title,
            offer_reward_text,
            auto_finish,
            emotes,
            choice_item_rewards,
            item_rewards,
            money_reward,
            reward_spell,
            reward_spell_cast,
        })
    }

}

impl crate::Message for SMSG_QUESTGIVER_OFFER_REWARD {
    const OPCODE: u32 = 0x018d;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_QUESTGIVER_OFFER_REWARD"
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

        // offer_reward_text: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.offer_reward_text.as_bytes().iter().next_back(), Some(&0_u8), "String `offer_reward_text` must not be null-terminated.");
        w.write_all(self.offer_reward_text.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // auto_finish: Bool32
        w.write_all(u32::from(self.auto_finish).to_le_bytes().as_slice())?;

        // amount_of_emotes: u32
        w.write_all(&(self.emotes.len() as u32).to_le_bytes())?;

        // emotes: NpcTextUpdateEmote[amount_of_emotes]
        for i in self.emotes.iter() {
            i.write_into_vec(&mut w)?;
        }

        // amount_of_choice_item_rewards: u32
        w.write_all(&(self.choice_item_rewards.len() as u32).to_le_bytes())?;

        // choice_item_rewards: QuestItemRequirement[amount_of_choice_item_rewards]
        for i in self.choice_item_rewards.iter() {
            i.write_into_vec(&mut w)?;
        }

        // amount_of_item_rewards: u32
        w.write_all(&(self.item_rewards.len() as u32).to_le_bytes())?;

        // item_rewards: QuestItemRequirement[amount_of_item_rewards]
        for i in self.item_rewards.iter() {
            i.write_into_vec(&mut w)?;
        }

        // money_reward: Gold
        w.write_all((self.money_reward.as_int()).to_le_bytes().as_slice())?;

        // reward_spell: Spell
        w.write_all(&self.reward_spell.to_le_bytes())?;

        // reward_spell_cast: Spell
        w.write_all(&self.reward_spell_cast.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(397, "SMSG_QUESTGIVER_OFFER_REWARD", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_QUESTGIVER_OFFER_REWARD {}

impl SMSG_QUESTGIVER_OFFER_REWARD {
    pub(crate) fn size(&self) -> usize {
        8 // npc: Guid
        + 4 // quest_id: u32
        + self.title.len() + 1 // title: CString
        + self.offer_reward_text.len() + 1 // offer_reward_text: CString
        + 4 // auto_finish: Bool32
        + 4 // amount_of_emotes: u32
        + self.emotes.len() * 8 // emotes: NpcTextUpdateEmote[amount_of_emotes]
        + 4 // amount_of_choice_item_rewards: u32
        + self.choice_item_rewards.len() * 12 // choice_item_rewards: QuestItemRequirement[amount_of_choice_item_rewards]
        + 4 // amount_of_item_rewards: u32
        + self.item_rewards.len() * 12 // item_rewards: QuestItemRequirement[amount_of_item_rewards]
        + 4 // money_reward: Gold
        + 4 // reward_spell: Spell
        + 4 // reward_spell_cast: Spell
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::SMSG_QUESTGIVER_OFFER_REWARD;
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 432] = [ 0x01, 0xAE, 0x8D, 0x01, 0x62, 0x38, 0x01, 0xC5, 0x00,
         0x00, 0x30, 0xF1, 0x0F, 0x03, 0x00, 0x00, 0x41, 0x20, 0x54, 0x68, 0x72,
         0x65, 0x61, 0x74, 0x20, 0x57, 0x69, 0x74, 0x68, 0x69, 0x6E, 0x00, 0x41,
         0x68, 0x2C, 0x20, 0x67, 0x6F, 0x6F, 0x64, 0x2E, 0x20, 0x20, 0x41, 0x6E,
         0x6F, 0x74, 0x68, 0x65, 0x72, 0x20, 0x76, 0x6F, 0x6C, 0x75, 0x6E, 0x74,
         0x65, 0x65, 0x72, 0x2E, 0x20, 0x20, 0x57, 0x65, 0x27, 0x72, 0x65, 0x20,
         0x67, 0x65, 0x74, 0x74, 0x69, 0x6E, 0x67, 0x20, 0x61, 0x20, 0x6C, 0x6F,
         0x74, 0x20, 0x6F, 0x66, 0x20, 0x79, 0x6F, 0x75, 0x20, 0x74, 0x68, 0x65,
         0x73, 0x65, 0x20, 0x64, 0x61, 0x79, 0x73, 0x2E, 0x24, 0x42, 0x24, 0x42,
         0x49, 0x20, 0x68, 0x6F, 0x70, 0x65, 0x20, 0x69, 0x74, 0x27, 0x73, 0x20,
         0x65, 0x6E, 0x6F, 0x75, 0x67, 0x68, 0x2E, 0x24, 0x42, 0x24, 0x42, 0x54,
         0x68, 0x65, 0x20, 0x68, 0x75, 0x6D, 0x61, 0x6E, 0x20, 0x6C, 0x61, 0x6E,
         0x64, 0x73, 0x20, 0x61, 0x72, 0x65, 0x20, 0x74, 0x68, 0x72, 0x65, 0x61,
         0x74, 0x65, 0x6E, 0x65, 0x64, 0x20, 0x66, 0x72, 0x6F, 0x6D, 0x20, 0x77,
         0x69, 0x74, 0x68, 0x6F, 0x75, 0x74, 0x2C, 0x20, 0x61, 0x6E, 0x64, 0x20,
         0x73, 0x6F, 0x20, 0x6D, 0x61, 0x6E, 0x79, 0x20, 0x6F, 0x66, 0x20, 0x6F,
         0x75, 0x72, 0x20, 0x66, 0x6F, 0x72, 0x63, 0x65, 0x73, 0x20, 0x68, 0x61,
         0x76, 0x65, 0x20, 0x62, 0x65, 0x65, 0x6E, 0x20, 0x6D, 0x61, 0x72, 0x73,
         0x68, 0x61, 0x6C, 0x65, 0x64, 0x20, 0x61, 0x62, 0x72, 0x6F, 0x61, 0x64,
         0x2E, 0x20, 0x20, 0x54, 0x68, 0x69, 0x73, 0x2C, 0x20, 0x69, 0x6E, 0x20,
         0x74, 0x75, 0x72, 0x6E, 0x2C, 0x20, 0x6C, 0x65, 0x61, 0x76, 0x65, 0x73,
         0x20, 0x72, 0x6F, 0x6F, 0x6D, 0x20, 0x66, 0x6F, 0x72, 0x20, 0x63, 0x6F,
         0x72, 0x72, 0x75, 0x70, 0x74, 0x20, 0x61, 0x6E, 0x64, 0x20, 0x6C, 0x61,
         0x77, 0x6C, 0x65, 0x73, 0x73, 0x20, 0x67, 0x72, 0x6F, 0x75, 0x70, 0x73,
         0x20, 0x74, 0x6F, 0x20, 0x74, 0x68, 0x72, 0x69, 0x76, 0x65, 0x20, 0x77,
         0x69, 0x74, 0x68, 0x69, 0x6E, 0x20, 0x6F, 0x75, 0x72, 0x20, 0x62, 0x6F,
         0x72, 0x64, 0x65, 0x72, 0x73, 0x2E, 0x24, 0x42, 0x24, 0x42, 0x49, 0x74,
         0x20, 0x69, 0x73, 0x20, 0x61, 0x20, 0x6D, 0x61, 0x6E, 0x79, 0x2D, 0x66,
         0x72, 0x6F, 0x6E, 0x74, 0x65, 0x64, 0x20, 0x62, 0x61, 0x74, 0x74, 0x6C,
         0x65, 0x20, 0x77, 0x65, 0x20, 0x77, 0x61, 0x67, 0x65, 0x2C, 0x20, 0x24,
         0x4E, 0x2E, 0x20, 0x20, 0x47, 0x69, 0x72, 0x64, 0x20, 0x79, 0x6F, 0x75,
         0x72, 0x73, 0x65, 0x6C, 0x66, 0x20, 0x66, 0x6F, 0x72, 0x20, 0x61, 0x20,
         0x6C, 0x6F, 0x6E, 0x67, 0x20, 0x63, 0x61, 0x6D, 0x70, 0x61, 0x69, 0x67,
         0x6E, 0x2E, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_QUESTGIVER_OFFER_REWARD {
        SMSG_QUESTGIVER_OFFER_REWARD {
            npc: Guid::new(0xF1300000C5013862),
            quest_id: 0x30F,
            title: String::from("A Threat Within"),
            offer_reward_text: String::from("Ah, good.  Another volunteer.  We're getting a lot of you these days.$B$BI hope it's enough.$B$BThe human lands are threatened from without, and so many of our forces have been marshaled abroad.  This, in turn, leaves room for corrupt and lawless groups to thrive within our borders.$B$BIt is a many-fronted battle we wage, $N.  Gird yourself for a long campaign."),
            auto_finish: true, 
            emotes: vec![
                NpcTextUpdateEmote {
                    delay: 0x0,
                    emote: 0x1,
                },
            ],
            choice_item_rewards: vec![ ],
            item_rewards: vec![ ],
            money_reward: Gold::try_from(0x0).unwrap(),
            reward_spell: 0x8,
            reward_spell_cast: 0x0,
        }

    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_offer_reward.wowm` line 90.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_questgiver_offer_reward0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_OFFER_REWARD(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_OFFER_REWARD, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_offer_reward.wowm` line 90.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_questgiver_offer_reward0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_OFFER_REWARD(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_OFFER_REWARD, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_questgiver_offer_reward.wowm` line 90.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_questgiver_offer_reward0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUESTGIVER_OFFER_REWARD(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUESTGIVER_OFFER_REWARD, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

