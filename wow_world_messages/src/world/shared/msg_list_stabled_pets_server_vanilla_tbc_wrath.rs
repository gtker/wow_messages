use std::io::{Read, Write};

use crate::Guid;
use crate::shared::stabled_pet_vanilla_tbc_wrath::StabledPet;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/pet/msg_list_stabled_pets_server.wowm:13`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/pet/msg_list_stabled_pets_server.wowm#L13):
/// ```text
/// smsg MSG_LIST_STABLED_PETS_Server = 0x026F {
///     Guid npc;
///     u8 amount_of_pets;
///     u8 stable_slots;
///     StabledPet[amount_of_pets] pets;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct MSG_LIST_STABLED_PETS_Server {
    pub npc: Guid,
    pub stable_slots: u8,
    pub pets: Vec<StabledPet>,
}

impl crate::private::Sealed for MSG_LIST_STABLED_PETS_Server {}
impl MSG_LIST_STABLED_PETS_Server {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(10..=1052938).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // npc: Guid
        let npc = crate::util::read_guid(&mut r)?;

        // amount_of_pets: u8
        let amount_of_pets = crate::util::read_u8_le(&mut r)?;

        // stable_slots: u8
        let stable_slots = crate::util::read_u8_le(&mut r)?;

        // pets: StabledPet[amount_of_pets]
        let pets = {
            let mut pets = Vec::with_capacity(amount_of_pets as usize);
            for _ in 0..amount_of_pets {
                pets.push(StabledPet::read(&mut r)?);
            }
            pets
        };

        Ok(Self {
            npc,
            stable_slots,
            pets,
        })
    }

}

impl crate::Message for MSG_LIST_STABLED_PETS_Server {
    const OPCODE: u32 = 0x026f;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "MSG_LIST_STABLED_PETS_Server"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // npc: Guid
        w.write_all(&self.npc.guid().to_le_bytes())?;

        // amount_of_pets: u8
        w.write_all(&(self.pets.len() as u8).to_le_bytes())?;

        // stable_slots: u8
        w.write_all(&self.stable_slots.to_le_bytes())?;

