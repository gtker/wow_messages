/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/social/smsg_party_command_result.wowm:15`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/social/smsg_party_command_result.wowm#L15):
/// ```text
/// enum PartyResult : u8 {
///     SUCCESS = 0;
///     BAD_PLAYER_NAME = 1;
///     TARGET_NOT_IN_GROUP = 2;
///     TARGET_NOT_IN_INSTANCE = 3;
///     GROUP_FULL = 4;
///     ALREADY_IN_GROUP = 5;
///     NOT_IN_GROUP = 6;
///     NOT_LEADER = 7;
///     PLAYER_WRONG_FACTION = 8;
///     IGNORING_YOU = 9;
///     LFG_PENDING = 12;
///     INVITE_RESTRICTED = 13;
///     UNKNOWN_REALM = 15;
///     NO_PARTY_SERVER = 16;
///     PARTY_BUSY = 17;
///     TARGET_AMBIGUOUS = 18;
///     LFG_INVITE_RAID_LOCKED = 19;
///     LFG_BOOT_LIMIT = 20;
///     LFG_BOOT_COOLDOWN_S = 21;
///     LFG_BOOT_IN_PROGRESS = 22;
///     LFG_BOOT_TOO_FEW_PLAYERS = 23;
///     LFG_BOOT_NOT_ELIGIBLE_S = 24;
///     DISALLOWED_BY_LEVEL = 25;
///     LFG_BOOT_IN_COMBAT = 26;
///     KICK_REASON_NEEDED = 27;
///     LFG_BOOT_DUNGEON_COMPLETE = 28;
///     LFG_BOOT_LOOT_ROLLS = 29;
///     LFG_TELEPORT_IN_COMBAT = 30;
/// }
/// ```
#[derive(Debug, Default, PartialEq, Eq, Hash, Ord, PartialOrd, Copy, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum PartyResult {
    #[default]
    Success,
    BadPlayerName,
    TargetNotInGroup,
    TargetNotInInstance,
    GroupFull,
    AlreadyInGroup,
    NotInGroup,
    NotLeader,
    PlayerWrongFaction,
    IgnoringYou,
    LfgPending,
    InviteRestricted,
    UnknownRealm,
    NoPartyServer,
    PartyBusy,
    TargetAmbiguous,
    LfgInviteRaidLocked,
    LfgBootLimit,
    LfgBootCooldownS,
    LfgBootInProgress,
    LfgBootTooFewPlayers,
    LfgBootNotEligibleS,
    DisallowedByLevel,
    LfgBootInCombat,
    KickReasonNeeded,
    LfgBootDungeonComplete,
    LfgBootLootRolls,
    LfgTeleportInCombat,
}

impl PartyResult {
    pub const fn as_int(&self) -> u8 {
        match self {
            Self::Success => 0x0,
            Self::BadPlayerName => 0x1,
            Self::TargetNotInGroup => 0x2,
            Self::TargetNotInInstance => 0x3,
            Self::GroupFull => 0x4,
            Self::AlreadyInGroup => 0x5,
            Self::NotInGroup => 0x6,
            Self::NotLeader => 0x7,
            Self::PlayerWrongFaction => 0x8,
            Self::IgnoringYou => 0x9,
            Self::LfgPending => 0xc,
            Self::InviteRestricted => 0xd,
            Self::UnknownRealm => 0xf,
            Self::NoPartyServer => 0x10,
            Self::PartyBusy => 0x11,
            Self::TargetAmbiguous => 0x12,
            Self::LfgInviteRaidLocked => 0x13,
            Self::LfgBootLimit => 0x14,
            Self::LfgBootCooldownS => 0x15,
            Self::LfgBootInProgress => 0x16,
            Self::LfgBootTooFewPlayers => 0x17,
            Self::LfgBootNotEligibleS => 0x18,
            Self::DisallowedByLevel => 0x19,
            Self::LfgBootInCombat => 0x1a,
            Self::KickReasonNeeded => 0x1b,
            Self::LfgBootDungeonComplete => 0x1c,
            Self::LfgBootLootRolls => 0x1d,
            Self::LfgTeleportInCombat => 0x1e,
        }
    }

