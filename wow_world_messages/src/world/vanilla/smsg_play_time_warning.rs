use std::io::{Read, Write};

use crate::vanilla::PlayTimeWarningFlag;

/// vmangos: sent for the chinese play time limit.
/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/login_logout/smsg_play_time_warning.wowm:10`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/login_logout/smsg_play_time_warning.wowm#L10):
/// ```text
/// smsg SMSG_PLAY_TIME_WARNING = 0x02F5 {
///     PlayTimeWarningFlag flag;
///     i32 time_left_in_seconds;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_PLAY_TIME_WARNING {
    pub flag: PlayTimeWarningFlag,
    pub time_left_in_seconds: i32,
}

impl crate::private::Sealed for SMSG_PLAY_TIME_WARNING {}
impl SMSG_PLAY_TIME_WARNING {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 8 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // flag: PlayTimeWarningFlag
        let flag = PlayTimeWarningFlag::new(crate::util::read_u32_le(&mut r)?);

        // time_left_in_seconds: i32
        let time_left_in_seconds = crate::util::read_i32_le(&mut r)?;

        Ok(Self {
            flag,
            time_left_in_seconds,
        })
    }

}

impl crate::Message for SMSG_PLAY_TIME_WARNING {
    const OPCODE: u32 = 0x02f5;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_PLAY_TIME_WARNING"
    }

    #[cfg(feature = "print-testcase")]
    fn to_test_case_string(&self) -> Option<String> {
        use std::fmt::Write;
        use crate::traits::Message;

        let mut s = String::new();

        writeln!(s, "test SMSG_PLAY_TIME_WARNING {{").unwrap();
        // Members
        writeln!(s, "    flag = {};", self.flag.as_test_case_value()).unwrap();
        writeln!(s, "    time_left_in_seconds = {};", self.time_left_in_seconds).unwrap();

        writeln!(s, "}} [").unwrap();

        let [a, b] = 10_u16.to_be_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* size */").unwrap();
        let [a, b] = 757_u16.to_le_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* opcode */").unwrap();
        let mut bytes: Vec<u8> = Vec::new();
        self.write_into_vec(&mut bytes).unwrap();
        let mut bytes = bytes.into_iter();

        crate::util::write_bytes(&mut s, &mut bytes, 4, "flag", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, 4, "time_left_in_seconds", "    ");


        writeln!(s, "] {{").unwrap();
        writeln!(s, "    versions = \"{}\";", std::env::var("WOWM_TEST_CASE_WORLD_VERSION").unwrap_or("1.12".to_string())).unwrap();
        writeln!(s, "}}\n").unwrap();

        Some(s)
    }

    fn size_without_header(&self) -> u32 {
        8
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // flag: PlayTimeWarningFlag
        w.write_all(&(self.flag.as_int().to_le_bytes()))?;

        // time_left_in_seconds: i32
        w.write_all(&self.time_left_in_seconds.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(757, "SMSG_PLAY_TIME_WARNING", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_PLAY_TIME_WARNING {}

