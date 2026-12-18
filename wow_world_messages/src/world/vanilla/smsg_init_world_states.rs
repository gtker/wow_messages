use std::io::{Read, Write};

use crate::vanilla::{
    Area, Map, WorldState,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/world/smsg_init_world_states.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/world/smsg_init_world_states.wowm#L1):
/// ```text
/// smsg SMSG_INIT_WORLD_STATES = 0x02C2 {
///     Map map;
///     (u32)Area area;
///     u16 amount_of_states;
///     WorldState[amount_of_states] states;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_INIT_WORLD_STATES {
    pub map: Map,
    pub area: Area,
    pub states: Vec<WorldState>,
}

impl crate::private::Sealed for SMSG_INIT_WORLD_STATES {}
impl SMSG_INIT_WORLD_STATES {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(10..=524298).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // map: Map
        let map = crate::util::read_u32_le(&mut r)?.try_into()?;

        // area: Area
        let area = (crate::util::read_u32_le(&mut r)? as u16).try_into()?;

        // amount_of_states: u16
        let amount_of_states = crate::util::read_u16_le(&mut r)?;

        // states: WorldState[amount_of_states]
        let states = {
            let mut states = Vec::with_capacity(amount_of_states as usize);

            let allocation_size = u64::from(amount_of_states) * 8;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_states {
                states.push(WorldState::read(&mut r)?);
            }
            states
        };

        Ok(Self {
            map,
            area,
            states,
        })
    }

}

impl crate::Message for SMSG_INIT_WORLD_STATES {
    const OPCODE: u32 = 0x02c2;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_INIT_WORLD_STATES"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // map: Map
        w.write_all(&(self.map.as_int().to_le_bytes()))?;

        // area: Area
        w.write_all(&u32::from(self.area.as_int()).to_le_bytes())?;

        // amount_of_states: u16
        w.write_all(&(self.states.len() as u16).to_le_bytes())?;