        // pets: StabledPet[amount_of_pets]
        for i in self.pets.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(623, "MSG_LIST_STABLED_PETS_Server", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for MSG_LIST_STABLED_PETS_Server {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for MSG_LIST_STABLED_PETS_Server {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for MSG_LIST_STABLED_PETS_Server {}

impl MSG_LIST_STABLED_PETS_Server {
    pub(crate) fn size(&self) -> usize {
        8 // npc: Guid
        + 1 // amount_of_pets: u8
        + 1 // stable_slots: u8
        + self.pets.iter().fold(0, |acc, x| acc + x.size()) // pets: StabledPet[amount_of_pets]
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
    const RAW0: [u8; 80] = [ 0x00, 0x4E, 0x6F, 0x02, 0xFB, 0xB4, 0x00, 0x48, 0x27,
         0x00, 0x30, 0xF1, 0x03, 0x02, 0x4D, 0x00, 0x00, 0x00, 0xCC, 0x07, 0x00,
         0x00, 0x08, 0x00, 0x00, 0x00, 0x4F, 0x77, 0x6C, 0x00, 0x01, 0x00, 0x00,
         0x00, 0x01, 0x4B, 0x00, 0x00, 0x00, 0xFB, 0x07, 0x00, 0x00, 0x08, 0x00,
         0x00, 0x00, 0x43, 0x61, 0x74, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02, 0x4C,
         0x00, 0x00, 0x00, 0xCF, 0x07, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x53,
         0x70, 0x69, 0x64, 0x65, 0x72, 0x00, 0x01, 0x00, 0x00, 0x00, 0x03, ];

    pub(crate) fn expected0() -> MSG_LIST_STABLED_PETS_Server {
        MSG_LIST_STABLED_PETS_Server {
            npc: Guid::new(0xF13000274800B4FB),
            stable_slots: 0x2,
            pets: vec![
                StabledPet {
                    pet_number: 0x4D,
                    entry: 0x7CC,
                    level: Level::try_from(0x8).unwrap(),
                    name: String::from("Owl"),
                    loyalty: 0x1,
                    slot: 0x1,
                },
                StabledPet {
                    pet_number: 0x4B,
                    entry: 0x7FB,
                    level: Level::try_from(0x8).unwrap(),
                    name: String::from("Cat"),
                    loyalty: 0x1,
                    slot: 0x2,
                },
                StabledPet {
                    pet_number: 0x4C,
                    entry: 0x7CF,
                    level: Level::try_from(0x8).unwrap(),
                    name: String::from("Spider"),
                    loyalty: 0x1,
                    slot: 0x3,
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/pet/msg_list_stabled_pets_server.wowm` line 22.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_list_stabled_pets_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_LIST_STABLED_PETS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_LIST_STABLED_PETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/msg_list_stabled_pets_server.wowm` line 22.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_list_stabled_pets_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_LIST_STABLED_PETS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_LIST_STABLED_PETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/msg_list_stabled_pets_server.wowm` line 22.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_list_stabled_pets_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_LIST_STABLED_PETS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_LIST_STABLED_PETS, got {opcode:#?}"),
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
    const RAW0: [u8; 80] = [ 0x00, 0x4E, 0x6F, 0x02, 0xFB, 0xB4, 0x00, 0x48, 0x27,
         0x00, 0x30, 0xF1, 0x03, 0x02, 0x4D, 0x00, 0x00, 0x00, 0xCC, 0x07, 0x00,
         0x00, 0x08, 0x00, 0x00, 0x00, 0x4F, 0x77, 0x6C, 0x00, 0x01, 0x00, 0x00,
         0x00, 0x01, 0x4B, 0x00, 0x00, 0x00, 0xFB, 0x07, 0x00, 0x00, 0x08, 0x00,
         0x00, 0x00, 0x43, 0x61, 0x74, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02, 0x4C,
         0x00, 0x00, 0x00, 0xCF, 0x07, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x53,
         0x70, 0x69, 0x64, 0x65, 0x72, 0x00, 0x01, 0x00, 0x00, 0x00, 0x03, ];

    pub(crate) fn expected0() -> MSG_LIST_STABLED_PETS_Server {
        MSG_LIST_STABLED_PETS_Server {
            npc: Guid::new(0xF13000274800B4FB),
            stable_slots: 0x2,
            pets: vec![
                StabledPet {
                    pet_number: 0x4D,
                    entry: 0x7CC,
                    level: Level::try_from(0x8).unwrap(),
                    name: String::from("Owl"),
                    loyalty: 0x1,
                    slot: 0x1,
                },
                StabledPet {
                    pet_number: 0x4B,
                    entry: 0x7FB,
                    level: Level::try_from(0x8).unwrap(),
                    name: String::from("Cat"),
                    loyalty: 0x1,
                    slot: 0x2,
                },
                StabledPet {
                    pet_number: 0x4C,
                    entry: 0x7CF,
                    level: Level::try_from(0x8).unwrap(),
                    name: String::from("Spider"),
                    loyalty: 0x1,
                    slot: 0x3,
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/pet/msg_list_stabled_pets_server.wowm` line 22.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_list_stabled_pets_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_LIST_STABLED_PETS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_LIST_STABLED_PETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/msg_list_stabled_pets_server.wowm` line 22.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_list_stabled_pets_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_LIST_STABLED_PETS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_LIST_STABLED_PETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/msg_list_stabled_pets_server.wowm` line 22.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_list_stabled_pets_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_LIST_STABLED_PETS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_LIST_STABLED_PETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "wrath", test))]
mod test_wrath {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::wrath::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::wrath::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 80] = [ 0x00, 0x4E, 0x6F, 0x02, 0xFB, 0xB4, 0x00, 0x48, 0x27,
         0x00, 0x30, 0xF1, 0x03, 0x02, 0x4D, 0x00, 0x00, 0x00, 0xCC, 0x07, 0x00,
         0x00, 0x08, 0x00, 0x00, 0x00, 0x4F, 0x77, 0x6C, 0x00, 0x01, 0x00, 0x00,
         0x00, 0x01, 0x4B, 0x00, 0x00, 0x00, 0xFB, 0x07, 0x00, 0x00, 0x08, 0x00,
         0x00, 0x00, 0x43, 0x61, 0x74, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02, 0x4C,
         0x00, 0x00, 0x00, 0xCF, 0x07, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x53,
         0x70, 0x69, 0x64, 0x65, 0x72, 0x00, 0x01, 0x00, 0x00, 0x00, 0x03, ];

    pub(crate) fn expected0() -> MSG_LIST_STABLED_PETS_Server {
        MSG_LIST_STABLED_PETS_Server {
            npc: Guid::new(0xF13000274800B4FB),
            stable_slots: 0x2,
            pets: vec![
                StabledPet {
                    pet_number: 0x4D,
                    entry: 0x7CC,
                    level: Level::try_from(0x8).unwrap(),
                    name: String::from("Owl"),
                    loyalty: 0x1,
                    slot: 0x1,
                },
                StabledPet {
                    pet_number: 0x4B,
                    entry: 0x7FB,
                    level: Level::try_from(0x8).unwrap(),
                    name: String::from("Cat"),
                    loyalty: 0x1,
                    slot: 0x2,
                },
                StabledPet {
                    pet_number: 0x4C,
                    entry: 0x7CF,
                    level: Level::try_from(0x8).unwrap(),
                    name: String::from("Spider"),
                    loyalty: 0x1,
                    slot: 0x3,
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/pet/msg_list_stabled_pets_server.wowm` line 22.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_list_stabled_pets_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_LIST_STABLED_PETS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_LIST_STABLED_PETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/msg_list_stabled_pets_server.wowm` line 22.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_list_stabled_pets_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_LIST_STABLED_PETS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_LIST_STABLED_PETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/msg_list_stabled_pets_server.wowm` line 22.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_list_stabled_pets_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_LIST_STABLED_PETS(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_LIST_STABLED_PETS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

