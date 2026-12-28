use std::io::{Read, Write};

use crate::Guid;
use crate::shared::gold_vanilla_tbc_wrath::Gold;
use crate::shared::loot_item_vanilla_tbc::LootItem;
use wow_world_base::shared::loot_method_error_vanilla_tbc_wrath::LootMethodError;
use wow_world_base::shared::loot_method_vanilla_tbc_wrath::LootMethod;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/loot/smsg_loot_response.wowm:123`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/loot/smsg_loot_response.wowm#L123):
/// ```text
/// smsg SMSG_LOOT_RESPONSE = 0x0160 {
///     Guid guid;
///     LootMethod loot_method;
///     if (loot_method == ERROR) {
///         LootMethodError loot_error;
///     }
///     else {
///         Gold gold;
///         u8 amount_of_items;
///         LootItem[amount_of_items] items;
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_LOOT_RESPONSE {
    pub guid: Guid,
    pub loot_method: SMSG_LOOT_RESPONSE_LootMethod,
}

impl crate::private::Sealed for SMSG_LOOT_RESPONSE {}
impl SMSG_LOOT_RESPONSE {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(10..=5646).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // guid: Guid
        let guid = crate::util::read_guid(&mut r)?;

        // loot_method: LootMethod
        let loot_method = crate::util::read_u8_le(&mut r)?.try_into()?;

        let loot_method_if = match loot_method {
            LootMethod::ErrorX => {
                // loot_error: LootMethodError
                let loot_error = crate::util::read_u8_le(&mut r)?.try_into()?;

                SMSG_LOOT_RESPONSE_LootMethod::ErrorX {
                    loot_error,
                }
            }
            LootMethod::Corpse => {
                // gold: Gold
                let gold = Gold::new(crate::util::read_u32_le(&mut r)?);

                // amount_of_items: u8
                let amount_of_items = crate::util::read_u8_le(&mut r)?;

                // items: LootItem[amount_of_items]
                let items = {
                    let mut items = Vec::with_capacity(amount_of_items as usize);
                    for _ in 0..amount_of_items {
                        items.push(LootItem::read(&mut r)?);
                    }
                    items
                };

                SMSG_LOOT_RESPONSE_LootMethod::Corpse {
                    gold,
                    items,
                }
            }
            LootMethod::Pickpocketing => {
                // gold: Gold
                let gold = Gold::new(crate::util::read_u32_le(&mut r)?);

                // amount_of_items: u8
                let amount_of_items = crate::util::read_u8_le(&mut r)?;

                // items: LootItem[amount_of_items]
                let items = {
                    let mut items = Vec::with_capacity(amount_of_items as usize);
                    for _ in 0..amount_of_items {
                        items.push(LootItem::read(&mut r)?);
                    }
                    items
                };

                SMSG_LOOT_RESPONSE_LootMethod::Pickpocketing {
                    gold,
                    items,
                }
            }
            LootMethod::Fishing => {
                // gold: Gold
                let gold = Gold::new(crate::util::read_u32_le(&mut r)?);

                // amount_of_items: u8
                let amount_of_items = crate::util::read_u8_le(&mut r)?;

                // items: LootItem[amount_of_items]
                let items = {
                    let mut items = Vec::with_capacity(amount_of_items as usize);
                    for _ in 0..amount_of_items {
                        items.push(LootItem::read(&mut r)?);
                    }
                    items
                };

                SMSG_LOOT_RESPONSE_LootMethod::Fishing {
                    gold,
                    items,
                }
            }
            LootMethod::Disenchanting => {
                // gold: Gold
                let gold = Gold::new(crate::util::read_u32_le(&mut r)?);

                // amount_of_items: u8
                let amount_of_items = crate::util::read_u8_le(&mut r)?;

                // items: LootItem[amount_of_items]
                let items = {
                    let mut items = Vec::with_capacity(amount_of_items as usize);
                    for _ in 0..amount_of_items {
                        items.push(LootItem::read(&mut r)?);
                    }
                    items
                };

                SMSG_LOOT_RESPONSE_LootMethod::Disenchanting {
                    gold,
                    items,
                }
            }
            LootMethod::Skinning => {
                // gold: Gold
                let gold = Gold::new(crate::util::read_u32_le(&mut r)?);

                // amount_of_items: u8
                let amount_of_items = crate::util::read_u8_le(&mut r)?;

                // items: LootItem[amount_of_items]
                let items = {
                    let mut items = Vec::with_capacity(amount_of_items as usize);
                    for _ in 0..amount_of_items {
                        items.push(LootItem::read(&mut r)?);
                    }
                    items
                };

                SMSG_LOOT_RESPONSE_LootMethod::Skinning {
                    gold,
                    items,
                }
            }
            LootMethod::Fishinghole => {
                // gold: Gold
                let gold = Gold::new(crate::util::read_u32_le(&mut r)?);

                // amount_of_items: u8
                let amount_of_items = crate::util::read_u8_le(&mut r)?;

                // items: LootItem[amount_of_items]
                let items = {
                    let mut items = Vec::with_capacity(amount_of_items as usize);
                    for _ in 0..amount_of_items {
                        items.push(LootItem::read(&mut r)?);
                    }
                    items
                };

                SMSG_LOOT_RESPONSE_LootMethod::Fishinghole {
                    gold,
                    items,
                }
            }
            LootMethod::FishingFail => {
                // gold: Gold
                let gold = Gold::new(crate::util::read_u32_le(&mut r)?);

                // amount_of_items: u8
                let amount_of_items = crate::util::read_u8_le(&mut r)?;

                // items: LootItem[amount_of_items]
                let items = {
                    let mut items = Vec::with_capacity(amount_of_items as usize);
                    for _ in 0..amount_of_items {
                        items.push(LootItem::read(&mut r)?);
                    }
                    items
                };

                SMSG_LOOT_RESPONSE_LootMethod::FishingFail {
                    gold,
                    items,
                }
            }
            LootMethod::Insignia => {
                // gold: Gold
                let gold = Gold::new(crate::util::read_u32_le(&mut r)?);

                // amount_of_items: u8
                let amount_of_items = crate::util::read_u8_le(&mut r)?;

                // items: LootItem[amount_of_items]
                let items = {
                    let mut items = Vec::with_capacity(amount_of_items as usize);
                    for _ in 0..amount_of_items {
                        items.push(LootItem::read(&mut r)?);
                    }
                    items
                };

                SMSG_LOOT_RESPONSE_LootMethod::Insignia {
                    gold,
                    items,
                }
            }
        };

