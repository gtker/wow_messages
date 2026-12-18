use std::io::{Read, Write};

use crate::shared::gold_vanilla_tbc_wrath::Gold;
use crate::shared::level_vanilla_tbc_wrath::Level;
use crate::vanilla::{
    Faction, QuestItemReward, QuestObjective, Vector2d,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/quest/smsg_quest_query_response.wowm:11`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/quest/smsg_quest_query_response.wowm#L11):
/// ```text
/// smsg SMSG_QUEST_QUERY_RESPONSE = 0x005D {
///     u32 quest_id;
///     u32 quest_method;
///     Level32 quest_level;
///     u32 zone_or_sort;
///     u32 quest_type;
///     Faction reputation_objective_faction;
///     u32 reputation_objective_value;
///     Faction required_opposite_faction;
///     u32 required_opposite_reputation_value;
///     u32 next_quest_in_chain;
///     Gold money_reward;
///     Gold max_level_money_reward;
///     u32 reward_spell;
///     u32 source_item_id;
///     u32 quest_flags;
///     QuestItemReward[4] rewards;
///     QuestItemReward[6] choice_rewards;
///     u32 point_map_id;
///     Vector2d position;
///     u32 point_opt;
///     CString title;
///     CString objective_text;
///     CString details;
///     CString end_text;
///     QuestObjective[4] objectives;
///     CString[4] objective_texts;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct SMSG_QUEST_QUERY_RESPONSE {
    pub quest_id: u32,
    /// Accepted values: 0, 1 or 2. 0==IsAutoComplete() (skip objectives/details)
    pub quest_method: u32,
    pub quest_level: Level,
    pub zone_or_sort: u32,
    pub quest_type: u32,
    /// cmangos: shown in quest log as part of quest objective
    pub reputation_objective_faction: Faction,
    /// cmangos: shown in quest log as part of quest objective
    pub reputation_objective_value: u32,
    /// cmangos: RequiredOpositeRepFaction, required faction value with another (oposite) faction (objective). cmangos sets to 0
    pub required_opposite_faction: Faction,
    /// cmangos: RequiredOpositeRepValue, required faction value with another (oposite) faction (objective). cmangos sets to 0
    pub required_opposite_reputation_value: u32,
    pub next_quest_in_chain: u32,
    pub money_reward: Gold,
    /// cmangos: used in XP calculation at client
    pub max_level_money_reward: Gold,
    /// cmangos: reward spell, this spell will display (icon) (casted if RewSpellCast==0)
    pub reward_spell: u32,
    pub source_item_id: u32,
    pub quest_flags: u32,
    pub rewards: [QuestItemReward; 4],
    pub choice_rewards: [QuestItemReward; 6],
    pub point_map_id: u32,
    pub position: Vector2d,
    pub point_opt: u32,
    pub title: String,
    pub objective_text: String,
    pub details: String,
    pub end_text: String,
    pub objectives: [QuestObjective; 4],
    pub objective_texts: [String; 4],
}

impl crate::private::Sealed for SMSG_QUEST_QUERY_RESPONSE {}
impl SMSG_QUEST_QUERY_RESPONSE {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(228..=32988).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // quest_id: u32
        let quest_id = crate::util::read_u32_le(&mut r)?;

        // quest_method: u32
        let quest_method = crate::util::read_u32_le(&mut r)?;

        // quest_level: Level32
        let quest_level = Level::new(crate::util::read_u32_le(&mut r)? as u8);

        // zone_or_sort: u32
        let zone_or_sort = crate::util::read_u32_le(&mut r)?;

        // quest_type: u32
        let quest_type = crate::util::read_u32_le(&mut r)?;

        // reputation_objective_faction: Faction
        let reputation_objective_faction = crate::util::read_u32_le(&mut r)?.try_into()?;

        // reputation_objective_value: u32
        let reputation_objective_value = crate::util::read_u32_le(&mut r)?;

        // required_opposite_faction: Faction
        let required_opposite_faction = crate::util::read_u32_le(&mut r)?.try_into()?;

        // required_opposite_reputation_value: u32
        let required_opposite_reputation_value = crate::util::read_u32_le(&mut r)?;

        // next_quest_in_chain: u32
        let next_quest_in_chain = crate::util::read_u32_le(&mut r)?;

        // money_reward: Gold
        let money_reward = Gold::new(crate::util::read_u32_le(&mut r)?);

        // max_level_money_reward: Gold
        let max_level_money_reward = Gold::new(crate::util::read_u32_le(&mut r)?);

