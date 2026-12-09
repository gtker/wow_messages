use std::io::{Read, Write};

use crate::Guid;
use wow_world_base::shared::guild_event_tbc_wrath::GuildEvent;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/guild/smsg_guild_event.wowm:66`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/guild/smsg_guild_event.wowm#L66):
/// ```text
/// smsg SMSG_GUILD_EVENT = 0x0092 {
///     GuildEvent event;
///     u8 amount_of_events;
///     CString[amount_of_events] event_descriptions;
///     optional has_guid {
///         Guid guid;
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_GUILD_EVENT {
    pub event: GuildEvent,
    pub event_descriptions: Vec<String>,
    pub has_guid: Option<SMSG_GUILD_EVENT_has_guid>,
}

impl crate::private::Sealed for SMSG_GUILD_EVENT {}
impl SMSG_GUILD_EVENT {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(2..=1048586).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // event: GuildEvent
        let event = crate::util::read_u8_le(&mut r)?.try_into()?;

        // amount_of_events: u8
        let amount_of_events = crate::util::read_u8_le(&mut r)?;

        // event_descriptions: CString[amount_of_events]
        let event_descriptions = {
            let mut event_descriptions = Vec::with_capacity(amount_of_events as usize);
            for _ in 0..amount_of_events {
                let s = crate::util::read_c_string_to_vec(&mut r)?;
                event_descriptions.push(String::from_utf8(s)?);
            }
            event_descriptions
        };

        // optional has_guid
        let current_size = {
            1 // event: GuildEvent
            + 1 // amount_of_events: u8
            + event_descriptions.iter().fold(0, |acc, x| acc + x.len() + 1) // event_descriptions: CString[amount_of_events]
        };
        let has_guid = if current_size < body_size as usize {
            // guid: Guid
            let guid = crate::util::read_guid(&mut r)?;

            Some(SMSG_GUILD_EVENT_has_guid {
                guid,
            })
        } else {
            None
        };

        Ok(Self {
            event,
            event_descriptions,
            has_guid,
        })
    }

}

impl crate::Message for SMSG_GUILD_EVENT {
    const OPCODE: u32 = 0x0092;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_GUILD_EVENT"
    }

    #[cfg(feature = "print-testcase")]
    fn to_test_case_string(&self) -> Option<String> {
        use std::fmt::Write;
        use crate::traits::Message;

        let mut s = String::new();

        writeln!(s, "test SMSG_GUILD_EVENT {{").unwrap();
        // Members
        writeln!(s, "    event = {};", self.event.as_test_case_value()).unwrap();
        writeln!(s, "    amount_of_events = {};", self.event_descriptions.len()).unwrap();
        writeln!(s, "    event_descriptions = [").unwrap();
        for v in self.event_descriptions.as_slice() {
            write!(s, "\"{v}\", ").unwrap();
        }
        writeln!(s, "    ];").unwrap();
        if let Some(has_guid) = &self.has_guid {
            writeln!(s, "    guid = {};", has_guid.guid.guid()).unwrap();
        }

        writeln!(s, "}} [").unwrap();

        let [a, b] = (u16::try_from(self.size() + 2).unwrap()).to_be_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* size */").unwrap();
        let [a, b] = 146_u16.to_le_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* opcode */").unwrap();
        let mut bytes: Vec<u8> = Vec::new();
        self.write_into_vec(&mut bytes).unwrap();
        let mut bytes = bytes.into_iter();

        crate::util::write_bytes(&mut s, &mut bytes, 1, "event", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, 1, "amount_of_events", "    ");
        if !self.event_descriptions.is_empty() {
            writeln!(s, "    /* event_descriptions: CString[amount_of_events] start */").unwrap();
            for (i, v) in self.event_descriptions.iter().enumerate() {
                crate::util::write_bytes(&mut s, &mut bytes, v.len() + 1, &format!("event_descriptions {i}"), "    ");
            }
            writeln!(s, "    /* event_descriptions: CString[amount_of_events] end */").unwrap();
        }
        if let Some(has_guid) = &self.has_guid {
            crate::util::write_bytes(&mut s, &mut bytes, 8, "guid", "    ");
        }


        writeln!(s, "] {{").unwrap();
        writeln!(s, "    versions = \"{}\";", std::env::var("WOWM_TEST_CASE_WORLD_VERSION").unwrap_or("2.4.3 3".to_string())).unwrap();
        writeln!(s, "}}\n").unwrap();

        Some(s)
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // event: GuildEvent
        w.write_all(&(self.event.as_int().to_le_bytes()))?;

        // amount_of_events: u8
        w.write_all(&(self.event_descriptions.len() as u8).to_le_bytes())?;

        // event_descriptions: CString[amount_of_events]
        for i in self.event_descriptions.iter() {
            w.write_all(i.as_bytes())?;
            w.write_all(&[0])?;
        }

        // optional has_guid
        if let Some(v) = &self.has_guid {
            // guid: Guid
            w.write_all(&v.guid.guid().to_le_bytes())?;

        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(146, "SMSG_GUILD_EVENT", body_size, a))
    }

}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_GUILD_EVENT {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_GUILD_EVENT {}

impl SMSG_GUILD_EVENT {
    pub(crate) fn size(&self) -> usize {
        1 // event: GuildEvent
        + 1 // amount_of_events: u8
        + self.event_descriptions.iter().fold(0, |acc, x| acc + x.len() + 1) // event_descriptions: CString[amount_of_events]
        + if let Some(has_guid) = &self.has_guid {
            8 // guid: Guid
        } else {
            0
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_GUILD_EVENT_has_guid {
    pub guid: Guid,
}

