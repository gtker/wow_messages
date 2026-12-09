use std::io::{Read, Write};

use crate::Guid;
use crate::shared::level_vanilla_tbc_wrath::Level;
use crate::vanilla::{
    Area, Class, FriendResult,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/social/smsg_friend_status.wowm:33`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/social/smsg_friend_status.wowm#L33):
/// ```text
/// smsg SMSG_FRIEND_STATUS = 0x0068 {
///     FriendResult result;
///     Guid guid;
///     if (result == ADDED_ONLINE
///         || result == ADDED_OFFLINE) {
///         u8 status;
///         (u32)Area area;
///         Level32 level;
///         (u32)Class class;
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_FRIEND_STATUS {
    pub result: SMSG_FRIEND_STATUS_FriendResult,
    pub guid: Guid,
}

impl crate::private::Sealed for SMSG_FRIEND_STATUS {}
impl SMSG_FRIEND_STATUS {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(9..=22).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // result: FriendResult
        let result = crate::util::read_u8_le(&mut r)?.try_into()?;

        // guid: Guid
        let guid = crate::util::read_guid(&mut r)?;

        let result_if = match result {
            FriendResult::DbError => SMSG_FRIEND_STATUS_FriendResult::DbError,
            FriendResult::ListFull => SMSG_FRIEND_STATUS_FriendResult::ListFull,
            FriendResult::Online => SMSG_FRIEND_STATUS_FriendResult::Online,
            FriendResult::Offline => SMSG_FRIEND_STATUS_FriendResult::Offline,
            FriendResult::NotFound => SMSG_FRIEND_STATUS_FriendResult::NotFound,
            FriendResult::Removed => SMSG_FRIEND_STATUS_FriendResult::Removed,
            FriendResult::AddedOnline => {
                // status: u8
                let status = crate::util::read_u8_le(&mut r)?;

                // area: Area
                let area = (crate::util::read_u32_le(&mut r)? as u16).try_into()?;

                // level: Level32
                let level = Level::new(crate::util::read_u32_le(&mut r)? as u8);

                // class: Class
                let class = (crate::util::read_u32_le(&mut r)? as u8).try_into()?;

                SMSG_FRIEND_STATUS_FriendResult::AddedOnline {
                    area,
                    class,
                    level,
                    status,
                }
            }
            FriendResult::AddedOffline => {
                // status: u8
                let status = crate::util::read_u8_le(&mut r)?;

                // area: Area
                let area = (crate::util::read_u32_le(&mut r)? as u16).try_into()?;

                // level: Level32
                let level = Level::new(crate::util::read_u32_le(&mut r)? as u8);

                // class: Class
                let class = (crate::util::read_u32_le(&mut r)? as u8).try_into()?;

                SMSG_FRIEND_STATUS_FriendResult::AddedOffline {
                    area,
                    class,
                    level,
                    status,
                }
            }
            FriendResult::Already => SMSG_FRIEND_STATUS_FriendResult::Already,
            FriendResult::SelfX => SMSG_FRIEND_STATUS_FriendResult::SelfX,
            FriendResult::Enemy => SMSG_FRIEND_STATUS_FriendResult::Enemy,
            FriendResult::IgnoreFull => SMSG_FRIEND_STATUS_FriendResult::IgnoreFull,
            FriendResult::IgnoreSelf => SMSG_FRIEND_STATUS_FriendResult::IgnoreSelf,
            FriendResult::IgnoreNotFound => SMSG_FRIEND_STATUS_FriendResult::IgnoreNotFound,
            FriendResult::IgnoreAlready => SMSG_FRIEND_STATUS_FriendResult::IgnoreAlready,
            FriendResult::IgnoreAdded => SMSG_FRIEND_STATUS_FriendResult::IgnoreAdded,
            FriendResult::IgnoreRemoved => SMSG_FRIEND_STATUS_FriendResult::IgnoreRemoved,
            FriendResult::IgnoreAmbiguous => SMSG_FRIEND_STATUS_FriendResult::IgnoreAmbiguous,
            FriendResult::MuteFull => SMSG_FRIEND_STATUS_FriendResult::MuteFull,
            FriendResult::MuteSelf => SMSG_FRIEND_STATUS_FriendResult::MuteSelf,
            FriendResult::MuteNotFound => SMSG_FRIEND_STATUS_FriendResult::MuteNotFound,
            FriendResult::MuteAlready => SMSG_FRIEND_STATUS_FriendResult::MuteAlready,
            FriendResult::MuteAdded => SMSG_FRIEND_STATUS_FriendResult::MuteAdded,
            FriendResult::MuteRemoved => SMSG_FRIEND_STATUS_FriendResult::MuteRemoved,
            FriendResult::MuteAmbiguous => SMSG_FRIEND_STATUS_FriendResult::MuteAmbiguous,
            FriendResult::Unknown19 => SMSG_FRIEND_STATUS_FriendResult::Unknown19,
            FriendResult::Unknown20 => SMSG_FRIEND_STATUS_FriendResult::Unknown20,
        };

        Ok(Self {
            result: result_if,
            guid,
        })
    }

}