        Ok(Self {
            guid,
            loot_method: loot_method_if,
        })
    }

}

impl crate::Message for SMSG_LOOT_RESPONSE {
    const OPCODE: u32 = 0x0160;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_LOOT_RESPONSE"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // guid: Guid
        w.write_all(&self.guid.guid().to_le_bytes())?;

        // loot_method: LootMethod
        w.write_all(&(self.loot_method.as_int().to_le_bytes()))?;

        match &self.loot_method {
            SMSG_LOOT_RESPONSE_LootMethod::ErrorX {
                loot_error,
            } => {
                // loot_error: LootMethodError
                w.write_all(&(loot_error.as_int().to_le_bytes()))?;

            }
            SMSG_LOOT_RESPONSE_LootMethod::Corpse {
                gold,
                items,
            } => {
                // gold: Gold
                w.write_all((gold.as_int()).to_le_bytes().as_slice())?;

                // amount_of_items: u8
                w.write_all(&(items.len() as u8).to_le_bytes())?;

                // items: LootItem[amount_of_items]
                for i in items.iter() {
                    i.write_into_vec(&mut w)?;
                }

            }
            SMSG_LOOT_RESPONSE_LootMethod::Pickpocketing {
                gold,
                items,
            } => {
                // gold: Gold
                w.write_all((gold.as_int()).to_le_bytes().as_slice())?;

                // amount_of_items: u8
                w.write_all(&(items.len() as u8).to_le_bytes())?;

                // items: LootItem[amount_of_items]
                for i in items.iter() {
                    i.write_into_vec(&mut w)?;
                }

            }
            SMSG_LOOT_RESPONSE_LootMethod::Fishing {
                gold,
                items,
            } => {
                // gold: Gold
                w.write_all((gold.as_int()).to_le_bytes().as_slice())?;

                // amount_of_items: u8
                w.write_all(&(items.len() as u8).to_le_bytes())?;

                // items: LootItem[amount_of_items]
                for i in items.iter() {
                    i.write_into_vec(&mut w)?;
                }

            }
            SMSG_LOOT_RESPONSE_LootMethod::Disenchanting {
                gold,
                items,
            } => {
                // gold: Gold
                w.write_all((gold.as_int()).to_le_bytes().as_slice())?;

                // amount_of_items: u8
                w.write_all(&(items.len() as u8).to_le_bytes())?;

                // items: LootItem[amount_of_items]
                for i in items.iter() {
                    i.write_into_vec(&mut w)?;
                }

            }
            SMSG_LOOT_RESPONSE_LootMethod::Skinning {
                gold,
                items,
            } => {
                // gold: Gold
                w.write_all((gold.as_int()).to_le_bytes().as_slice())?;

                // amount_of_items: u8
                w.write_all(&(items.len() as u8).to_le_bytes())?;

                // items: LootItem[amount_of_items]
                for i in items.iter() {
                    i.write_into_vec(&mut w)?;
                }

            }
            SMSG_LOOT_RESPONSE_LootMethod::Fishinghole {
                gold,
                items,
            } => {
                // gold: Gold
                w.write_all((gold.as_int()).to_le_bytes().as_slice())?;

                // amount_of_items: u8
                w.write_all(&(items.len() as u8).to_le_bytes())?;

                // items: LootItem[amount_of_items]
                for i in items.iter() {
                    i.write_into_vec(&mut w)?;
                }

            }
            SMSG_LOOT_RESPONSE_LootMethod::FishingFail {
                gold,
                items,
            } => {
                // gold: Gold
                w.write_all((gold.as_int()).to_le_bytes().as_slice())?;

                // amount_of_items: u8
                w.write_all(&(items.len() as u8).to_le_bytes())?;

                // items: LootItem[amount_of_items]
                for i in items.iter() {
                    i.write_into_vec(&mut w)?;
                }

            }
            SMSG_LOOT_RESPONSE_LootMethod::Insignia {
                gold,
                items,
            } => {
                // gold: Gold
                w.write_all((gold.as_int()).to_le_bytes().as_slice())?;

                // amount_of_items: u8
                w.write_all(&(items.len() as u8).to_le_bytes())?;

                // items: LootItem[amount_of_items]
                for i in items.iter() {
                    i.write_into_vec(&mut w)?;
                }

            }
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(352, "SMSG_LOOT_RESPONSE", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_LOOT_RESPONSE {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_LOOT_RESPONSE {}

impl SMSG_LOOT_RESPONSE {
    pub(crate) fn size(&self) -> usize {
        8 // guid: Guid
        + self.loot_method.size() // loot_method: SMSG_LOOT_RESPONSE_LootMethod
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SMSG_LOOT_RESPONSE_LootMethod {
    ErrorX {
        loot_error: LootMethodError,
    },
    Corpse {
        gold: Gold,
        items: Vec<LootItem>,
    },
    Pickpocketing {
        gold: Gold,
        items: Vec<LootItem>,
    },
    Fishing {
        gold: Gold,
        items: Vec<LootItem>,
    },
    Disenchanting {
        gold: Gold,
        items: Vec<LootItem>,
    },
    Skinning {
        gold: Gold,
        items: Vec<LootItem>,
    },
    Fishinghole {
        gold: Gold,
        items: Vec<LootItem>,
    },
    FishingFail {
        gold: Gold,
        items: Vec<LootItem>,
    },
    Insignia {
        gold: Gold,
        items: Vec<LootItem>,
    },
}

impl Default for SMSG_LOOT_RESPONSE_LootMethod {
    fn default() -> Self {
        // First enumerator without any fields
        Self::ErrorX {
            loot_error: Default::default(),
        }
    }
}

impl SMSG_LOOT_RESPONSE_LootMethod {
    pub(crate) const fn as_int(&self) -> u8 {
        match self {
            Self::ErrorX { .. } => 0,
            Self::Corpse { .. } => 1,
            Self::Pickpocketing { .. } => 2,
            Self::Fishing { .. } => 3,
            Self::Disenchanting { .. } => 4,
            Self::Skinning { .. } => 6,
            Self::Fishinghole { .. } => 20,
            Self::FishingFail { .. } => 21,
            Self::Insignia { .. } => 22,
        }
    }

}

impl std::fmt::Display for SMSG_LOOT_RESPONSE_LootMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ErrorX{ .. } => f.write_str("ErrorX"),
            Self::Corpse{ .. } => f.write_str("Corpse"),
            Self::Pickpocketing{ .. } => f.write_str("Pickpocketing"),
            Self::Fishing{ .. } => f.write_str("Fishing"),
            Self::Disenchanting{ .. } => f.write_str("Disenchanting"),
            Self::Skinning{ .. } => f.write_str("Skinning"),
            Self::Fishinghole{ .. } => f.write_str("Fishinghole"),
            Self::FishingFail{ .. } => f.write_str("FishingFail"),
            Self::Insignia{ .. } => f.write_str("Insignia"),
        }
    }
}

impl SMSG_LOOT_RESPONSE_LootMethod {
    pub(crate) fn size(&self) -> usize {
        match self {
            Self::ErrorX {
                ..
            } => {
                1
                + 1 // loot_error: LootMethodError
            }
            Self::Corpse {
                items,
                ..
            } => {
                1
                + 1 // amount_of_items: u8
                + 4 // gold: Gold
                + items.len() * 22 // items: LootItem[amount_of_items]
            }
            Self::Pickpocketing {
                items,
                ..
            } => {
                1
                + 1 // amount_of_items: u8
                + 4 // gold: Gold
                + items.len() * 22 // items: LootItem[amount_of_items]
            }
            Self::Fishing {
                items,
                ..
            } => {
                1
                + 1 // amount_of_items: u8
                + 4 // gold: Gold
                + items.len() * 22 // items: LootItem[amount_of_items]
            }
            Self::Disenchanting {
                items,
                ..
            } => {
                1
                + 1 // amount_of_items: u8
                + 4 // gold: Gold
                + items.len() * 22 // items: LootItem[amount_of_items]
            }
            Self::Skinning {
                items,
                ..
            } => {
                1
                + 1 // amount_of_items: u8
                + 4 // gold: Gold
                + items.len() * 22 // items: LootItem[amount_of_items]
            }
            Self::Fishinghole {
                items,
                ..
            } => {
                1
                + 1 // amount_of_items: u8
                + 4 // gold: Gold
                + items.len() * 22 // items: LootItem[amount_of_items]
            }
            Self::FishingFail {
                items,
                ..
            } => {
                1
                + 1 // amount_of_items: u8
                + 4 // gold: Gold
                + items.len() * 22 // items: LootItem[amount_of_items]
            }
            Self::Insignia {
                items,
                ..
            } => {
                1
                + 1 // amount_of_items: u8
                + 4 // gold: Gold
                + items.len() * 22 // items: LootItem[amount_of_items]
            }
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
    const RAW0: [u8; 14] = [ 0x00, 0x0C, 0x60, 0x01, 0x8D, 0xDD, 0x00, 0x8A, 0x2D,
         0x00, 0x30, 0xF1, 0x00, 0x04, ];

    pub(crate) fn expected0() -> SMSG_LOOT_RESPONSE {
        SMSG_LOOT_RESPONSE {
            guid: Guid::new(0xF130002D8A00DD8D),
            loot_method: SMSG_LOOT_RESPONSE_LootMethod::ErrorX {
                loot_error: LootMethodError::TooFar,
            },
        }

    }

    // Generated from `wow_message_parser/wowm/world/loot/smsg_loot_response.wowm` line 151.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_loot_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LOOT_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LOOT_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/loot/smsg_loot_response.wowm` line 151.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_loot_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LOOT_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LOOT_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/loot/smsg_loot_response.wowm` line 151.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_loot_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LOOT_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LOOT_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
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
    const RAW0: [u8; 14] = [ 0x00, 0x0C, 0x60, 0x01, 0x8D, 0xDD, 0x00, 0x8A, 0x2D,
         0x00, 0x30, 0xF1, 0x00, 0x04, ];

    pub(crate) fn expected0() -> SMSG_LOOT_RESPONSE {
        SMSG_LOOT_RESPONSE {
            guid: Guid::new(0xF130002D8A00DD8D),
            loot_method: SMSG_LOOT_RESPONSE_LootMethod::ErrorX {
                loot_error: LootMethodError::TooFar,
            },
        }

    }

    // Generated from `wow_message_parser/wowm/world/loot/smsg_loot_response.wowm` line 151.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_loot_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LOOT_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LOOT_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/loot/smsg_loot_response.wowm` line 151.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_loot_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LOOT_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LOOT_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/loot/smsg_loot_response.wowm` line 151.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_loot_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_LOOT_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_LOOT_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

