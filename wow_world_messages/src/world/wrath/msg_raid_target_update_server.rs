use std::io::{Read, Write};

use crate::Guid;
use crate::wrath::{
    RaidTargetIndex, RaidTargetUpdate, RaidTargetUpdateType,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/raid/raid_target.wowm:51`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/raid/raid_target.wowm#L51):
/// ```text
/// smsg MSG_RAID_TARGET_UPDATE_Server = 0x0321 {
///     RaidTargetUpdateType update_type;
///     if (update_type == FULL) {
///         RaidTargetUpdate[-] raid_targets;
///     }
///     else if (update_type == PARTIAL) {
///         Guid owner;
///         RaidTargetUpdate raid_target;
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MSG_RAID_TARGET_UPDATE_Server {
    Partial {
        owner: Guid,
        raid_target: RaidTargetUpdate,
    },
    Full {
        raid_targets: Vec<RaidTargetUpdate>,
    },
}

impl crate::private::Sealed for MSG_RAID_TARGET_UPDATE_Server {}
impl MSG_RAID_TARGET_UPDATE_Server {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(1..=65536).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // update_type: RaidTargetUpdateType
        let update_type = crate::util::read_u8_le(&mut r)?.try_into()?;

        let update_type_if = match update_type {
            RaidTargetUpdateType::Partial => {
                // owner: Guid
                let owner = crate::util::read_guid(&mut r)?;

                // raid_target: RaidTargetUpdate
                let raid_target = RaidTargetUpdate::read(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Server::Partial {
                    owner,
                    raid_target,
                }
            }
            RaidTargetUpdateType::Full => {
                // raid_targets: RaidTargetUpdate[-]
                let raid_targets = {
                    let mut current_size = {
                        1 // update_type: MSG_RAID_TARGET_UPDATE_Server
                    };
                    let mut raid_targets = Vec::with_capacity(body_size as usize - current_size);
                    while current_size < (body_size as usize) {
                        raid_targets.push(RaidTargetUpdate::read(&mut r)?);
                        current_size += 9;
                    }
                    raid_targets
                };

                MSG_RAID_TARGET_UPDATE_Server::Full {
                    raid_targets,
                }
            }
        };

        Ok(update_type_if)
    }

}

impl crate::Message for MSG_RAID_TARGET_UPDATE_Server {
    const OPCODE: u32 = 0x0321;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "MSG_RAID_TARGET_UPDATE_Server"
    }

    #[cfg(feature = "print-testcase")]
    fn to_test_case_string(&self) -> Option<String> {
        use std::fmt::Write;
        use crate::traits::Message;

        let mut s = String::new();

        writeln!(s, "test MSG_RAID_TARGET_UPDATE_Server {{").unwrap();
        // Members
        writeln!(s, "    update_type = {};", RaidTargetUpdateType::try_from(self.as_int()).unwrap().as_test_case_value()).unwrap();
        match &self {
            crate::wrath::MSG_RAID_TARGET_UPDATE_Server::Partial {
                owner,
                raid_target,
            } => {
                writeln!(s, "    owner = {};", owner.guid()).unwrap();
                // raid_target: RaidTargetUpdate
                writeln!(s, "    raid_target = {{").unwrap();
                // Members
                writeln!(s, "        index = {};", raid_target.index.as_test_case_value()).unwrap();
                writeln!(s, "        guid = {};", raid_target.guid.guid()).unwrap();

                writeln!(s, "    }};").unwrap();
            }
            crate::wrath::MSG_RAID_TARGET_UPDATE_Server::Full {
                raid_targets,
            } => {
                writeln!(s, "    raid_targets = [").unwrap();
                for v in raid_targets.as_slice() {
                    writeln!(s, "        {{").unwrap();
                    // Members
                    writeln!(s, "            index = {};", v.index.as_test_case_value()).unwrap();
                    writeln!(s, "            guid = {};", v.guid.guid()).unwrap();

                    writeln!(s, "        }},").unwrap();
                }
                writeln!(s, "    ];").unwrap();
            }
        }


        writeln!(s, "}} [").unwrap();

        let [a, b] = (u16::try_from(self.size() + 2).unwrap()).to_be_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* size */").unwrap();
        let [a, b] = 801_u16.to_le_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* opcode */").unwrap();
        let mut bytes: Vec<u8> = Vec::new();
        self.write_into_vec(&mut bytes).unwrap();
        let mut bytes = bytes.into_iter();

        crate::util::write_bytes(&mut s, &mut bytes, 1, "update_type", "    ");
        match &self {
            crate::wrath::MSG_RAID_TARGET_UPDATE_Server::Partial {
                owner,
                raid_target,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "owner", "    ");
                writeln!(s, "    /* raid_target: RaidTargetUpdate start */").unwrap();
                crate::util::write_bytes(&mut s, &mut bytes, 1, "index", "        ");
                crate::util::write_bytes(&mut s, &mut bytes, 8, "guid", "        ");
                writeln!(s, "    /* raid_target: RaidTargetUpdate end */").unwrap();
            }
            crate::wrath::MSG_RAID_TARGET_UPDATE_Server::Full {
                raid_targets,
            } => {
                if !raid_targets.is_empty() {
                    writeln!(s, "    /* raid_targets: RaidTargetUpdate[-] start */").unwrap();
                    for (i, v) in raid_targets.iter().enumerate() {
                        writeln!(s, "    /* raid_targets: RaidTargetUpdate[-] {i} start */").unwrap();
                        crate::util::write_bytes(&mut s, &mut bytes, 1, "index", "        ");
                        crate::util::write_bytes(&mut s, &mut bytes, 8, "guid", "        ");
                        writeln!(s, "    /* raid_targets: RaidTargetUpdate[-] {i} end */").unwrap();
                    }
                    writeln!(s, "    /* raid_targets: RaidTargetUpdate[-] end */").unwrap();
                }
            }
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
        // update_type: RaidTargetUpdateType
        w.write_all(&(self.as_int().to_le_bytes()))?;

        match &self {
            MSG_RAID_TARGET_UPDATE_Server::Partial {
                owner,
                raid_target,
            } => {
                // owner: Guid
                w.write_all(&owner.guid().to_le_bytes())?;

                // raid_target: RaidTargetUpdate
                raid_target.write_into_vec(&mut w)?;

            }
            MSG_RAID_TARGET_UPDATE_Server::Full {
                raid_targets,
            } => {
                // raid_targets: RaidTargetUpdate[-]
                for i in raid_targets.iter() {
                    i.write_into_vec(&mut w)?;
                }

            }
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(801, "MSG_RAID_TARGET_UPDATE_Server", body_size, a))
    }

}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for MSG_RAID_TARGET_UPDATE_Server {}

impl MSG_RAID_TARGET_UPDATE_Server {
    pub(crate) fn size(&self) -> usize {
        (match self {
            Self::Partial {
                ..
            } => {
                1
                + 8 // owner: Guid
                + 9 // raid_target: RaidTargetUpdate
            }
            Self::Full {
                raid_targets,
            } => {
                1
                + raid_targets.len() * 9 // raid_targets: RaidTargetUpdate[-]
            }
        }) // update_type: MSG_RAID_TARGET_UPDATE_Server
    }
}

impl Default for MSG_RAID_TARGET_UPDATE_Server {
    fn default() -> Self {
        // First enumerator without any fields
        Self::Partial {
            owner: Default::default(),
            raid_target: Default::default(),
        }
    }
}

impl MSG_RAID_TARGET_UPDATE_Server {
    pub(crate) const fn as_int(&self) -> u8 {
        match self {
            Self::Partial { .. } => 0,
            Self::Full { .. } => 1,
        }
    }

}

impl std::fmt::Display for MSG_RAID_TARGET_UPDATE_Server {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Partial{ .. } => f.write_str("Partial"),
            Self::Full{ .. } => f.write_str("Full"),
        }
    }
}