impl crate::Message for SMSG_FRIEND_STATUS {
    const OPCODE: u32 = 0x0068;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_FRIEND_STATUS"
    }

    #[cfg(feature = "print-testcase")]
    fn to_test_case_string(&self) -> Option<String> {
        use std::fmt::Write;
        use crate::traits::Message;

        let mut s = String::new();

        writeln!(s, "test SMSG_FRIEND_STATUS {{").unwrap();
        // Members
        writeln!(s, "    result = {};", FriendResult::try_from(self.result.as_int()).unwrap().as_test_case_value()).unwrap();
        writeln!(s, "    guid = {};", self.guid.guid()).unwrap();
        match &self.result {
            crate::vanilla::SMSG_FRIEND_STATUS_FriendResult::AddedOnline {
                area,
                class,
                level,
                status,
            } => {
                writeln!(s, "    status = {};", status).unwrap();
                writeln!(s, "    area = {};", area.as_test_case_value()).unwrap();
                writeln!(s, "    level = {};", level.as_int()).unwrap();
                writeln!(s, "    class = {};", class.as_test_case_value()).unwrap();
            }
            crate::vanilla::SMSG_FRIEND_STATUS_FriendResult::AddedOffline {
                area,
                class,
                level,
                status,
            } => {
                writeln!(s, "    status = {};", status).unwrap();
                writeln!(s, "    area = {};", area.as_test_case_value()).unwrap();
                writeln!(s, "    level = {};", level.as_int()).unwrap();
                writeln!(s, "    class = {};", class.as_test_case_value()).unwrap();
            }
            _ => {}
        }


        writeln!(s, "}} [").unwrap();

        let [a, b] = (u16::try_from(self.size() + 2).unwrap()).to_be_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* size */").unwrap();
        let [a, b] = 104_u16.to_le_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* opcode */").unwrap();
        let mut bytes: Vec<u8> = Vec::new();
        self.write_into_vec(&mut bytes).unwrap();
        let mut bytes = bytes.into_iter();

        crate::util::write_bytes(&mut s, &mut bytes, 1, "result", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, 8, "guid", "    ");
        match &self.result {
            crate::vanilla::SMSG_FRIEND_STATUS_FriendResult::AddedOnline {
                area,
                class,
                level,
                status,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 1, "status", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "area", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "level", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "class", "    ");
            }
            crate::vanilla::SMSG_FRIEND_STATUS_FriendResult::AddedOffline {
                area,
                class,
                level,
                status,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 1, "status", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "area", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "level", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "class", "    ");
            }
            _ => {}
        }



        writeln!(s, "] {{").unwrap();
        writeln!(s, "    versions = \"{}\";", std::env::var("WOWM_TEST_CASE_WORLD_VERSION").unwrap_or("1.12".to_string())).unwrap();
        writeln!(s, "}}\n").unwrap();

        Some(s)
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // result: FriendResult
        w.write_all(&(self.result.as_int().to_le_bytes()))?;

        // guid: Guid
        w.write_all(&self.guid.guid().to_le_bytes())?;

        match &self.result {
            SMSG_FRIEND_STATUS_FriendResult::AddedOnline {
                area,
                class,
                level,
                status,
            } => {
                // status: u8
                w.write_all(&status.to_le_bytes())?;

                // area: Area
                w.write_all(&u32::from(area.as_int()).to_le_bytes())?;

                // level: Level32
                w.write_all(&u32::from(level.as_int()).to_le_bytes())?;

                // class: Class
                w.write_all(&u32::from(class.as_int()).to_le_bytes())?;

            }
            SMSG_FRIEND_STATUS_FriendResult::AddedOffline {
                area,
                class,
                level,
                status,
            } => {
                // status: u8
                w.write_all(&status.to_le_bytes())?;

                // area: Area
                w.write_all(&u32::from(area.as_int()).to_le_bytes())?;

                // level: Level32
                w.write_all(&u32::from(level.as_int()).to_le_bytes())?;

                // class: Class
                w.write_all(&u32::from(class.as_int()).to_le_bytes())?;

            }
            _ => {}
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(104, "SMSG_FRIEND_STATUS", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_FRIEND_STATUS {}

impl SMSG_FRIEND_STATUS {
    pub(crate) const fn size(&self) -> usize {
        self.result.size() // result: SMSG_FRIEND_STATUS_FriendResult
        + 8 // guid: Guid
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SMSG_FRIEND_STATUS_FriendResult {
    DbError,
    ListFull,
    Online,
    Offline,
    NotFound,
    Removed,
    AddedOnline {
        area: Area,
        class: Class,
        level: Level,
        status: u8,
    },
    AddedOffline {
        area: Area,
        class: Class,
        level: Level,
        status: u8,
    },
    Already,
    SelfX,
    Enemy,
    IgnoreFull,
    IgnoreSelf,
    IgnoreNotFound,
    IgnoreAlready,
    IgnoreAdded,
    IgnoreRemoved,
    IgnoreAmbiguous,
    MuteFull,
    MuteSelf,
    MuteNotFound,
    MuteAlready,
    MuteAdded,
    MuteRemoved,
    MuteAmbiguous,
    Unknown19,
    Unknown20,
}

impl Default for SMSG_FRIEND_STATUS_FriendResult {
    fn default() -> Self {
        // First enumerator without any fields
        Self::DbError
    }
}

impl SMSG_FRIEND_STATUS_FriendResult {
    pub(crate) const fn as_int(&self) -> u8 {
        match self {
            Self::DbError => 0,
            Self::ListFull => 1,
            Self::Online => 2,
            Self::Offline => 3,
            Self::NotFound => 4,
            Self::Removed => 5,
            Self::AddedOnline { .. } => 6,
            Self::AddedOffline { .. } => 7,
            Self::Already => 8,
            Self::SelfX => 9,
            Self::Enemy => 10,
            Self::IgnoreFull => 11,
            Self::IgnoreSelf => 12,
            Self::IgnoreNotFound => 13,
            Self::IgnoreAlready => 14,
            Self::IgnoreAdded => 15,
            Self::IgnoreRemoved => 16,
            Self::IgnoreAmbiguous => 17,
            Self::MuteFull => 18,
            Self::MuteSelf => 19,
            Self::MuteNotFound => 20,
            Self::MuteAlready => 21,
            Self::MuteAdded => 22,
            Self::MuteRemoved => 23,
            Self::MuteAmbiguous => 24,
            Self::Unknown19 => 25,
            Self::Unknown20 => 26,
        }
    }

}

impl std::fmt::Display for SMSG_FRIEND_STATUS_FriendResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DbError => f.write_str("DbError"),
            Self::ListFull => f.write_str("ListFull"),
            Self::Online => f.write_str("Online"),
            Self::Offline => f.write_str("Offline"),
            Self::NotFound => f.write_str("NotFound"),
            Self::Removed => f.write_str("Removed"),
            Self::AddedOnline{ .. } => f.write_str("AddedOnline"),
            Self::AddedOffline{ .. } => f.write_str("AddedOffline"),
            Self::Already => f.write_str("Already"),
            Self::SelfX => f.write_str("SelfX"),
            Self::Enemy => f.write_str("Enemy"),
            Self::IgnoreFull => f.write_str("IgnoreFull"),
            Self::IgnoreSelf => f.write_str("IgnoreSelf"),
            Self::IgnoreNotFound => f.write_str("IgnoreNotFound"),
            Self::IgnoreAlready => f.write_str("IgnoreAlready"),
            Self::IgnoreAdded => f.write_str("IgnoreAdded"),
            Self::IgnoreRemoved => f.write_str("IgnoreRemoved"),
            Self::IgnoreAmbiguous => f.write_str("IgnoreAmbiguous"),
            Self::MuteFull => f.write_str("MuteFull"),
            Self::MuteSelf => f.write_str("MuteSelf"),
            Self::MuteNotFound => f.write_str("MuteNotFound"),
            Self::MuteAlready => f.write_str("MuteAlready"),
            Self::MuteAdded => f.write_str("MuteAdded"),
            Self::MuteRemoved => f.write_str("MuteRemoved"),
            Self::MuteAmbiguous => f.write_str("MuteAmbiguous"),
            Self::Unknown19 => f.write_str("Unknown19"),
            Self::Unknown20 => f.write_str("Unknown20"),
        }
    }
}

impl SMSG_FRIEND_STATUS_FriendResult {
    pub(crate) const fn size(&self) -> usize {
        match self {
            Self::AddedOnline {
                ..
            } => {
                1
                + 4 // area: Area
                + 4 // class: Class
                + 4 // level: Level32
                + 1 // status: u8
            }
            Self::AddedOffline {
                ..
            } => {
                1
                + 4 // area: Area
                + 4 // class: Class
                + 4 // level: Level32
                + 1 // status: u8
            }
            _ => 1,
        }
    }
}