        // states: WorldState[amount_of_states]
        for i in self.states.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(706, "SMSG_INIT_WORLD_STATES", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_INIT_WORLD_STATES {}

impl SMSG_INIT_WORLD_STATES {
    pub(crate) fn size(&self) -> usize {
        4 // map: Map
        + 4 // area: Area
        + 2 // amount_of_states: u16
        + self.states.len() * 8 // states: WorldState[amount_of_states]
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::SMSG_INIT_WORLD_STATES;
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 1326] = [ 0x05, 0x2C, 0xC2, 0x02, 0x00, 0x00, 0x00, 0x00, 0x0C,
         0x00, 0x00, 0x00, 0xA4, 0x00, 0xAE, 0x07, 0x00, 0x00, 0x01, 0x00, 0x00,
         0x00, 0x32, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x31, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x2E, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0xF9, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF3, 0x06, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0xF1, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0xEE, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xED, 0x06, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x71, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x70, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x67, 0x05, 0x00,
         0x00, 0x01, 0x00, 0x00, 0x00, 0x66, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00,
         0x00, 0x50, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x44, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x36, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x35, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xC6, 0x03, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0xC4, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0xC2, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xA8, 0x07, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0xA3, 0x07, 0x00, 0x00, 0x0F, 0x27, 0x00,
         0x00, 0x74, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x73, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x72, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x6F, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x6E, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x6D, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x6C, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x6B, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x6A, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00,
         0x00, 0x69, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x68, 0x05, 0x00,
         0x00, 0x01, 0x00, 0x00, 0x00, 0x65, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x64, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x63, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x62, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x61, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x60, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x5F, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x5E, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x5D, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x5C, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x5B, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x5A, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x59, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x58, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x57, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x56, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x55, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x54, 0x05, 0x00,
         0x00, 0x01, 0x00, 0x00, 0x00, 0x53, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00,
         0x00, 0x52, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x51, 0x05, 0x00,
         0x00, 0x01, 0x00, 0x00, 0x00, 0x4F, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x4E, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x4D, 0x05, 0x00,
         0x00, 0x01, 0x00, 0x00, 0x00, 0x4C, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x4B, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x45, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x43, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00,
         0x00, 0x42, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x3F, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x3E, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3D, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x3C, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x3B, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3A, 0x05, 0x00,
         0x00, 0x01, 0x00, 0x00, 0x00, 0x39, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x38, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x37, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x34, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x33, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x30, 0x05, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x2F, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x2D, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x16, 0x05, 0x00,
         0x00, 0x01, 0x00, 0x00, 0x00, 0x15, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0xB6, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x45, 0x07, 0x00,
         0x00, 0x02, 0x00, 0x00, 0x00, 0x36, 0x07, 0x00, 0x00, 0x01, 0x00, 0x00,
         0x00, 0x35, 0x07, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x34, 0x07, 0x00,
         0x00, 0x01, 0x00, 0x00, 0x00, 0x33, 0x07, 0x00, 0x00, 0x01, 0x00, 0x00,
         0x00, 0x32, 0x07, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02, 0x07, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFE, 0x06, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0xFD, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0xFC, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFB, 0x06, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0xF8, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0xF7, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF6, 0x06, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0xF4, 0x06, 0x00, 0x00, 0xD0, 0x07, 0x00,
         0x00, 0xF2, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF0, 0x06, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0xEF, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0xEC, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xEA, 0x06, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0xE9, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0xE8, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xE7, 0x06, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x17, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x07, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0xD2, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xD3, 0x07, 0x00,
         0x00, 0x60, 0x6D, 0x00, 0x00, 0xD5, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0xD6, 0x07, 0x00, 0x00, 0xF0, 0x55, 0x00, 0x00, 0xDB, 0x07, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0xDC, 0x07, 0x00, 0x00, 0xC0, 0x5D, 0x00,
         0x00, 0xD8, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xD9, 0x07, 0x00,
         0x00, 0x50, 0x46, 0x00, 0x00, 0x09, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x0A, 0x08, 0x00, 0x00, 0x20, 0x4E, 0x00, 0x00, 0xE5, 0x07, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0xE4, 0x07, 0x00, 0x00, 0x00, 0x77, 0x01,
         0x00, 0xFF, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00,
         0x00, 0xE8, 0x80, 0x00, 0x00, 0x02, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x03, 0x08, 0x00, 0x00, 0x38, 0x4A, 0x00, 0x00, 0x0C, 0x08, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x0D, 0x08, 0x00, 0x00, 0x20, 0xBF, 0x02,
         0x00, 0x12, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x13, 0x08, 0x00,
         0x00, 0x60, 0xEA, 0x00, 0x00, 0x0F, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x10, 0x08, 0x00, 0x00, 0xB0, 0xAD, 0x01, 0x00, 0x19, 0x08, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x1A, 0x08, 0x00, 0x00, 0x60, 0xEA, 0x00,
         0x00, 0x32, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x33, 0x08, 0x00,
         0x00, 0x20, 0x4E, 0x00, 0x00, 0x2F, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x30, 0x08, 0x00, 0x00, 0x10, 0x27, 0x00, 0x00, 0x2C, 0x08, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x2D, 0x08, 0x00, 0x00, 0xB0, 0x36, 0x00,
         0x00, 0x39, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3A, 0x08, 0x00,
         0x00, 0x10, 0x27, 0x00, 0x00, 0x1C, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x1D, 0x08, 0x00, 0x00, 0x00, 0x35, 0x0C, 0x00, 0x1F, 0x08, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x20, 0x08, 0x00, 0x00, 0x90, 0xD0, 0x03,
         0x00, 0x22, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x23, 0x08, 0x00,
         0x00, 0xC0, 0x27, 0x09, 0x00, 0x25, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x26, 0x08, 0x00, 0x00, 0x90, 0xD0, 0x03, 0x00, 0xCD, 0x07, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0xE2, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0xCE, 0x07, 0x00, 0x00, 0x90, 0x5F, 0x01, 0x00, 0x05, 0x08, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x06, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x07, 0x08, 0x00, 0x00, 0x90, 0x65, 0x00, 0x00, 0x15, 0x08, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x16, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x17, 0x08, 0x00, 0x00, 0x80, 0x38, 0x01, 0x00, 0x35, 0x08, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x36, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x37, 0x08, 0x00, 0x00, 0x68, 0x42, 0x00, 0x00, 0x28, 0x08, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x29, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x2A, 0x08, 0x00, 0x00, 0x80, 0x1A, 0x06, 0x00, ];

    pub(crate) fn expected0() -> SMSG_INIT_WORLD_STATES {
        SMSG_INIT_WORLD_STATES {
            map: Map::EasternKingdoms,
            area: Area::ElwynnForest,
            states: vec![
                WorldState {
                    state: 0x7AE,
                    value: 0x1,
                },
                WorldState {
                    state: 0x532,
                    value: 0x1,
                },
                WorldState {
                    state: 0x531,
                    value: 0x0,
                },
                WorldState {
                    state: 0x52E,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6F9,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6F3,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6F1,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6EE,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6ED,
                    value: 0x0,
                },
                WorldState {
                    state: 0x571,
                    value: 0x0,
                },
                WorldState {
                    state: 0x570,
                    value: 0x0,
                },
                WorldState {
                    state: 0x567,
                    value: 0x1,
                },
                WorldState {
                    state: 0x566,
                    value: 0x1,
                },
                WorldState {
                    state: 0x550,
                    value: 0x1,
                },
                WorldState {
                    state: 0x544,
                    value: 0x0,
                },
                WorldState {
                    state: 0x536,
                    value: 0x0,
                },
                WorldState {
                    state: 0x535,
                    value: 0x1,
                },
                WorldState {
                    state: 0x3C6,
                    value: 0x0,
                },
                WorldState {
                    state: 0x3C4,
                    value: 0x0,
                },
                WorldState {
                    state: 0x3C2,
                    value: 0x0,
                },
                WorldState {
                    state: 0x7A8,
                    value: 0x0,
                },
                WorldState {
                    state: 0x7A3,
                    value: 0x270F,
                },
                WorldState {
                    state: 0x574,
                    value: 0x0,
                },
                WorldState {
                    state: 0x573,
                    value: 0x0,
                },
                WorldState {
                    state: 0x572,
                    value: 0x0,
                },
                WorldState {
                    state: 0x56F,
                    value: 0x0,
                },
                WorldState {
                    state: 0x56E,
                    value: 0x0,
                },
                WorldState {
                    state: 0x56D,
                    value: 0x0,
                },
                WorldState {
                    state: 0x56C,
                    value: 0x0,
                },
                WorldState {
                    state: 0x56B,
                    value: 0x0,
                },
                WorldState {
                    state: 0x56A,
                    value: 0x1,
                },
                WorldState {
                    state: 0x569,
                    value: 0x1,
                },
                WorldState {
                    state: 0x568,
                    value: 0x1,
                },
                WorldState {
                    state: 0x565,
                    value: 0x0,
                },
                WorldState {
                    state: 0x564,
                    value: 0x0,
                },
                WorldState {
                    state: 0x563,
                    value: 0x0,
                },
                WorldState {
                    state: 0x562,
                    value: 0x0,
                },
                WorldState {
                    state: 0x561,
                    value: 0x0,
                },
                WorldState {
                    state: 0x560,
                    value: 0x0,
                },
                WorldState {
                    state: 0x55F,
                    value: 0x0,
                },
                WorldState {
                    state: 0x55E,
                    value: 0x0,
                },
                WorldState {
                    state: 0x55D,
                    value: 0x0,
                },
                WorldState {
                    state: 0x55C,
                    value: 0x0,
                },
                WorldState {
                    state: 0x55B,
                    value: 0x0,
                },
                WorldState {
                    state: 0x55A,
                    value: 0x0,
                },
                WorldState {
                    state: 0x559,
                    value: 0x0,
                },
                WorldState {
                    state: 0x558,
                    value: 0x0,
                },
                WorldState {
                    state: 0x557,
                    value: 0x0,
                },
                WorldState {
                    state: 0x556,
                    value: 0x0,
                },
                WorldState {
                    state: 0x555,
                    value: 0x0,
                },
                WorldState {
                    state: 0x554,
                    value: 0x1,
                },
                WorldState {
                    state: 0x553,
                    value: 0x1,
                },
                WorldState {
                    state: 0x552,
                    value: 0x1,
                },
                WorldState {
                    state: 0x551,
                    value: 0x1,
                },
                WorldState {
                    state: 0x54F,
                    value: 0x0,
                },
                WorldState {
                    state: 0x54E,
                    value: 0x0,
                },
                WorldState {
                    state: 0x54D,
                    value: 0x1,
                },
                WorldState {
                    state: 0x54C,
                    value: 0x0,
                },
                WorldState {
                    state: 0x54B,
                    value: 0x0,
                },
                WorldState {
                    state: 0x545,
                    value: 0x0,
                },
                WorldState {
                    state: 0x543,
                    value: 0x1,
                },
                WorldState {
                    state: 0x542,
                    value: 0x0,
                },
                WorldState {
                    state: 0x540,
                    value: 0x0,
                },
                WorldState {
                    state: 0x53F,
                    value: 0x0,
                },
                WorldState {
                    state: 0x53E,
                    value: 0x0,
                },
                WorldState {
                    state: 0x53D,
                    value: 0x0,
                },
                WorldState {
                    state: 0x53C,
                    value: 0x0,
                },
                WorldState {
                    state: 0x53B,
                    value: 0x0,
                },
                WorldState {
                    state: 0x53A,
                    value: 0x1,
                },
                WorldState {
                    state: 0x539,
                    value: 0x0,
                },
                WorldState {
                    state: 0x538,
                    value: 0x0,
                },
                WorldState {
                    state: 0x537,
                    value: 0x0,
                },
                WorldState {
                    state: 0x534,
                    value: 0x0,
                },
                WorldState {
                    state: 0x533,
                    value: 0x0,
                },
                WorldState {
                    state: 0x530,
                    value: 0x0,
                },
                WorldState {
                    state: 0x52F,
                    value: 0x0,
                },
                WorldState {
                    state: 0x52D,
                    value: 0x1,
                },
                WorldState {
                    state: 0x516,
                    value: 0x1,
                },
                WorldState {
                    state: 0x515,
                    value: 0x0,
                },
                WorldState {
                    state: 0x3B6,
                    value: 0x0,
                },
                WorldState {
                    state: 0x745,
                    value: 0x2,
                },
                WorldState {
                    state: 0x736,
                    value: 0x1,
                },
                WorldState {
                    state: 0x735,
                    value: 0x1,
                },
                WorldState {
                    state: 0x734,
                    value: 0x1,
                },
                WorldState {
                    state: 0x733,
                    value: 0x1,
                },
                WorldState {
                    state: 0x732,
                    value: 0x1,
                },
                WorldState {
                    state: 0x702,
                    value: 0x0,
                },
                WorldState {
                    state: 0x701,
                    value: 0x0,
                },
                WorldState {
                    state: 0x700,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6FE,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6FD,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6FC,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6FB,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6F8,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6F7,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6F6,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6F4,
                    value: 0x7D0,
                },
                WorldState {
                    state: 0x6F2,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6F0,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6EF,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6EC,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6EA,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6E9,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6E8,
                    value: 0x0,
                },
                WorldState {
                    state: 0x6E7,
                    value: 0x0,
                },
                WorldState {
                    state: 0x518,
                    value: 0x0,
                },
                WorldState {
                    state: 0x517,
                    value: 0x0,
                },
                WorldState {
                    state: 0x703,
                    value: 0x0,
                },
                WorldState {
                    state: 0x0,
                    value: 0x0,
                },
                WorldState {
                    state: 0x7D2,
                    value: 0x0,
                },
                WorldState {
                    state: 0x7D3,
                    value: 0x6D60,
                },
                WorldState {
                    state: 0x7D5,
                    value: 0x0,
                },
                WorldState {
                    state: 0x7D6,
                    value: 0x55F0,
                },
                WorldState {
                    state: 0x7DB,
                    value: 0x0,
                },
                WorldState {
                    state: 0x7DC,
                    value: 0x5DC0,
                },
                WorldState {
                    state: 0x7D8,
                    value: 0x0,
                },
                WorldState {
                    state: 0x7D9,
                    value: 0x4650,
                },
                WorldState {
                    state: 0x809,
                    value: 0x0,
                },
                WorldState {
                    state: 0x80A,
                    value: 0x4E20,
                },
                WorldState {
                    state: 0x7E5,
                    value: 0x0,
                },
                WorldState {
                    state: 0x7E4,
                    value: 0x17700,
                },
                WorldState {
                    state: 0x7FF,
                    value: 0x0,
                },
                WorldState {
                    state: 0x800,
                    value: 0x80E8,
                },
                WorldState {
                    state: 0x802,
                    value: 0x0,
                },
                WorldState {
                    state: 0x803,
                    value: 0x4A38,
                },
                WorldState {
                    state: 0x80C,
                    value: 0x0,
                },
                WorldState {
                    state: 0x80D,
                    value: 0x2BF20,
                },
                WorldState {
                    state: 0x812,
                    value: 0x0,
                },
                WorldState {
                    state: 0x813,
                    value: 0xEA60,
                },
                WorldState {
                    state: 0x80F,
                    value: 0x0,
                },
                WorldState {
                    state: 0x810,
                    value: 0x1ADB0,
                },
                WorldState {
                    state: 0x819,
                    value: 0x0,
                },
                WorldState {
                    state: 0x81A,
                    value: 0xEA60,
                },
                WorldState {
                    state: 0x832,
                    value: 0x0,
                },
                WorldState {
                    state: 0x833,
                    value: 0x4E20,
                },
                WorldState {
                    state: 0x82F,
                    value: 0x0,
                },
                WorldState {
                    state: 0x830,
                    value: 0x2710,
                },
                WorldState {
                    state: 0x82C,
                    value: 0x0,
                },
                WorldState {
                    state: 0x82D,
                    value: 0x36B0,
                },
                WorldState {
                    state: 0x839,
                    value: 0x0,
                },
                WorldState {
                    state: 0x83A,
                    value: 0x2710,
                },
                WorldState {
                    state: 0x81C,
                    value: 0x0,
                },
                WorldState {
                    state: 0x81D,
                    value: 0xC3500,
                },
                WorldState {
                    state: 0x81F,
                    value: 0x0,
                },
                WorldState {
                    state: 0x820,
                    value: 0x3D090,
                },
                WorldState {
                    state: 0x822,
                    value: 0x0,
                },
                WorldState {
                    state: 0x823,
                    value: 0x927C0,
                },
                WorldState {
                    state: 0x825,
                    value: 0x0,
                },
                WorldState {
                    state: 0x826,
                    value: 0x3D090,
                },
                WorldState {
                    state: 0x7CD,
                    value: 0x0,
                },
                WorldState {
                    state: 0x7E2,
                    value: 0x0,
                },
                WorldState {
                    state: 0x7CE,
                    value: 0x15F90,
                },
                WorldState {
                    state: 0x805,
                    value: 0x0,
                },
                WorldState {
                    state: 0x806,
                    value: 0x0,
                },
                WorldState {
                    state: 0x807,
                    value: 0x6590,
                },
                WorldState {
                    state: 0x815,
                    value: 0x0,
                },
                WorldState {
                    state: 0x816,
                    value: 0x0,
                },
                WorldState {
                    state: 0x817,
                    value: 0x13880,
                },
                WorldState {
                    state: 0x835,
                    value: 0x0,
                },
                WorldState {
                    state: 0x836,
                    value: 0x0,
                },
                WorldState {
                    state: 0x837,
                    value: 0x4268,
                },
                WorldState {
                    state: 0x828,
                    value: 0x0,
                },
                WorldState {
                    state: 0x829,
                    value: 0x0,
                },
                WorldState {
                    state: 0x82A,
                    value: 0x61A80,
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/world/smsg_init_world_states.wowm` line 22.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_init_world_states0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INIT_WORLD_STATES(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INIT_WORLD_STATES, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/world/smsg_init_world_states.wowm` line 22.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_init_world_states0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INIT_WORLD_STATES(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INIT_WORLD_STATES, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/world/smsg_init_world_states.wowm` line 22.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_init_world_states0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INIT_WORLD_STATES(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INIT_WORLD_STATES, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