        // reward_spell: u32
        let reward_spell = crate::util::read_u32_le(&mut r)?;

        // source_item_id: u32
        let source_item_id = crate::util::read_u32_le(&mut r)?;

        // quest_flags: u32
        let quest_flags = crate::util::read_u32_le(&mut r)?;

        // rewards: QuestItemReward[4]
        let rewards = {
            let mut rewards = [QuestItemReward::default(); 4];
            for i in rewards.iter_mut() {
                *i = QuestItemReward::read(&mut r)?;
            }
            rewards
        };

        // choice_rewards: QuestItemReward[6]
        let choice_rewards = {
            let mut choice_rewards = [QuestItemReward::default(); 6];
            for i in choice_rewards.iter_mut() {
                *i = QuestItemReward::read(&mut r)?;
            }
            choice_rewards
        };

        // point_map_id: u32
        let point_map_id = crate::util::read_u32_le(&mut r)?;

        // position: Vector2d
        let position = crate::util::vanilla_tbc_wrath_vector2d_read(&mut r)?;

        // point_opt: u32
        let point_opt = crate::util::read_u32_le(&mut r)?;

        // title: CString
        let title = {
            let title = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(title)?
        };

        // objective_text: CString
        let objective_text = {
            let objective_text = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(objective_text)?
        };

        // details: CString
        let details = {
            let details = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(details)?
        };

        // end_text: CString
        let end_text = {
            let end_text = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(end_text)?
        };

        // objectives: QuestObjective[4]
        let objectives = {
            let mut objectives = [QuestObjective::default(); 4];
            for i in objectives.iter_mut() {
                *i = QuestObjective::read(&mut r)?;
            }
            objectives
        };

        // objective_texts: CString[4]
        let objective_texts = {
            let mut objective_texts = [(); 4].map(|_| String::default());
            for i in objective_texts.iter_mut() {
                let s = crate::util::read_c_string_to_vec(&mut r)?;
                *i = String::from_utf8(s)?;
            }
            objective_texts
        };

        Ok(Self {
            quest_id,
            quest_method,
            quest_level,
            zone_or_sort,
            quest_type,
            reputation_objective_faction,
            reputation_objective_value,
            required_opposite_faction,
            required_opposite_reputation_value,
            next_quest_in_chain,
            money_reward,
            max_level_money_reward,
            reward_spell,
            source_item_id,
            quest_flags,
            rewards,
            choice_rewards,
            point_map_id,
            position,
            point_opt,
            title,
            objective_text,
            details,
            end_text,
            objectives,
            objective_texts,
        })
    }

}

impl crate::Message for SMSG_QUEST_QUERY_RESPONSE {
    const OPCODE: u32 = 0x005d;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_QUEST_QUERY_RESPONSE"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // quest_id: u32
        w.write_all(&self.quest_id.to_le_bytes())?;

        // quest_method: u32
        w.write_all(&self.quest_method.to_le_bytes())?;

        // quest_level: Level32
        w.write_all(&u32::from(self.quest_level.as_int()).to_le_bytes())?;

        // zone_or_sort: u32
        w.write_all(&self.zone_or_sort.to_le_bytes())?;

        // quest_type: u32
        w.write_all(&self.quest_type.to_le_bytes())?;

        // reputation_objective_faction: Faction
        w.write_all(&(self.reputation_objective_faction.as_int().to_le_bytes()))?;

        // reputation_objective_value: u32
        w.write_all(&self.reputation_objective_value.to_le_bytes())?;

        // required_opposite_faction: Faction
        w.write_all(&(self.required_opposite_faction.as_int().to_le_bytes()))?;

        // required_opposite_reputation_value: u32
        w.write_all(&self.required_opposite_reputation_value.to_le_bytes())?;

        // next_quest_in_chain: u32
        w.write_all(&self.next_quest_in_chain.to_le_bytes())?;

        // money_reward: Gold
        w.write_all((self.money_reward.as_int()).to_le_bytes().as_slice())?;

        // max_level_money_reward: Gold
        w.write_all((self.max_level_money_reward.as_int()).to_le_bytes().as_slice())?;

        // reward_spell: u32
        w.write_all(&self.reward_spell.to_le_bytes())?;

        // source_item_id: u32
        w.write_all(&self.source_item_id.to_le_bytes())?;

        // quest_flags: u32
        w.write_all(&self.quest_flags.to_le_bytes())?;

        // rewards: QuestItemReward[4]
        for i in self.rewards.iter() {
            i.write_into_vec(&mut w)?;
        }

