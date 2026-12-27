use std::io::{Read, Write};

use crate::Guid;
use crate::vanilla::PetitionShowlist;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/guild/smsg_petition_showlist.wowm:31`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/guild/smsg_petition_showlist.wowm#L31):
/// ```text
/// smsg SMSG_PETITION_SHOWLIST = 0x01BC {
///     Guid npc;
///     u8 amount_of_petitions;
///     PetitionShowlist[amount_of_petitions] petitions;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_PETITION_SHOWLIST {
    pub npc: Guid,
    pub petitions: Vec<PetitionShowlist>,
}

impl crate::private::Sealed for SMSG_PETITION_SHOWLIST {}
impl SMSG_PETITION_SHOWLIST {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(9..=5129).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // npc: Guid
        let npc = crate::util::read_guid(&mut r)?;

        // amount_of_petitions: u8
        let amount_of_petitions = crate::util::read_u8_le(&mut r)?;

        // petitions: PetitionShowlist[amount_of_petitions]
        let petitions = {
            let mut petitions = Vec::with_capacity(amount_of_petitions as usize);
            for _ in 0..amount_of_petitions {
                petitions.push(PetitionShowlist::read(&mut r)?);
            }
            petitions
        };

        Ok(Self {
            npc,
            petitions,
        })
    }

}

impl crate::Message for SMSG_PETITION_SHOWLIST {
    const OPCODE: u32 = 0x01bc;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_PETITION_SHOWLIST"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // npc: Guid
        w.write_all(&self.npc.guid().to_le_bytes())?;

        // amount_of_petitions: u8
        w.write_all(&(self.petitions.len() as u8).to_le_bytes())?;

        // petitions: PetitionShowlist[amount_of_petitions]
        for i in self.petitions.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(444, "SMSG_PETITION_SHOWLIST", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_PETITION_SHOWLIST {}

impl SMSG_PETITION_SHOWLIST {
    pub(crate) fn size(&self) -> usize {
        8 // npc: Guid
        + 1 // amount_of_petitions: u8
        + self.petitions.len() * 20 // petitions: PetitionShowlist[amount_of_petitions]
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 33] = [ 0x00, 0x1F, 0xBC, 0x01, 0x41, 0x37, 0x01, 0x6E, 0x13,
         0x00, 0x30, 0xF1, 0x01, 0x01, 0x00, 0x00, 0x00, 0xE7, 0x16, 0x00, 0x00,
         0x21, 0x3F, 0x00, 0x00, 0xE8, 0x03, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_PETITION_SHOWLIST {
        SMSG_PETITION_SHOWLIST {
            npc: Guid::new(0xF13000136E013741),
            petitions: vec![
                PetitionShowlist {
                    index: 0x1,
                    charter_entry: 0x16E7,
                    charter_display_id: 0x3F21,
                    guild_charter_cost: 0x3E8,
                    unknown1: 0x1,
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/guild/smsg_petition_showlist.wowm` line 47.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_petition_showlist0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PETITION_SHOWLIST(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PETITION_SHOWLIST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/smsg_petition_showlist.wowm` line 47.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_petition_showlist0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PETITION_SHOWLIST(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PETITION_SHOWLIST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/smsg_petition_showlist.wowm` line 47.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_petition_showlist0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PETITION_SHOWLIST(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PETITION_SHOWLIST, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

