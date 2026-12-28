use std::io::{Read, Write};

use crate::Guid;
use wow_world_base::shared::raid_target_index_vanilla_tbc_wrath::RaidTargetIndex;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/raid/raid_target.wowm:66`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/raid/raid_target.wowm#L66):
/// ```text
/// cmsg MSG_RAID_TARGET_UPDATE_Client = 0x0321 {
///     RaidTargetIndex target_index;
///     if (target_index != REQUEST_ICONS) {
///         Guid target;
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MSG_RAID_TARGET_UPDATE_Client {
    Star {
        target: Guid,
    },
    Circle {
        target: Guid,
    },
    Diamond {
        target: Guid,
    },
    Triangle {
        target: Guid,
    },
    Moon {
        target: Guid,
    },
    Square {
        target: Guid,
    },
    Cross {
        target: Guid,
    },
    Skull {
        target: Guid,
    },
    RequestIcons,
}

impl crate::private::Sealed for MSG_RAID_TARGET_UPDATE_Client {}
impl MSG_RAID_TARGET_UPDATE_Client {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(1..=9).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // target_index: RaidTargetIndex
        let target_index = crate::util::read_u8_le(&mut r)?.try_into()?;

        let target_index_if = match target_index {
            RaidTargetIndex::Star => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Star {
                    target,
                }
            }
            RaidTargetIndex::Circle => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Circle {
                    target,
                }
            }
            RaidTargetIndex::Diamond => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Diamond {
                    target,
                }
            }
            RaidTargetIndex::Triangle => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Triangle {
                    target,
                }
            }
            RaidTargetIndex::Moon => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Moon {
                    target,
                }
            }
            RaidTargetIndex::Square => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Square {
                    target,
                }
            }
            RaidTargetIndex::Cross => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Cross {
                    target,
                }
            }
            RaidTargetIndex::Skull => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Skull {
                    target,
                }
            }
            RaidTargetIndex::RequestIcons => MSG_RAID_TARGET_UPDATE_Client::RequestIcons,
        };

        Ok(target_index_if)
    }

}

impl crate::Message for MSG_RAID_TARGET_UPDATE_Client {
    const OPCODE: u32 = 0x0321;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "MSG_RAID_TARGET_UPDATE_Client"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // target_index: RaidTargetIndex
        w.write_all(&(self.as_int().to_le_bytes()))?;

        match &self {
            MSG_RAID_TARGET_UPDATE_Client::Star {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Circle {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Diamond {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Triangle {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Moon {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Square {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Cross {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Skull {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            _ => {}
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(801, "MSG_RAID_TARGET_UPDATE_Client", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for MSG_RAID_TARGET_UPDATE_Client {}

#[cfg(feature = "tbc")]
impl crate::tbc::ClientMessage for MSG_RAID_TARGET_UPDATE_Client {}

#[cfg(feature = "wrath")]
impl crate::wrath::ClientMessage for MSG_RAID_TARGET_UPDATE_Client {}

impl MSG_RAID_TARGET_UPDATE_Client {
    pub(crate) const fn size(&self) -> usize {
        (match self {
            Self::Star {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Circle {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Diamond {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Triangle {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Moon {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Square {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Cross {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Skull {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            _ => 1,
        }) // target_index: MSG_RAID_TARGET_UPDATE_Client
    }
}

impl Default for MSG_RAID_TARGET_UPDATE_Client {
    fn default() -> Self {
        // First enumerator without any fields
        Self::RequestIcons
    }
}

impl MSG_RAID_TARGET_UPDATE_Client {
    pub(crate) const fn as_int(&self) -> u8 {
        match self {
            Self::Star { .. } => 0,
            Self::Circle { .. } => 1,
            Self::Diamond { .. } => 2,
            Self::Triangle { .. } => 3,
            Self::Moon { .. } => 4,
            Self::Square { .. } => 5,
            Self::Cross { .. } => 6,
            Self::Skull { .. } => 7,
            Self::RequestIcons => 255,
        }
    }

}

impl std::fmt::Display for MSG_RAID_TARGET_UPDATE_Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Star{ .. } => f.write_str("Star"),
            Self::Circle{ .. } => f.write_str("Circle"),
            Self::Diamond{ .. } => f.write_str("Diamond"),
            Self::Triangle{ .. } => f.write_str("Triangle"),
            Self::Moon{ .. } => f.write_str("Moon"),
            Self::Square{ .. } => f.write_str("Square"),
            Self::Cross{ .. } => f.write_str("Cross"),
            Self::Skull{ .. } => f.write_str("Skull"),
            Self::RequestIcons => f.write_str("RequestIcons"),
        }
    }
}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 15] = [ 0x00, 0x0D, 0x21, 0x03, 0x00, 0x00, 0x00, 0x03, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> MSG_RAID_TARGET_UPDATE_Client {
        MSG_RAID_TARGET_UPDATE_Client::Star {
            target: Guid::new(0x3),
        }
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 75.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_raid_target_update_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 75.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_raid_target_update_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 75.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_raid_target_update_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "tbc", test))]
mod test_tbc {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::tbc::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 15] = [ 0x00, 0x0D, 0x21, 0x03, 0x00, 0x00, 0x00, 0x03, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> MSG_RAID_TARGET_UPDATE_Client {
        MSG_RAID_TARGET_UPDATE_Client::Star {
            target: Guid::new(0x3),
        }
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 75.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_raid_target_update_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 75.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_raid_target_update_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 75.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_raid_target_update_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "wrath", test))]
mod test_wrath {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::wrath::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::wrath::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 15] = [ 0x00, 0x0D, 0x21, 0x03, 0x00, 0x00, 0x00, 0x03, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> MSG_RAID_TARGET_UPDATE_Client {
        MSG_RAID_TARGET_UPDATE_Client::Star {
            target: Guid::new(0x3),
        }
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 75.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_raid_target_update_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 75.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_raid_target_update_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 75.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_raid_target_update_client0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

