use std::io::{Read, Write};

use crate::shared::faction_initializer_vanilla_tbc::FactionInitializer;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/faction/smsg_initialize_factions.wowm:9`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/faction/smsg_initialize_factions.wowm#L9):
/// ```text
/// smsg SMSG_INITIALIZE_FACTIONS = 0x0122 {
///     u32 amount_of_factions;
///     FactionInitializer[amount_of_factions] factions;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_INITIALIZE_FACTIONS {
    pub factions: Vec<FactionInitializer>,
}

impl crate::private::Sealed for SMSG_INITIALIZE_FACTIONS {}
impl SMSG_INITIALIZE_FACTIONS {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(4..=65535).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // amount_of_factions: u32
        let amount_of_factions = crate::util::read_u32_le(&mut r)?;

        // factions: FactionInitializer[amount_of_factions]
        let factions = {
            let mut factions = Vec::with_capacity(amount_of_factions as usize);

            let allocation_size = u64::from(amount_of_factions) * 5;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_factions {
                factions.push(FactionInitializer::read(&mut r)?);
            }
            factions
        };

        Ok(Self {
            factions,
        })
    }

}

impl crate::Message for SMSG_INITIALIZE_FACTIONS {
    const OPCODE: u32 = 0x0122;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_INITIALIZE_FACTIONS"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // amount_of_factions: u32
        w.write_all(&(self.factions.len() as u32).to_le_bytes())?;

        // factions: FactionInitializer[amount_of_factions]
        for i in self.factions.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(290, "SMSG_INITIALIZE_FACTIONS", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_INITIALIZE_FACTIONS {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_INITIALIZE_FACTIONS {}

impl SMSG_INITIALIZE_FACTIONS {
    pub(crate) fn size(&self) -> usize {
        4 // amount_of_factions: u32
        + self.factions.len() * 5 // factions: FactionInitializer[amount_of_factions]
    }
}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 328] = [ 0x01, 0x46, 0x22, 0x01, 0x40, 0x00, 0x00, 0x00, 0x02,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00,
         0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x08, 0x00, 0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x00, 0x0E,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06, 0x00, 0x00,
         0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0x00,
         0x06, 0x00, 0x00, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00, 0x11, 0x37,
         0x00, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00,
         0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x04,
         0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x04, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00,
         0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00,
         0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00,
         0x00, 0x00, 0x14, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00,
         0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00,
         0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00,
         0x00, 0x06, 0x00, 0x00, 0x00, 0x00, 0x18, 0x00, 0x00, 0x00, 0x00, 0x0E,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00,
         0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00,
         0x10, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_INITIALIZE_FACTIONS {
        SMSG_INITIALIZE_FACTIONS {
            factions: vec![
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_invisible_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_visible()
                        .set_invisible_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        .set_invisible_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_visible()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_visible()
                        .set_peace_forced()
                        ,
                    standing: 0x37,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_visible()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_visible()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_invisible_forced()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        .set_invisible_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/faction/smsg_initialize_factions.wowm` line 35.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_initialize_factions0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INITIALIZE_FACTIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INITIALIZE_FACTIONS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/faction/smsg_initialize_factions.wowm` line 35.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_initialize_factions0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INITIALIZE_FACTIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INITIALIZE_FACTIONS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/faction/smsg_initialize_factions.wowm` line 35.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_initialize_factions0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INITIALIZE_FACTIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INITIALIZE_FACTIONS, got {opcode:#?}"),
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
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 328] = [ 0x01, 0x46, 0x22, 0x01, 0x40, 0x00, 0x00, 0x00, 0x02,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00,
         0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x08, 0x00, 0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x00, 0x0E,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06, 0x00, 0x00,
         0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0x00,
         0x06, 0x00, 0x00, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00, 0x11, 0x37,
         0x00, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00,
         0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x04,
         0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x04, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00,
         0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00,
         0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00,
         0x00, 0x00, 0x14, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00,
         0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00,
         0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00,
         0x00, 0x06, 0x00, 0x00, 0x00, 0x00, 0x18, 0x00, 0x00, 0x00, 0x00, 0x0E,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00,
         0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00,
         0x10, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_INITIALIZE_FACTIONS {
        SMSG_INITIALIZE_FACTIONS {
            factions: vec![
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_invisible_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_visible()
                        .set_invisible_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        .set_invisible_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_visible()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_visible()
                        .set_peace_forced()
                        ,
                    standing: 0x37,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_visible()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_visible()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_hidden()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_invisible_forced()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        .set_hidden()
                        .set_invisible_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_peace_forced()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        .set_at_war()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
                FactionInitializer {
                    flag: FactionFlag::empty()
                        ,
                    standing: 0x0,
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/faction/smsg_initialize_factions.wowm` line 35.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_initialize_factions0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INITIALIZE_FACTIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INITIALIZE_FACTIONS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/faction/smsg_initialize_factions.wowm` line 35.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_initialize_factions0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INITIALIZE_FACTIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INITIALIZE_FACTIONS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/faction/smsg_initialize_factions.wowm` line 35.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_initialize_factions0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INITIALIZE_FACTIONS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INITIALIZE_FACTIONS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

