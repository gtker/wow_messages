use std::io::{Read, Write};

use crate::Guid;
use crate::wrath::{
    DungeonDifficulty, GroupListMember, GroupListMemberStatus, GroupLootSetting, 
    GroupType, ItemQuality, RaidDifficulty,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/social/smsg_group_list.wowm:121`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/social/smsg_group_list.wowm#L121):
/// ```text
/// smsg SMSG_GROUP_LIST = 0x007D {
///     GroupType group_type;
///     u8 group_id;
///     u8 flags;
///     u8 roles;
///     if (group_type & LFG) {
///         u8 dungeon_save_status;
///         u32 dungeon_id;
///     }
///     Guid group;
///     u32 counter;
///     u32 amount_of_members;
///     GroupListMember[amount_of_members] members;
///     Guid leader;
///     optional group_not_empty {
///         GroupLootSetting loot_setting;
///         Guid master_loot;
///         ItemQuality loot_threshold;
///         DungeonDifficulty difficulty;
///         RaidDifficulty raid_difficulty;
///         Bool heroic;
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_GROUP_LIST {
    pub group_type: SMSG_GROUP_LIST_GroupType,
    pub group_id: u8,
    /// mangoszero/cmangos/vmangos: own flags (groupid | (assistant?0x80:0))
    pub flags: u8,
    pub roles: u8,
    pub group: Guid,
    /// azerothcore: 3.3, value increases every time this packet gets sent
    pub counter: u32,
    pub members: Vec<GroupListMember>,
    pub leader: Guid,
    pub group_not_empty: Option<SMSG_GROUP_LIST_group_not_empty>,
}

impl crate::private::Sealed for SMSG_GROUP_LIST {}
impl SMSG_GROUP_LIST {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(28..=16777215).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // group_type: GroupType
        let group_type = GroupType::new(crate::util::read_u8_le(&mut r)?);

        // group_id: u8
        let group_id = crate::util::read_u8_le(&mut r)?;

        // flags: u8
        let flags = crate::util::read_u8_le(&mut r)?;

        // roles: u8
        let roles = crate::util::read_u8_le(&mut r)?;

        let group_type_lfg = if group_type.is_lfg() {
            // dungeon_save_status: u8
            let dungeon_save_status = crate::util::read_u8_le(&mut r)?;

            // dungeon_id: u32
            let dungeon_id = crate::util::read_u32_le(&mut r)?;

            Some(SMSG_GROUP_LIST_GroupType_Lfg {
                dungeon_id,
                dungeon_save_status,
            })
        }
        else {
            None
        };

        // group: Guid
        let group = crate::util::read_guid(&mut r)?;

        // counter: u32
        let counter = crate::util::read_u32_le(&mut r)?;

        // amount_of_members: u32
        let amount_of_members = crate::util::read_u32_le(&mut r)?;

        // members: GroupListMember[amount_of_members]
        let members = {
            let mut members = Vec::with_capacity(amount_of_members as usize);

            let allocation_size = u64::from(amount_of_members) * 13;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE_WRATH {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_members {
                members.push(GroupListMember::read(&mut r)?);
            }
            members
        };

        // leader: Guid
        let leader = crate::util::read_guid(&mut r)?;

        let group_type = SMSG_GROUP_LIST_GroupType {
            inner: group_type.as_int(),
            lfg: group_type_lfg,
        };

        // optional group_not_empty
        let current_size = {
            group_type.size() // group_type: SMSG_GROUP_LIST_GroupType
            + 1 // group_id: u8
            + 1 // flags: u8
            + 1 // roles: u8
            + 8 // group: Guid
            + 4 // counter: u32
            + 4 // amount_of_members: u32
            + members.iter().fold(0, |acc, x| acc + x.size()) // members: GroupListMember[amount_of_members]
            + 8 // leader: Guid
        };
        let group_not_empty = if current_size < body_size as usize {
            // loot_setting: GroupLootSetting
            let loot_setting = crate::util::read_u8_le(&mut r)?.try_into()?;

            // master_loot: Guid
            let master_loot = crate::util::read_guid(&mut r)?;

            // loot_threshold: ItemQuality
            let loot_threshold = crate::util::read_u8_le(&mut r)?.try_into()?;

            // difficulty: DungeonDifficulty
            let difficulty = crate::util::read_u8_le(&mut r)?.try_into()?;

            // raid_difficulty: RaidDifficulty
            let raid_difficulty = crate::util::read_u8_le(&mut r)?.try_into()?;

            // heroic: Bool
            let heroic = crate::util::read_bool_u8(&mut r)?;

            Some(SMSG_GROUP_LIST_group_not_empty {
                loot_setting,
                master_loot,
                loot_threshold,
                difficulty,
                raid_difficulty,
                heroic,
            })
        } else {
            None
        };

        Ok(Self {
            group_type,
            group_id,
            flags,
            roles,
            group,
            counter,
            members,
            leader,
            group_not_empty,
        })
    }

}

impl crate::Message for SMSG_GROUP_LIST {
    const OPCODE: u32 = 0x007d;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_GROUP_LIST"
    }

    #[cfg(feature = "print-testcase")]
    fn to_test_case_string(&self) -> Option<String> {
        use std::fmt::Write;
        use crate::traits::Message;

        let mut s = String::new();

        writeln!(s, "test SMSG_GROUP_LIST {{").unwrap();
        // Members
        writeln!(s, "    group_type = {};", GroupType::new(self.group_type.as_int()).as_test_case_value()).unwrap();
        writeln!(s, "    group_id = {};", self.group_id).unwrap();
        writeln!(s, "    flags = {};", self.flags).unwrap();
        writeln!(s, "    roles = {};", self.roles).unwrap();
        if let Some(if_statement) = &self.group_type.get_lfg() {
            writeln!(s, "    dungeon_save_status = {};", if_statement.dungeon_save_status).unwrap();
            writeln!(s, "    dungeon_id = {};", if_statement.dungeon_id).unwrap();
        }

        writeln!(s, "    group = {};", self.group.guid()).unwrap();
        writeln!(s, "    counter = {};", self.counter).unwrap();
        writeln!(s, "    amount_of_members = {};", self.members.len()).unwrap();
        writeln!(s, "    members = [").unwrap();
        for v in self.members.as_slice() {
            writeln!(s, "        {{").unwrap();
            // Members
            writeln!(s, "            name = \"{}\";", v.name).unwrap();
            writeln!(s, "            guid = {};", v.guid.guid()).unwrap();
            writeln!(s, "            status = {};", v.status.as_test_case_value()).unwrap();
            writeln!(s, "            group_id = {};", v.group_id).unwrap();
            writeln!(s, "            flags = {};", v.flags).unwrap();
            writeln!(s, "            lfg_roles = {};", v.lfg_roles).unwrap();

            writeln!(s, "        }},").unwrap();
        }
        writeln!(s, "    ];").unwrap();
        writeln!(s, "    leader = {};", self.leader.guid()).unwrap();
        if let Some(group_not_empty) = &self.group_not_empty {
            writeln!(s, "    loot_setting = {};", group_not_empty.loot_setting.as_test_case_value()).unwrap();
            writeln!(s, "    master_loot = {};", group_not_empty.master_loot.guid()).unwrap();
            writeln!(s, "    loot_threshold = {};", group_not_empty.loot_threshold.as_test_case_value()).unwrap();
            writeln!(s, "    difficulty = {};", group_not_empty.difficulty.as_test_case_value()).unwrap();
            writeln!(s, "    raid_difficulty = {};", group_not_empty.raid_difficulty.as_test_case_value()).unwrap();
            writeln!(s, "    heroic = {};", if group_not_empty.heroic { "TRUE" } else { "FALSE" }).unwrap();
        }

        writeln!(s, "}} [").unwrap();

        let [a, b] = (u16::try_from(self.size() + 2).unwrap()).to_be_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* size */").unwrap();
        let [a, b] = 125_u16.to_le_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* opcode */").unwrap();
        let mut bytes: Vec<u8> = Vec::new();
        self.write_into_vec(&mut bytes).unwrap();
        let mut bytes = bytes.into_iter();

        crate::util::write_bytes(&mut s, &mut bytes, 1, "group_type", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, 1, "group_id", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, 1, "flags", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, 1, "roles", "    ");
        if let Some(if_statement) = &self.group_type.get_lfg() {
            crate::util::write_bytes(&mut s, &mut bytes, 1, "dungeon_save_status", "    ");
            crate::util::write_bytes(&mut s, &mut bytes, 4, "dungeon_id", "    ");
        }

        crate::util::write_bytes(&mut s, &mut bytes, 8, "group", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, 4, "counter", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, 4, "amount_of_members", "    ");
        if !self.members.is_empty() {
            writeln!(s, "    /* members: GroupListMember[amount_of_members] start */").unwrap();
            for (i, v) in self.members.iter().enumerate() {
                writeln!(s, "    /* members: GroupListMember[amount_of_members] {i} start */").unwrap();
                crate::util::write_bytes(&mut s, &mut bytes, v.name.len() + 1, "name", "        ");
                crate::util::write_bytes(&mut s, &mut bytes, 8, "guid", "        ");
                crate::util::write_bytes(&mut s, &mut bytes, 1, "status", "        ");
                crate::util::write_bytes(&mut s, &mut bytes, 1, "group_id", "        ");
                crate::util::write_bytes(&mut s, &mut bytes, 1, "flags", "        ");
                crate::util::write_bytes(&mut s, &mut bytes, 1, "lfg_roles", "        ");
                writeln!(s, "    /* members: GroupListMember[amount_of_members] {i} end */").unwrap();
            }
            writeln!(s, "    /* members: GroupListMember[amount_of_members] end */").unwrap();
        }
        crate::util::write_bytes(&mut s, &mut bytes, 8, "leader", "    ");
        if let Some(group_not_empty) = &self.group_not_empty {
            crate::util::write_bytes(&mut s, &mut bytes, 1, "loot_setting", "    ");
            crate::util::write_bytes(&mut s, &mut bytes, 8, "master_loot", "    ");
            crate::util::write_bytes(&mut s, &mut bytes, 1, "loot_threshold", "    ");
            crate::util::write_bytes(&mut s, &mut bytes, 1, "difficulty", "    ");
            crate::util::write_bytes(&mut s, &mut bytes, 1, "raid_difficulty", "    ");
            crate::util::write_bytes(&mut s, &mut bytes, 1, "heroic", "    ");
        }


        writeln!(s, "] {{").unwrap();
        writeln!(s, "    versions = \"{}\";", std::env::var("WOWM_TEST_CASE_WORLD_VERSION").unwrap_or("3.3.5".to_string())).unwrap();
        writeln!(s, "}}\n").unwrap();

        Some(s)
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // group_type: GroupType
        w.write_all(&(self.group_type.as_int().to_le_bytes()))?;

        // group_id: u8
        w.write_all(&self.group_id.to_le_bytes())?;

        // flags: u8
        w.write_all(&self.flags.to_le_bytes())?;

        // roles: u8
        w.write_all(&self.roles.to_le_bytes())?;

        if let Some(if_statement) = &self.group_type.lfg {
            // dungeon_save_status: u8
            w.write_all(&if_statement.dungeon_save_status.to_le_bytes())?;

            // dungeon_id: u32
            w.write_all(&if_statement.dungeon_id.to_le_bytes())?;

        }

        // group: Guid
        w.write_all(&self.group.guid().to_le_bytes())?;

        // counter: u32
        w.write_all(&self.counter.to_le_bytes())?;

        // amount_of_members: u32
        w.write_all(&(self.members.len() as u32).to_le_bytes())?;

        // members: GroupListMember[amount_of_members]
        for i in self.members.iter() {
            i.write_into_vec(&mut w)?;
        }

        // leader: Guid
        w.write_all(&self.leader.guid().to_le_bytes())?;

        // optional group_not_empty
        if let Some(v) = &self.group_not_empty {
            // loot_setting: GroupLootSetting
            w.write_all(&(v.loot_setting.as_int().to_le_bytes()))?;

            // master_loot: Guid
            w.write_all(&v.master_loot.guid().to_le_bytes())?;

            // loot_threshold: ItemQuality
            w.write_all(&(v.loot_threshold.as_int().to_le_bytes()))?;

            // difficulty: DungeonDifficulty
            w.write_all(&(v.difficulty.as_int().to_le_bytes()))?;

            // raid_difficulty: RaidDifficulty
            w.write_all(&(v.raid_difficulty.as_int().to_le_bytes()))?;

            // heroic: Bool
            w.write_all(u8::from(v.heroic).to_le_bytes().as_slice())?;

        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(125, "SMSG_GROUP_LIST", body_size, a))
    }

}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_GROUP_LIST {}

