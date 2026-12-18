use std::io::{Read, Write};

use crate::vanilla::Addon;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/login_logout/smsg_addon_info.wowm:58`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/login_logout/smsg_addon_info.wowm#L58):
/// ```text
/// smsg SMSG_ADDON_INFO = 0x02EF {
///     Addon[-] addons;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SMSG_ADDON_INFO {
    pub addons: Vec<Addon>,
}

impl crate::private::Sealed for SMSG_ADDON_INFO {}
impl SMSG_ADDON_INFO {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size > 65535 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // addons: Addon[-]
        let addons = {
            let mut current_size = {
                0
            };
            let mut addons = Vec::with_capacity(body_size as usize - current_size);
            while current_size < (body_size as usize) {
                let a = Addon::read(&mut r)?;
                current_size += a.size();
                addons.push(a);
            }
            addons
        };

        Ok(Self {
            addons,
        })
    }

}

impl crate::Message for SMSG_ADDON_INFO {
    const OPCODE: u32 = 0x02ef;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_ADDON_INFO"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // addons: Addon[-]
        for i in self.addons.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(751, "SMSG_ADDON_INFO", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_ADDON_INFO {}

impl SMSG_ADDON_INFO {
    pub(crate) fn size(&self) -> usize {
        self.addons.iter().fold(0, |acc, x| acc + x.size()) // addons: Addon[-]
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::SMSG_ADDON_INFO;
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 100] = [ 0x00, 0x62, 0xEF, 0x02, 0x02, 0x01, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x02, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02,
         0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x01, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x02, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02,
         0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x01, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x02, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02,
         0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x01, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x02, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02,
         0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_ADDON_INFO {
        SMSG_ADDON_INFO {
            addons: vec![
                Addon {
                    addon_type: AddonType::Blizzard,
                    info_block: Addon_InfoBlock::Available {
                        key_version: Addon_KeyVersion::Zero,
                        update_available_flag: 0x0,
                    },
                    url_info: Addon_UrlInfo::Unavailable,
                },
                Addon {
                    addon_type: AddonType::Blizzard,
                    info_block: Addon_InfoBlock::Available {
                        key_version: Addon_KeyVersion::Zero,
                        update_available_flag: 0x0,
                    },
                    url_info: Addon_UrlInfo::Unavailable,
                },
                Addon {
                    addon_type: AddonType::Blizzard,
                    info_block: Addon_InfoBlock::Available {
                        key_version: Addon_KeyVersion::Zero,
                        update_available_flag: 0x0,
                    },
                    url_info: Addon_UrlInfo::Unavailable,
                },
                Addon {
                    addon_type: AddonType::Blizzard,
                    info_block: Addon_InfoBlock::Available {
                        key_version: Addon_KeyVersion::Zero,
                        update_available_flag: 0x0,
                    },
                    url_info: Addon_UrlInfo::Unavailable,
                },
                Addon {
                    addon_type: AddonType::Blizzard,
                    info_block: Addon_InfoBlock::Available {
                        key_version: Addon_KeyVersion::Zero,
                        update_available_flag: 0x0,
                    },
                    url_info: Addon_UrlInfo::Unavailable,
                },
                Addon {
                    addon_type: AddonType::Blizzard,
                    info_block: Addon_InfoBlock::Available {
                        key_version: Addon_KeyVersion::Zero,
                        update_available_flag: 0x0,
                    },
                    url_info: Addon_UrlInfo::Unavailable,
                },
                Addon {
                    addon_type: AddonType::Blizzard,
                    info_block: Addon_InfoBlock::Available {
                        key_version: Addon_KeyVersion::Zero,
                        update_available_flag: 0x0,
                    },
                    url_info: Addon_UrlInfo::Unavailable,
                },
                Addon {
                    addon_type: AddonType::Blizzard,
                    info_block: Addon_InfoBlock::Available {
                        key_version: Addon_KeyVersion::Zero,
                        update_available_flag: 0x0,
                    },
                    url_info: Addon_UrlInfo::Unavailable,
                },
                Addon {
                    addon_type: AddonType::Blizzard,
                    info_block: Addon_InfoBlock::Available {
                        key_version: Addon_KeyVersion::Zero,
                        update_available_flag: 0x0,
                    },
                    url_info: Addon_UrlInfo::Unavailable,
                },
                Addon {
                    addon_type: AddonType::Blizzard,
                    info_block: Addon_InfoBlock::Available {
                        key_version: Addon_KeyVersion::Zero,
                        update_available_flag: 0x0,
                    },
                    url_info: Addon_UrlInfo::Unavailable,
                },
                Addon {
                    addon_type: AddonType::Blizzard,
                    info_block: Addon_InfoBlock::Available {
                        key_version: Addon_KeyVersion::Zero,
                        update_available_flag: 0x0,
                    },
                    url_info: Addon_UrlInfo::Unavailable,
                },
                Addon {
                    addon_type: AddonType::Blizzard,
                    info_block: Addon_InfoBlock::Available {
                        key_version: Addon_KeyVersion::Zero,
                        update_available_flag: 0x0,
                    },
                    url_info: Addon_UrlInfo::Unavailable,
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/login_logout/smsg_addon_info.wowm` line 90.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_addon_info0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_ADDON_INFO(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_ADDON_INFO, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/login_logout/smsg_addon_info.wowm` line 90.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_addon_info0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_ADDON_INFO(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_ADDON_INFO, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/login_logout/smsg_addon_info.wowm` line 90.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_addon_info0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_ADDON_INFO(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_ADDON_INFO, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

