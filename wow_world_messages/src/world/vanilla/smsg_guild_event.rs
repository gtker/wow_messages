use std::io::{Read, Write};

use crate::Guid;
use crate::vanilla::GuildEvent;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/guild/smsg_guild_event.wowm:55`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/guild/smsg_guild_event.wowm#L55):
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

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_GUILD_EVENT {}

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

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 22] = [ 0x00, 0x14, 0x92, 0x00, 0x03, 0x01, 0x4E, 0x65, 0x72,
         0x6F, 0x67, 0x75, 0x65, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, ];

    pub(crate) fn expected0() -> SMSG_GUILD_EVENT {
        SMSG_GUILD_EVENT {
            event: GuildEvent::Joined,
            event_descriptions: vec![ "Nerogue".to_string(), ],
            has_guid: Some(SMSG_GUILD_EVENT_has_guid {
                guid: Guid::new(0x4),
            })
        }

    }

    // Generated from `wow_message_parser/wowm/world/guild/smsg_guild_event.wowm` line 77.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_guild_event0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_EVENT(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_EVENT, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/smsg_guild_event.wowm` line 77.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_guild_event0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_EVENT(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_EVENT, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/guild/smsg_guild_event.wowm` line 77.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_guild_event0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_EVENT(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_EVENT, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_GUILD_EVENT_has_guid {
    pub guid: Guid,
}