        // choice_rewards: QuestItemReward[6]
        for i in self.choice_rewards.iter() {
            i.write_into_vec(&mut w)?;
        }

        // point_map_id: u32
        w.write_all(&self.point_map_id.to_le_bytes())?;

        // position: Vector2d
        crate::util::vanilla_tbc_wrath_vector2d_write_into_vec(&self.position, &mut w)?;

        // point_opt: u32
        w.write_all(&self.point_opt.to_le_bytes())?;

        // title: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.title.as_bytes().iter().next_back(), Some(&0_u8), "String `title` must not be null-terminated.");
        w.write_all(self.title.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // objective_text: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.objective_text.as_bytes().iter().next_back(), Some(&0_u8), "String `objective_text` must not be null-terminated.");
        w.write_all(self.objective_text.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // details: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.details.as_bytes().iter().next_back(), Some(&0_u8), "String `details` must not be null-terminated.");
        w.write_all(self.details.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // end_text: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.end_text.as_bytes().iter().next_back(), Some(&0_u8), "String `end_text` must not be null-terminated.");
        w.write_all(self.end_text.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // objectives: QuestObjective[4]
        for i in self.objectives.iter() {
            i.write_into_vec(&mut w)?;
        }

        // objective_texts: CString[4]
        for i in self.objective_texts.iter() {
            w.write_all(i.as_bytes())?;
            w.write_all(&[0])?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(93, "SMSG_QUEST_QUERY_RESPONSE", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_QUEST_QUERY_RESPONSE {}

impl SMSG_QUEST_QUERY_RESPONSE {
    pub(crate) fn size(&self) -> usize {
        4 // quest_id: u32
        + 4 // quest_method: u32
        + 4 // quest_level: Level32
        + 4 // zone_or_sort: u32
        + 4 // quest_type: u32
        + 4 // reputation_objective_faction: Faction
        + 4 // reputation_objective_value: u32
        + 4 // required_opposite_faction: Faction
        + 4 // required_opposite_reputation_value: u32
        + 4 // next_quest_in_chain: u32
        + 4 // money_reward: Gold
        + 4 // max_level_money_reward: Gold
        + 4 // reward_spell: u32
        + 4 // source_item_id: u32
        + 4 // quest_flags: u32
        + 4 * 8 // rewards: QuestItemReward[4]
        + 6 * 8 // choice_rewards: QuestItemReward[6]
        + 4 // point_map_id: u32
        + 8 // position: Vector2d
        + 4 // point_opt: u32
        + self.title.len() + 1 // title: CString
        + self.objective_text.len() + 1 // objective_text: CString
        + self.details.len() + 1 // details: CString
        + self.end_text.len() + 1 // end_text: CString
        + 4 * 16 // objectives: QuestObjective[4]
        + self.objective_texts.iter().fold(0, |acc, x| acc + x.len() + 1) // objective_texts: CString[4]
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::SMSG_QUEST_QUERY_RESPONSE;
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 748] = [ 0x02, 0xEA, 0x5D, 0x00, 0x0F, 0x03, 0x00, 0x00, 0x02,
         0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x07, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x1E, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x41, 0x20, 0x54, 0x68, 0x72,
         0x65, 0x61, 0x74, 0x20, 0x57, 0x69, 0x74, 0x68, 0x69, 0x6E, 0x00, 0x53,
         0x70, 0x65, 0x61, 0x6B, 0x20, 0x77, 0x69, 0x74, 0x68, 0x20, 0x4D, 0x61,
         0x72, 0x73, 0x68, 0x61, 0x6C, 0x20, 0x4D, 0x63, 0x42, 0x72, 0x69, 0x64,
         0x65, 0x2E, 0x00, 0x49, 0x20, 0x68, 0x6F, 0x70, 0x65, 0x20, 0x79, 0x6F,
         0x75, 0x20, 0x73, 0x74, 0x72, 0x61, 0x70, 0x70, 0x65, 0x64, 0x20, 0x79,
         0x6F, 0x75, 0x72, 0x20, 0x62, 0x65, 0x6C, 0x74, 0x20, 0x6F, 0x6E, 0x20,
         0x74, 0x69, 0x67, 0x68, 0x74, 0x2C, 0x20, 0x79, 0x6F, 0x75, 0x6E, 0x67,
         0x20, 0x24, 0x63, 0x2C, 0x20, 0x62, 0x65, 0x63, 0x61, 0x75, 0x73, 0x65,
         0x20, 0x74, 0x68, 0x65, 0x72, 0x65, 0x20, 0x69, 0x73, 0x20, 0x77, 0x6F,
         0x72, 0x6B, 0x20, 0x74, 0x6F, 0x20, 0x64, 0x6F, 0x20, 0x68, 0x65, 0x72,
         0x65, 0x20, 0x69, 0x6E, 0x20, 0x4E, 0x6F, 0x72, 0x74, 0x68, 0x73, 0x68,
         0x69, 0x72, 0x65, 0x2E, 0x24, 0x42, 0x24, 0x42, 0x41, 0x6E, 0x64, 0x20,
         0x49, 0x20, 0x64, 0x6F, 0x6E, 0x27, 0x74, 0x20, 0x6D, 0x65, 0x61, 0x6E,
         0x20, 0x66, 0x61, 0x72, 0x6D, 0x69, 0x6E, 0x67, 0x2E, 0x24, 0x42, 0x24,
         0x42, 0x54, 0x68, 0x65, 0x20, 0x53, 0x74, 0x6F, 0x72, 0x6D, 0x77, 0x69,
         0x6E, 0x64, 0x20, 0x67, 0x75, 0x61, 0x72, 0x64, 0x73, 0x20, 0x61, 0x72,
         0x65, 0x20, 0x68, 0x61, 0x72, 0x64, 0x20, 0x70, 0x72, 0x65, 0x73, 0x73,
         0x65, 0x64, 0x20, 0x74, 0x6F, 0x20, 0x6B, 0x65, 0x65, 0x70, 0x20, 0x74,
         0x68, 0x65, 0x20, 0x70, 0x65, 0x61, 0x63, 0x65, 0x20, 0x68, 0x65, 0x72,
         0x65, 0x2C, 0x20, 0x77, 0x69, 0x74, 0x68, 0x20, 0x73, 0x6F, 0x20, 0x6D,
         0x61, 0x6E, 0x79, 0x20, 0x6F, 0x66, 0x20, 0x75, 0x73, 0x20, 0x69, 0x6E,
         0x20, 0x64, 0x69, 0x73, 0x74, 0x61, 0x6E, 0x74, 0x20, 0x6C, 0x61, 0x6E,
         0x64, 0x73, 0x20, 0x61, 0x6E, 0x64, 0x20, 0x73, 0x6F, 0x20, 0x6D, 0x61,
         0x6E, 0x79, 0x20, 0x74, 0x68, 0x72, 0x65, 0x61, 0x74, 0x73, 0x20, 0x70,
         0x72, 0x65, 0x73, 0x73, 0x69, 0x6E, 0x67, 0x20, 0x63, 0x6C, 0x6F, 0x73,
         0x65, 0x2E, 0x20, 0x20, 0x41, 0x6E, 0x64, 0x20, 0x73, 0x6F, 0x20, 0x77,
         0x65, 0x27, 0x72, 0x65, 0x20, 0x65, 0x6E, 0x6C, 0x69, 0x73, 0x74, 0x69,
         0x6E, 0x67, 0x20, 0x74, 0x68, 0x65, 0x20, 0x61, 0x69, 0x64, 0x20, 0x6F,
         0x66, 0x20, 0x61, 0x6E, 0x79, 0x6F, 0x6E, 0x65, 0x20, 0x77, 0x69, 0x6C,
         0x6C, 0x69, 0x6E, 0x67, 0x20, 0x74, 0x6F, 0x20, 0x64, 0x65, 0x66, 0x65,
         0x6E, 0x64, 0x20, 0x74, 0x68, 0x65, 0x69, 0x72, 0x20, 0x68, 0x6F, 0x6D,
         0x65, 0x2E, 0x20, 0x20, 0x41, 0x6E, 0x64, 0x20, 0x74, 0x68, 0x65, 0x69,
         0x72, 0x20, 0x61, 0x6C, 0x6C, 0x69, 0x61, 0x6E, 0x63, 0x65, 0x2E, 0x24,
         0x42, 0x24, 0x42, 0x49, 0x66, 0x20, 0x79, 0x6F, 0x75, 0x27, 0x72, 0x65,
         0x20, 0x68, 0x65, 0x72, 0x65, 0x20, 0x74, 0x6F, 0x20, 0x61, 0x6E, 0x73,
         0x77, 0x65, 0x72, 0x20, 0x74, 0x68, 0x65, 0x20, 0x63, 0x61, 0x6C, 0x6C,
         0x2C, 0x20, 0x74, 0x68, 0x65, 0x6E, 0x20, 0x73, 0x70, 0x65, 0x61, 0x6B,
         0x20, 0x77, 0x69, 0x74, 0x68, 0x20, 0x6D, 0x79, 0x20, 0x73, 0x75, 0x70,
         0x65, 0x72, 0x69, 0x6F, 0x72, 0x2C, 0x20, 0x4D, 0x61, 0x72, 0x73, 0x68,
         0x61, 0x6C, 0x20, 0x4D, 0x63, 0x42, 0x72, 0x69, 0x64, 0x65, 0x2E, 0x20,
         0x20, 0x48, 0x65, 0x27, 0x73, 0x20, 0x69, 0x6E, 0x73, 0x69, 0x64, 0x65,
         0x20, 0x74, 0x68, 0x65, 0x20, 0x61, 0x62, 0x62, 0x65, 0x79, 0x20, 0x62,
         0x65, 0x68, 0x69, 0x6E, 0x64, 0x20, 0x6D, 0x65, 0x2E, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_QUEST_QUERY_RESPONSE {
        SMSG_QUEST_QUERY_RESPONSE {
            quest_id: 0x30F,
            quest_method: 0x2,
            quest_level: Level::try_from(0x1).unwrap(),
            zone_or_sort: 0x9,
            quest_type: 0x0,
            reputation_objective_faction: Faction::None,
            reputation_objective_value: 0x0,
            required_opposite_faction: Faction::None,
            required_opposite_reputation_value: 0x0,
            next_quest_in_chain: 0x7,
            money_reward: Gold::try_from(0x0).unwrap(),
            max_level_money_reward: Gold::try_from(0x1E).unwrap(),
            reward_spell: 0x0,
            source_item_id: 0x0,
            quest_flags: 0x8,
            rewards: [
                QuestItemReward {
                    item: 0x0,
                    item_count: 0x0,
                },
                QuestItemReward {
                    item: 0x0,
                    item_count: 0x0,
                },
                QuestItemReward {
                    item: 0x0,
                    item_count: 0x0,
                },
                QuestItemReward {
                    item: 0x0,
                    item_count: 0x0,
                },
            ],
            choice_rewards: [
                QuestItemReward {
                    item: 0x0,
                    item_count: 0x0,
                },
                QuestItemReward {
                    item: 0x0,
                    item_count: 0x0,
                },
                QuestItemReward {
                    item: 0x0,
                    item_count: 0x0,
                },
                QuestItemReward {
                    item: 0x0,
                    item_count: 0x0,
                },
                QuestItemReward {
                    item: 0x0,
                    item_count: 0x0,
                },
                QuestItemReward {
                    item: 0x0,
                    item_count: 0x0,
                },
            ],
            point_map_id: 0x0,
            position: Vector2d {
                x: 0_f32,
                y: 0_f32,
            },
            point_opt: 0x0,
            title: String::from("A Threat Within"),
            objective_text: String::from("Speak with Marshal McBride."),
            details: String::from("I hope you strapped your belt on tight, young $c, because there is work to do here in Northshire.$B$BAnd I don't mean farming.$B$BThe Stormwind guards are hard pressed to keep the peace here, with so many of us in distant lands and so many threats pressing close.  And so we're enlisting the aid of anyone willing to defend their home.  And their alliance.$B$BIf you're here to answer the call, then speak with my superior, Marshal McBride.  He's inside the abbey behind me."),
            end_text: String::from(""),
            objectives: [
                QuestObjective {
                    creature_id: 0x0,
                    kill_count: 0x0,
                    required_item_id: 0x0,
                    required_item_count: 0x0,
                },
                QuestObjective {
                    creature_id: 0x0,
                    kill_count: 0x0,
                    required_item_id: 0x0,
                    required_item_count: 0x0,
                },
                QuestObjective {
                    creature_id: 0x0,
                    kill_count: 0x0,
                    required_item_id: 0x0,
                    required_item_count: 0x0,
                },
                QuestObjective {
                    creature_id: 0x0,
                    kill_count: 0x0,
                    required_item_id: 0x0,
                    required_item_count: 0x0,
                },
            ],
            objective_texts: [ "".to_string(), "".to_string(), "".to_string(), "".to_string(), ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_quest_query_response.wowm` line 153.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_quest_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUEST_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUEST_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_quest_query_response.wowm` line 153.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_quest_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUEST_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUEST_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/quest/smsg_quest_query_response.wowm` line 153.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_quest_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_QUEST_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_QUEST_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

