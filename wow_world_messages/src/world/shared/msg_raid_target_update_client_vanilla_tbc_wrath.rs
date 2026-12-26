use std::io::{Read, Write};

use crate::Guid;
use wow_world_base::shared::raid_target_index_vanilla_tbc_wrath::RaidTargetIndex;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/raid/raid_target.wowm:41`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/raid/raid_target.wowm#L41):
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
    Unknown0 {
        target: Guid,
    },
    Unknown1 {
        target: Guid,
    },
    Unknown2 {
        target: Guid,
    },
    Unknown3 {
        target: Guid,
    },
    Unknown4 {
        target: Guid,
    },
    Unknown5 {
        target: Guid,
    },
    Unknown6 {
        target: Guid,
    },
    Unknown7 {
        target: Guid,
    },
    Unknown8 {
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
            RaidTargetIndex::Unknown0 => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Unknown0 {
                    target,
                }
            }
            RaidTargetIndex::Unknown1 => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Unknown1 {
                    target,
                }
            }
            RaidTargetIndex::Unknown2 => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Unknown2 {
                    target,
                }
            }
            RaidTargetIndex::Unknown3 => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Unknown3 {
                    target,
                }
            }
            RaidTargetIndex::Unknown4 => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Unknown4 {
                    target,
                }
            }
            RaidTargetIndex::Unknown5 => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Unknown5 {
                    target,
                }
            }
            RaidTargetIndex::Unknown6 => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Unknown6 {
                    target,
                }
            }
            RaidTargetIndex::Unknown7 => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Unknown7 {
                    target,
                }
            }
            RaidTargetIndex::Unknown8 => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Client::Unknown8 {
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
            MSG_RAID_TARGET_UPDATE_Client::Unknown0 {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Unknown1 {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Unknown2 {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Unknown3 {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Unknown4 {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Unknown5 {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Unknown6 {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Unknown7 {
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MSG_RAID_TARGET_UPDATE_Client::Unknown8 {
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
            Self::Unknown0 {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Unknown1 {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Unknown2 {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Unknown3 {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Unknown4 {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Unknown5 {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Unknown6 {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Unknown7 {
                ..
            } => {
                1
                + 8 // target: Guid
            }
            Self::Unknown8 {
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
            Self::Unknown0 { .. } => 0,
            Self::Unknown1 { .. } => 1,
            Self::Unknown2 { .. } => 2,
            Self::Unknown3 { .. } => 3,
            Self::Unknown4 { .. } => 4,
            Self::Unknown5 { .. } => 5,
            Self::Unknown6 { .. } => 6,
            Self::Unknown7 { .. } => 7,
            Self::Unknown8 { .. } => 8,
            Self::RequestIcons => 255,
        }
    }

}

impl std::fmt::Display for MSG_RAID_TARGET_UPDATE_Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unknown0{ .. } => f.write_str("Unknown0"),
            Self::Unknown1{ .. } => f.write_str("Unknown1"),
            Self::Unknown2{ .. } => f.write_str("Unknown2"),
            Self::Unknown3{ .. } => f.write_str("Unknown3"),
            Self::Unknown4{ .. } => f.write_str("Unknown4"),
            Self::Unknown5{ .. } => f.write_str("Unknown5"),
            Self::Unknown6{ .. } => f.write_str("Unknown6"),
            Self::Unknown7{ .. } => f.write_str("Unknown7"),
            Self::Unknown8{ .. } => f.write_str("Unknown8"),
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
        MSG_RAID_TARGET_UPDATE_Client::Unknown0 {
            target: Guid::new(0x3),
        }
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 50.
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

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 50.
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

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 50.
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
        MSG_RAID_TARGET_UPDATE_Client::Unknown0 {
            target: Guid::new(0x3),
        }
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 50.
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

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 50.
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

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 50.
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
        MSG_RAID_TARGET_UPDATE_Client::Unknown0 {
            target: Guid::new(0x3),
        }
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 50.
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

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 50.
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

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 50.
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

