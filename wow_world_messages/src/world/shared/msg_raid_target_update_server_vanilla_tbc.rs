use std::io::{Read, Write};

use crate::shared::raid_target_update_vanilla_tbc_wrath::RaidTargetUpdate;
use wow_world_base::shared::raid_target_update_type_vanilla_tbc_wrath::RaidTargetUpdateType;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/raid/raid_target.wowm:38`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/raid/raid_target.wowm#L38):
/// ```text
/// smsg MSG_RAID_TARGET_UPDATE_Server = 0x0321 {
///     RaidTargetUpdateType update_type;
///     if (update_type == FULL) {
///         RaidTargetUpdate[-] raid_targets;
///     }
///     else if (update_type == PARTIAL) {
///         RaidTargetUpdate raid_target;
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MSG_RAID_TARGET_UPDATE_Server {
    Partial {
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
                // raid_target: RaidTargetUpdate
                let raid_target = RaidTargetUpdate::read(&mut r)?;

                MSG_RAID_TARGET_UPDATE_Server::Partial {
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

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // update_type: RaidTargetUpdateType
        w.write_all(&(self.as_int().to_le_bytes()))?;

        match &self {
            MSG_RAID_TARGET_UPDATE_Server::Partial {
                raid_target,
            } => {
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

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for MSG_RAID_TARGET_UPDATE_Server {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for MSG_RAID_TARGET_UPDATE_Server {}

impl MSG_RAID_TARGET_UPDATE_Server {
    pub(crate) fn size(&self) -> usize {
        (match self {
            Self::Partial {
                ..
            } => {
                1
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

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 14] = [ 0x00, 0x0C, 0x21, 0x03, 0x00, 0x00, 0x03, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> MSG_RAID_TARGET_UPDATE_Server {
        MSG_RAID_TARGET_UPDATE_Server::Partial {
            raid_target: RaidTargetUpdate {
                index: RaidTargetIndex::Star,
                guid: Guid::new(0x3),
            },
        }
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 87.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_raid_target_update_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 87.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_raid_target_update_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 87.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_raid_target_update_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    const RAW1: [u8; 32] = [ 0x00, 0x1E, 0x21, 0x03, 0x01, 0x00, 0x02, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x03, 0x50, 0x12, 0x00, 0x1A, 0x0C, 0x00, 0x30, 0xF1, ];

    pub(crate) fn expected1() -> MSG_RAID_TARGET_UPDATE_Server {
        MSG_RAID_TARGET_UPDATE_Server::Full {
            raid_targets: vec![
                RaidTargetUpdate {
                    index: RaidTargetIndex::Star,
                    guid: Guid::new(0x2),
                },
                RaidTargetUpdate {
                    index: RaidTargetIndex::Diamond,
                    guid: Guid::new(0x6),
                },
                RaidTargetUpdate {
                    index: RaidTargetIndex::Triangle,
                    guid: Guid::new(0xF130000C1A001250),
                },
            ],
        }
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 105.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_raid_target_update_server1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW1)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW1);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 105.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_raid_target_update_server1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW1)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW1);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 105.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_raid_target_update_server1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW1)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW1);
    }

}

#[cfg(all(feature = "tbc", test))]
mod test_tbc {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::tbc::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 14] = [ 0x00, 0x0C, 0x21, 0x03, 0x00, 0x00, 0x03, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> MSG_RAID_TARGET_UPDATE_Server {
        MSG_RAID_TARGET_UPDATE_Server::Partial {
            raid_target: RaidTargetUpdate {
                index: RaidTargetIndex::Star,
                guid: Guid::new(0x3),
            },
        }
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 87.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_raid_target_update_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 87.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_raid_target_update_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 87.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_raid_target_update_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    const RAW1: [u8; 32] = [ 0x00, 0x1E, 0x21, 0x03, 0x01, 0x00, 0x02, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x03, 0x50, 0x12, 0x00, 0x1A, 0x0C, 0x00, 0x30, 0xF1, ];

    pub(crate) fn expected1() -> MSG_RAID_TARGET_UPDATE_Server {
        MSG_RAID_TARGET_UPDATE_Server::Full {
            raid_targets: vec![
                RaidTargetUpdate {
                    index: RaidTargetIndex::Star,
                    guid: Guid::new(0x2),
                },
                RaidTargetUpdate {
                    index: RaidTargetIndex::Diamond,
                    guid: Guid::new(0x6),
                },
                RaidTargetUpdate {
                    index: RaidTargetIndex::Triangle,
                    guid: Guid::new(0xF130000C1A001250),
                },
            ],
        }
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 105.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_raid_target_update_server1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW1)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW1);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 105.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_raid_target_update_server1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW1)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW1);
    }

    // Generated from `wow_message_parser/wowm/world/raid/raid_target.wowm` line 105.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_raid_target_update_server1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW1)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_RAID_TARGET_UPDATE(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_RAID_TARGET_UPDATE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW1);
    }

}

