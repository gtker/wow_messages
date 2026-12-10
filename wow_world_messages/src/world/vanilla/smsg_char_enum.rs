use std::io::{Read, Write};

use crate::vanilla::Character;

/// Response to [`CMSG_CHAR_ENUM`](crate::vanilla::CMSG_CHAR_ENUM).
/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/character_screen/smsg_char_enum.wowm:44`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/character_screen/smsg_char_enum.wowm#L44):
/// ```text
/// smsg SMSG_CHAR_ENUM = 0x003B {
///     u8 amount_of_characters;
///     Character[amount_of_characters] characters;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct SMSG_CHAR_ENUM {
    pub characters: Vec<Character>,
}

impl crate::private::Sealed for SMSG_CHAR_ENUM {}
impl SMSG_CHAR_ENUM {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(1..=1089025).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // amount_of_characters: u8
        let amount_of_characters = crate::util::read_u8_le(&mut r)?;

        // characters: Character[amount_of_characters]
        let characters = {
            let mut characters = Vec::with_capacity(amount_of_characters as usize);
            for _ in 0..amount_of_characters {
                characters.push(Character::read(&mut r)?);
            }
            characters
        };

        Ok(Self {
            characters,
        })
    }

}

impl crate::Message for SMSG_CHAR_ENUM {
    const OPCODE: u32 = 0x003b;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_CHAR_ENUM"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // amount_of_characters: u8
        w.write_all(&(self.characters.len() as u8).to_le_bytes())?;