    pub const fn variants() -> [Self; 28] {
        [
            Self::Success,
            Self::BadPlayerName,
            Self::TargetNotInGroup,
            Self::TargetNotInInstance,
            Self::GroupFull,
            Self::AlreadyInGroup,
            Self::NotInGroup,
            Self::NotLeader,
            Self::PlayerWrongFaction,
            Self::IgnoringYou,
            Self::LfgPending,
            Self::InviteRestricted,
            Self::UnknownRealm,
            Self::NoPartyServer,
            Self::PartyBusy,
            Self::TargetAmbiguous,
            Self::LfgInviteRaidLocked,
            Self::LfgBootLimit,
            Self::LfgBootCooldownS,
            Self::LfgBootInProgress,
            Self::LfgBootTooFewPlayers,
            Self::LfgBootNotEligibleS,
            Self::DisallowedByLevel,
            Self::LfgBootInCombat,
            Self::KickReasonNeeded,
            Self::LfgBootDungeonComplete,
            Self::LfgBootLootRolls,
            Self::LfgTeleportInCombat,
        ]
    }

    pub const fn from_int(value: u8) -> Result<Self, crate::errors::EnumError> {
        match value {
            0 => Ok(Self::Success),
            1 => Ok(Self::BadPlayerName),
            2 => Ok(Self::TargetNotInGroup),
            3 => Ok(Self::TargetNotInInstance),
            4 => Ok(Self::GroupFull),
            5 => Ok(Self::AlreadyInGroup),
            6 => Ok(Self::NotInGroup),
            7 => Ok(Self::NotLeader),
            8 => Ok(Self::PlayerWrongFaction),
            9 => Ok(Self::IgnoringYou),
            12 => Ok(Self::LfgPending),
            13 => Ok(Self::InviteRestricted),
            15 => Ok(Self::UnknownRealm),
            16 => Ok(Self::NoPartyServer),
            17 => Ok(Self::PartyBusy),
            18 => Ok(Self::TargetAmbiguous),
            19 => Ok(Self::LfgInviteRaidLocked),
            20 => Ok(Self::LfgBootLimit),
            21 => Ok(Self::LfgBootCooldownS),
            22 => Ok(Self::LfgBootInProgress),
            23 => Ok(Self::LfgBootTooFewPlayers),
            24 => Ok(Self::LfgBootNotEligibleS),
            25 => Ok(Self::DisallowedByLevel),
            26 => Ok(Self::LfgBootInCombat),
            27 => Ok(Self::KickReasonNeeded),
            28 => Ok(Self::LfgBootDungeonComplete),
            29 => Ok(Self::LfgBootLootRolls),
            30 => Ok(Self::LfgTeleportInCombat),
            v => Err(crate::errors::EnumError::new(NAME, v as i128),)
        }
    }
}