impl SMSG_GROUP_LIST {
    pub(crate) fn size(&self) -> usize {
        self.group_type.size() // group_type: SMSG_GROUP_LIST_GroupType
        + 1 // group_id: u8
        + 1 // flags: u8
        + 1 // roles: u8
        + 8 // group: Guid
        + 4 // counter: u32
        + 4 // amount_of_members: u32
        + self.members.iter().fold(0, |acc, x| acc + x.size()) // members: GroupListMember[amount_of_members]
        + 8 // leader: Guid
        + if let Some(group_not_empty) = &self.group_not_empty {
            1 // loot_setting: GroupLootSetting
            + 8 // master_loot: Guid
            + 1 // loot_threshold: ItemQuality
            + 1 // difficulty: DungeonDifficulty
            + 1 // raid_difficulty: RaidDifficulty
            + 1 // heroic: Bool
        } else {
            0
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_GROUP_LIST_GroupType {
    inner: u8,
    lfg: Option<SMSG_GROUP_LIST_GroupType_Lfg>,
}

impl SMSG_GROUP_LIST_GroupType {
    pub const fn new(inner: u8, lfg: Option<SMSG_GROUP_LIST_GroupType_Lfg>,) -> Self {
        Self {
            inner,
            lfg, 
        }
    }

    pub const fn empty() -> Self {
        Self {
            inner: 0,
            lfg: None,
        }
    }

    pub const fn is_empty(&self) -> bool {
        self.inner == 0
        && self.lfg.is_none()
    }

    pub const fn new_bg() -> Self {
        Self {
            inner: GroupType::BG,
            lfg: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_bg(mut self) -> Self {
        self.inner |= GroupType::BG;
        self
    }

    pub const fn get_bg(&self) -> bool {
        (self.inner & GroupType::BG) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_bg(mut self) -> Self {
        self.inner &= GroupType::BG.reverse_bits();
        self
    }

    pub const fn new_raid() -> Self {
        Self {
            inner: GroupType::RAID,
            lfg: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_raid(mut self) -> Self {
        self.inner |= GroupType::RAID;
        self
    }

    pub const fn get_raid(&self) -> bool {
        (self.inner & GroupType::RAID) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_raid(mut self) -> Self {
        self.inner &= GroupType::RAID.reverse_bits();
        self
    }

    pub const fn new_bg_raid() -> Self {
        Self {
            inner: GroupType::BG_RAID,
            lfg: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_bg_raid(mut self) -> Self {
        self.inner |= GroupType::BG_RAID;
        self
    }

    pub const fn get_bg_raid(&self) -> bool {
        (self.inner & GroupType::BG_RAID) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_bg_raid(mut self) -> Self {
        self.inner &= GroupType::BG_RAID.reverse_bits();
        self
    }

    pub const fn new_lfg_restricted() -> Self {
        Self {
            inner: GroupType::LFG_RESTRICTED,
            lfg: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_lfg_restricted(mut self) -> Self {
        self.inner |= GroupType::LFG_RESTRICTED;
        self
    }

    pub const fn get_lfg_restricted(&self) -> bool {
        (self.inner & GroupType::LFG_RESTRICTED) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_lfg_restricted(mut self) -> Self {
        self.inner &= GroupType::LFG_RESTRICTED.reverse_bits();
        self
    }

    pub const fn new_lfg(lfg: SMSG_GROUP_LIST_GroupType_Lfg) -> Self {
        Self {
            inner: GroupType::LFG,
            lfg: Some(lfg),
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_lfg(mut self, lfg: SMSG_GROUP_LIST_GroupType_Lfg) -> Self {
        self.inner |= GroupType::LFG;
        self.lfg = Some(lfg);
        self
    }

    pub const fn get_lfg(&self) -> Option<&SMSG_GROUP_LIST_GroupType_Lfg> {
        self.lfg.as_ref()
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_lfg(mut self) -> Self {
        self.inner &= GroupType::LFG.reverse_bits();
        self.lfg = None;
        self
    }

    pub(crate) const fn as_int(&self) -> u8 {
        self.inner
    }

}
impl SMSG_GROUP_LIST_GroupType {
    pub(crate) const fn size(&self) -> usize {
        1 // inner
        + {
            if let Some(s) = &self.lfg {
                5
            } else {
                0
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_GROUP_LIST_GroupType_Lfg {
    pub dungeon_id: u32,
    pub dungeon_save_status: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_GROUP_LIST_group_not_empty {
    pub loot_setting: GroupLootSetting,
    pub master_loot: Guid,
    pub loot_threshold: ItemQuality,
    pub difficulty: DungeonDifficulty,
    pub raid_difficulty: RaidDifficulty,
    pub heroic: bool,
}