        // characters: Character[amount_of_characters]
        for i in self.characters.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(59, "SMSG_CHAR_ENUM", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_CHAR_ENUM {}

impl SMSG_CHAR_ENUM {
    pub(crate) fn size(&self) -> usize {
        1 // amount_of_characters: u8
        + self.characters.iter().fold(0, |acc, x| acc + x.size()) // characters: Character[amount_of_characters]
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::SMSG_CHAR_ENUM;
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 5] = [ 0x00, 0x03, 0x3B, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_CHAR_ENUM {
        SMSG_CHAR_ENUM {
            characters: vec![ ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/character_screen/smsg_char_enum.wowm` line 53.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_char_enum0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_CHAR_ENUM(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_CHAR_ENUM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/character_screen/smsg_char_enum.wowm` line 53.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_char_enum0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_CHAR_ENUM(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_CHAR_ENUM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/character_screen/smsg_char_enum.wowm` line 53.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_char_enum0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_CHAR_ENUM(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_CHAR_ENUM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    const RAW1: [u8; 826] = [ 0x03, 0x38, 0x3B, 0x00, 0x05, 0x07, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x41, 0x61, 0x73, 0x00, 0x01, 0x04, 0x01, 0x01,
         0x0A, 0x0A, 0x02, 0x03, 0x3D, 0x16, 0x00, 0x00, 0x00, 0xC3, 0x01, 0x00,
         0x00, 0x00, 0xC4, 0x7D, 0x46, 0x66, 0x4C, 0x7C, 0x46, 0xE4, 0xE3, 0x8A,
         0x42, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0xB2, 0x26, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0xB9, 0x26, 0x00, 0x00, 0x07, 0xBB, 0x26, 0x00,
         0x00, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x72,
         0x41, 0x00, 0x00, 0x19, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1E, 0x19, 0x00,
         0x00, 0x12, 0x09, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x41, 0x73,
         0x64, 0x66, 0x66, 0x00, 0x01, 0x01, 0x01, 0x01, 0x03, 0x03, 0x03, 0x00,
         0x01, 0xEF, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xEC, 0xD6, 0x0A,
         0xC6, 0x39, 0x04, 0x29, 0x44, 0x79, 0x29, 0xC8, 0x42, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xA3, 0x26, 0x00,
         0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0xA4, 0x26, 0x00, 0x00, 0x07, 0x9D, 0x27, 0x00, 0x00, 0x08, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06, 0x06, 0x00,
         0x00, 0x15, 0x2A, 0x49, 0x00, 0x00, 0x0E, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x1E, 0x19, 0x00, 0x00, 0x12, 0x0A, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x41, 0x73, 0x67, 0x68, 0x00, 0x04,
         0x03, 0x00, 0x04, 0x05, 0x01, 0x05, 0x05, 0x01, 0x8D, 0x00, 0x00, 0x00,
         0x01, 0x00, 0x00, 0x00, 0x33, 0x23, 0x21, 0x46, 0x17, 0x41, 0x4F, 0x44,
         0xCD, 0xCC, 0xA5, 0x44, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0xF8, 0x26, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF7, 0x26, 0x00, 0x00, 0x07,
         0xF9, 0x26, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x2A, 0x19, 0x00, 0x00, 0x0D, 0x00, 0x00, 0x00,
         0x00, 0x00, 0xAA, 0x1F, 0x00, 0x00, 0x0F, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x50, 0x53, 0x00, 0x00, 0x12, 0x0B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x48, 0x75, 0x6D, 0x77, 0x61, 0x72, 0x72, 0x00, 0x01, 0x01, 0x01,
         0x06, 0x01, 0x07, 0x07, 0x05, 0x01, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0xEC, 0x25, 0x0B, 0xC6, 0x56, 0x4E, 0xF4, 0xC2, 0x08, 0x2C,
         0xA4, 0x42, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0xA3, 0x26, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0xA4, 0x26, 0x00, 0x00, 0x07, 0x9D, 0x27,
         0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x06, 0x06, 0x00, 0x00, 0x15, 0x2A, 0x49, 0x00, 0x00, 0x0E,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48,
         0x75, 0x6D, 0x6D, 0x61, 0x67, 0x65, 0x00, 0x01, 0x08, 0x01, 0x09, 0x01,
         0x0D, 0x00, 0x05, 0x01, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x52, 0xDA, 0x0A, 0xC6, 0x27, 0x71, 0xFF, 0xC2, 0x97, 0x3F, 0xA3, 0x42,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x73, 0x08, 0x00, 0x00, 0x04, 0x67, 0x31, 0x00, 0x00, 0x14, 0x00, 0x00,
         0x00, 0x00, 0x00, 0xC4, 0x26, 0x00, 0x00, 0x07, 0xC9, 0x26, 0x00, 0x00,
         0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0xD8, 0x01, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, ];

    pub(crate) fn expected1() -> SMSG_CHAR_ENUM {
        SMSG_CHAR_ENUM {
            characters: vec![
                Character {
                    guid: Guid::new(0x7),
                    name: String::from("Aas"),
                    race: Race::Human,
                    class: Class::Rogue,
                    gender: Gender::Female,
                    skin: 0x1,
                    face: 0xA,
                    hair_style: 0xA,
                    hair_color: 0x2,
                    facial_hair: 0x3,
                    level: Level::try_from(0x3D).unwrap(),
                    area: Area::ProgrammerIsle,
                    map: Map::DevelopmentLand,
                    position: Vector3d {
                        x: 16241_f32,
                        y: 16147.1_f32,
                        z: 69.4451_f32,
                    },
                    guild_id: 0x0,
                    flags: CharacterFlags::empty()
                        ,
                    first_login: false, 
                    pet_display_id: 0x0,
                    pet_level: Level::try_from(0x0).unwrap(),
                    pet_family: CreatureFamily::None,
                    equipment: [
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x26B2,
                            inventory_type: InventoryType::Body,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x26B9,
                            inventory_type: InventoryType::Legs,
                        },
                        CharacterGear {
                            equipment_display_id: 0x26BB,
                            inventory_type: InventoryType::Feet,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x4172,
                            inventory_type: InventoryType::Thrown,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                    ],
                    first_bag_display_id: 0x191E,
                    first_bag_inventory_id: 0x12,
                },
                Character {
                    guid: Guid::new(0x9),
                    name: String::from("Asdff"),
                    race: Race::Human,
                    class: Class::Warrior,
                    gender: Gender::Female,
                    skin: 0x1,
                    face: 0x3,
                    hair_style: 0x3,
                    hair_color: 0x3,
                    facial_hair: 0x0,
                    level: Level::try_from(0x1).unwrap(),
                    area: Area::StormwindCity,
                    map: Map::EasternKingdoms,
                    position: Vector3d {
                        x: -8885.73_f32,
                        y: 676.066_f32,
                        z: 100.081_f32,
                    },
                    guild_id: 0x0,
                    flags: CharacterFlags::empty()
                        ,
                    first_login: false, 
                    pet_display_id: 0x0,
                    pet_level: Level::try_from(0x0).unwrap(),
                    pet_family: CreatureFamily::None,
                    equipment: [
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x26A3,
                            inventory_type: InventoryType::Body,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x26A4,
                            inventory_type: InventoryType::Legs,
                        },
                        CharacterGear {
                            equipment_display_id: 0x279D,
                            inventory_type: InventoryType::Feet,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x606,
                            inventory_type: InventoryType::WeaponMainHand,
                        },
                        CharacterGear {
                            equipment_display_id: 0x492A,
                            inventory_type: InventoryType::Shield,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                    ],
                    first_bag_display_id: 0x191E,
                    first_bag_inventory_id: 0x12,
                },
                Character {
                    guid: Guid::new(0xA),
                    name: String::from("Asgh"),
                    race: Race::NightElf,
                    class: Class::Hunter,
                    gender: Gender::Male,
                    skin: 0x4,
                    face: 0x5,
                    hair_style: 0x1,
                    hair_color: 0x5,
                    facial_hair: 0x5,
                    level: Level::try_from(0x1).unwrap(),
                    area: Area::Teldrassil,
                    map: Map::Kalimdor,
                    position: Vector3d {
                        x: 10312.8_f32,
                        y: 829.017_f32,
                        z: 1326.4_f32,
                    },
                    guild_id: 0x0,
                    flags: CharacterFlags::empty()
                        ,
                    first_login: false, 
                    pet_display_id: 0x0,
                    pet_level: Level::try_from(0x0).unwrap(),
                    pet_family: CreatureFamily::None,
                    equipment: [
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x26F8,
                            inventory_type: InventoryType::Body,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x26F7,
                            inventory_type: InventoryType::Legs,
                        },
                        CharacterGear {
                            equipment_display_id: 0x26F9,
                            inventory_type: InventoryType::Feet,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x192A,
                            inventory_type: InventoryType::Weapon,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x1FAA,
                            inventory_type: InventoryType::Ranged,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                    ],
                    first_bag_display_id: 0x5350,
                    first_bag_inventory_id: 0x12,
                },
                Character {
                    guid: Guid::new(0xB),
                    name: String::from("Humwarr"),
                    race: Race::Human,
                    class: Class::Warrior,
                    gender: Gender::Female,
                    skin: 0x6,
                    face: 0x1,
                    hair_style: 0x7,
                    hair_color: 0x7,
                    facial_hair: 0x5,
                    level: Level::try_from(0x1).unwrap(),
                    area: Area::ElwynnForest,
                    map: Map::EasternKingdoms,
                    position: Vector3d {
                        x: -8905.48_f32,
                        y: -122.153_f32,
                        z: 82.086_f32,
                    },
                    guild_id: 0x0,
                    flags: CharacterFlags::empty()
                        ,
                    first_login: false, 
                    pet_display_id: 0x0,
                    pet_level: Level::try_from(0x0).unwrap(),
                    pet_family: CreatureFamily::None,
                    equipment: [
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x26A3,
                            inventory_type: InventoryType::Body,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x26A4,
                            inventory_type: InventoryType::Legs,
                        },
                        CharacterGear {
                            equipment_display_id: 0x279D,
                            inventory_type: InventoryType::Feet,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x606,
                            inventory_type: InventoryType::WeaponMainHand,
                        },
                        CharacterGear {
                            equipment_display_id: 0x492A,
                            inventory_type: InventoryType::Shield,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                    ],
                    first_bag_display_id: 0x0,
                    first_bag_inventory_id: 0x0,
                },
                Character {
                    guid: Guid::new(0xC),
                    name: String::from("Hummage"),
                    race: Race::Human,
                    class: Class::Mage,
                    gender: Gender::Female,
                    skin: 0x9,
                    face: 0x1,
                    hair_style: 0xD,
                    hair_color: 0x0,
                    facial_hair: 0x5,
                    level: Level::try_from(0x1).unwrap(),
                    area: Area::ElwynnForest,
                    map: Map::EasternKingdoms,
                    position: Vector3d {
                        x: -8886.58_f32,
                        y: -127.721_f32,
                        z: 81.6242_f32,
                    },
                    guild_id: 0x0,
                    flags: CharacterFlags::empty()
                        ,
                    first_login: false, 
                    pet_display_id: 0x0,
                    pet_level: Level::try_from(0x0).unwrap(),
                    pet_family: CreatureFamily::None,
                    equipment: [
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x873,
                            inventory_type: InventoryType::Body,
                        },
                        CharacterGear {
                            equipment_display_id: 0x3167,
                            inventory_type: InventoryType::Robe,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x26C4,
                            inventory_type: InventoryType::Legs,
                        },
                        CharacterGear {
                            equipment_display_id: 0x26C9,
                            inventory_type: InventoryType::Feet,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x1D8,
                            inventory_type: InventoryType::TwoHandedWeapon,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                        CharacterGear {
                            equipment_display_id: 0x0,
                            inventory_type: InventoryType::NonEquip,
                        },
                    ],
                    first_bag_display_id: 0x0,
                    first_bag_inventory_id: 0x0,
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/character_screen/smsg_char_enum.wowm` line 62.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_char_enum1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW1)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_CHAR_ENUM(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_CHAR_ENUM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW1);
    }

    // Generated from `wow_message_parser/wowm/world/character_screen/smsg_char_enum.wowm` line 62.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_char_enum1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW1)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_CHAR_ENUM(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_CHAR_ENUM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW1);
    }

    // Generated from `wow_message_parser/wowm/world/character_screen/smsg_char_enum.wowm` line 62.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_char_enum1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW1)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_CHAR_ENUM(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_CHAR_ENUM, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW1);
    }

}