#[cfg(feature = "print-testcase")]
impl PartyResult {
    pub const fn as_test_case_value(&self) -> &'static str {
        match self {
            Self::Success => "SUCCESS",
            Self::BadPlayerName => "BAD_PLAYER_NAME",
            Self::TargetNotInGroup => "TARGET_NOT_IN_GROUP",
            Self::TargetNotInInstance => "TARGET_NOT_IN_INSTANCE",
            Self::GroupFull => "GROUP_FULL",
            Self::AlreadyInGroup => "ALREADY_IN_GROUP",
            Self::NotInGroup => "NOT_IN_GROUP",
            Self::NotLeader => "NOT_LEADER",
            Self::PlayerWrongFaction => "PLAYER_WRONG_FACTION",
            Self::IgnoringYou => "IGNORING_YOU",
            Self::LfgPending => "LFG_PENDING",
            Self::InviteRestricted => "INVITE_RESTRICTED",
            Self::UnknownRealm => "UNKNOWN_REALM",
            Self::NoPartyServer => "NO_PARTY_SERVER",
            Self::PartyBusy => "PARTY_BUSY",
            Self::TargetAmbiguous => "TARGET_AMBIGUOUS",
            Self::LfgInviteRaidLocked => "LFG_INVITE_RAID_LOCKED",
            Self::LfgBootLimit => "LFG_BOOT_LIMIT",
            Self::LfgBootCooldownS => "LFG_BOOT_COOLDOWN_S",
            Self::LfgBootInProgress => "LFG_BOOT_IN_PROGRESS",
            Self::LfgBootTooFewPlayers => "LFG_BOOT_TOO_FEW_PLAYERS",
            Self::LfgBootNotEligibleS => "LFG_BOOT_NOT_ELIGIBLE_S",
            Self::DisallowedByLevel => "DISALLOWED_BY_LEVEL",
            Self::LfgBootInCombat => "LFG_BOOT_IN_COMBAT",
            Self::KickReasonNeeded => "KICK_REASON_NEEDED",
            Self::LfgBootDungeonComplete => "LFG_BOOT_DUNGEON_COMPLETE",
            Self::LfgBootLootRolls => "LFG_BOOT_LOOT_ROLLS",
            Self::LfgTeleportInCombat => "LFG_TELEPORT_IN_COMBAT",
        }
    }

}

const NAME: &str = "PartyResult";

impl std::fmt::Display for PartyResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Success => "Success",
            Self::BadPlayerName => "BadPlayerName",
            Self::TargetNotInGroup => "TargetNotInGroup",
            Self::TargetNotInInstance => "TargetNotInInstance",
            Self::GroupFull => "GroupFull",
            Self::AlreadyInGroup => "AlreadyInGroup",
            Self::NotInGroup => "NotInGroup",
            Self::NotLeader => "NotLeader",
            Self::PlayerWrongFaction => "PlayerWrongFaction",
            Self::IgnoringYou => "IgnoringYou",
            Self::LfgPending => "LfgPending",
            Self::InviteRestricted => "InviteRestricted",
            Self::UnknownRealm => "UnknownRealm",
            Self::NoPartyServer => "NoPartyServer",
            Self::PartyBusy => "PartyBusy",
            Self::TargetAmbiguous => "TargetAmbiguous",
            Self::LfgInviteRaidLocked => "LfgInviteRaidLocked",
            Self::LfgBootLimit => "LfgBootLimit",
            Self::LfgBootCooldownS => "LfgBootCooldownS",
            Self::LfgBootInProgress => "LfgBootInProgress",
            Self::LfgBootTooFewPlayers => "LfgBootTooFewPlayers",
            Self::LfgBootNotEligibleS => "LfgBootNotEligibleS",
            Self::DisallowedByLevel => "DisallowedByLevel",
            Self::LfgBootInCombat => "LfgBootInCombat",
            Self::KickReasonNeeded => "KickReasonNeeded",
            Self::LfgBootDungeonComplete => "LfgBootDungeonComplete",
            Self::LfgBootLootRolls => "LfgBootLootRolls",
            Self::LfgTeleportInCombat => "LfgTeleportInCombat",
        })
    }
}

impl TryFrom<u8> for PartyResult {
    type Error = crate::errors::EnumError;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_int(value)
    }
}

impl TryFrom<u16> for PartyResult {
    type Error = crate::errors::EnumError;
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<u32> for PartyResult {
    type Error = crate::errors::EnumError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<u64> for PartyResult {
    type Error = crate::errors::EnumError;
    fn try_from(value: u64) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<i8> for PartyResult {
    type Error = crate::errors::EnumError;
    fn try_from(value: i8) -> Result<Self, Self::Error> {
        let v = u8::from_le_bytes(value.to_le_bytes());
        Self::from_int(v)
    }
}

impl TryFrom<i16> for PartyResult {
    type Error = crate::errors::EnumError;
    fn try_from(value: i16) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<i32> for PartyResult {
    type Error = crate::errors::EnumError;
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<i64> for PartyResult {
    type Error = crate::errors::EnumError;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<usize> for PartyResult {
    type Error = crate::errors::EnumError;
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value as i128))?
            .try_into()
    }
}

