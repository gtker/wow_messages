use std::io::{Read, Write};

use crate::Guid;

/// vmangos: clears all spell cooldowns of the unit.
/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/spell/smsg_cooldown_cheat.wowm:2`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/spell/smsg_cooldown_cheat.wowm#L2):
/// ```text
/// smsg SMSG_COOLDOWN_CHEAT = 0x01E1 {
///     Guid unit;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_COOLDOWN_CHEAT {
    pub unit: Guid,
}

impl crate::private::Sealed for SMSG_COOLDOWN_CHEAT {}
impl SMSG_COOLDOWN_CHEAT {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 8 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // unit: Guid
        let unit = crate::util::read_guid(&mut r)?;

        Ok(Self {
            unit,
        })
    }

}

impl crate::Message for SMSG_COOLDOWN_CHEAT {
    const OPCODE: u32 = 0x01e1;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_COOLDOWN_CHEAT"
    }

    #[cfg(feature = "print-testcase")]
    fn to_test_case_string(&self) -> Option<String> {
        use std::fmt::Write;
        use crate::traits::Message;

        let mut s = String::new();

        writeln!(s, "test SMSG_COOLDOWN_CHEAT {{").unwrap();
        // Members
        writeln!(s, "    unit = {};", self.unit.guid()).unwrap();

        writeln!(s, "}} [").unwrap();

        let [a, b] = 10_u16.to_be_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* size */").unwrap();
        let [a, b] = 481_u16.to_le_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* opcode */").unwrap();
        let mut bytes: Vec<u8> = Vec::new();
        self.write_into_vec(&mut bytes).unwrap();
        let mut bytes = bytes.into_iter();

        crate::util::write_bytes(&mut s, &mut bytes, 8, "unit", "    ");


        writeln!(s, "] {{").unwrap();
        writeln!(s, "    versions = \"{}\";", std::env::var("WOWM_TEST_CASE_WORLD_VERSION").unwrap_or("1.12".to_string())).unwrap();
        writeln!(s, "}}\n").unwrap();

        Some(s)
    }

    fn size_without_header(&self) -> u32 {
        8
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // unit: Guid
        w.write_all(&self.unit.guid().to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(481, "SMSG_COOLDOWN_CHEAT", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_COOLDOWN_CHEAT {}

