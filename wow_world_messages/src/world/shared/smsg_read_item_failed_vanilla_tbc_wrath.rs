use std::io::{Read, Write};

use crate::Guid;
use std::time::Duration;
use wow_world_base::shared::read_item_failed_reason_vanilla_tbc_wrath::ReadItemFailedReason;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/item/smsg_read_item_failed.wowm:12`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/item/smsg_read_item_failed.wowm#L12):
/// ```text
/// smsg SMSG_READ_ITEM_FAILED = 0x00AF {
///     Guid item;
///     ReadItemFailedReason reason;
///     if (reason == TRANSLATING) {
///         Milliseconds delay;
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_READ_ITEM_FAILED {
    pub item: Guid,
    pub reason: SMSG_READ_ITEM_FAILED_ReadItemFailedReason,
}

impl crate::private::Sealed for SMSG_READ_ITEM_FAILED {}
impl SMSG_READ_ITEM_FAILED {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(9..=13).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // item: Guid
        let item = crate::util::read_guid(&mut r)?;

        // reason: ReadItemFailedReason
        let reason = crate::util::read_u8_le(&mut r)?.try_into()?;

        let reason_if = match reason {
            ReadItemFailedReason::ShowText => SMSG_READ_ITEM_FAILED_ReadItemFailedReason::ShowText,
            ReadItemFailedReason::Translating => {
                // delay: Milliseconds
                let delay = Duration::from_millis(crate::util::read_u32_le(&mut r)?.into());

                SMSG_READ_ITEM_FAILED_ReadItemFailedReason::Translating {
                    delay,
                }
            }
            ReadItemFailedReason::Close => SMSG_READ_ITEM_FAILED_ReadItemFailedReason::Close,
        };

        Ok(Self {
            item,
            reason: reason_if,
        })
    }

}

impl crate::Message for SMSG_READ_ITEM_FAILED {
    const OPCODE: u32 = 0x00af;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_READ_ITEM_FAILED"
    }

    #[cfg(feature = "print-testcase")]
    fn to_test_case_string(&self) -> Option<String> {
        use std::fmt::Write;
        use crate::traits::Message;

        let mut s = String::new();

        writeln!(s, "test SMSG_READ_ITEM_FAILED {{").unwrap();
        // Members
        writeln!(s, "    item = {};", self.item.guid()).unwrap();
        writeln!(s, "    reason = {};", ReadItemFailedReason::try_from(self.reason.as_int()).unwrap().as_test_case_value()).unwrap();
        match &self.reason {
            crate::shared::smsg_read_item_failed_vanilla_tbc_wrath::SMSG_READ_ITEM_FAILED_ReadItemFailedReason::Translating {
                delay,
            } => {
                writeln!(s, "    delay = {};", delay.as_millis()).unwrap();
            }
            _ => {}
        }


        writeln!(s, "}} [").unwrap();

        let [a, b] = (u16::try_from(self.size() + 2).unwrap()).to_be_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* size */").unwrap();
        let [a, b] = 175_u16.to_le_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* opcode */").unwrap();
        let mut bytes: Vec<u8> = Vec::new();
        self.write_into_vec(&mut bytes).unwrap();
        let mut bytes = bytes.into_iter();

        crate::util::write_bytes(&mut s, &mut bytes, 8, "item", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, 1, "reason", "    ");
        match &self.reason {
            crate::shared::smsg_read_item_failed_vanilla_tbc_wrath::SMSG_READ_ITEM_FAILED_ReadItemFailedReason::Translating {
                delay,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 4, "delay", "    ");
            }
            _ => {}
        }



        writeln!(s, "] {{").unwrap();
        writeln!(s, "    versions = \"{}\";", std::env::var("WOWM_TEST_CASE_WORLD_VERSION").unwrap_or("1 2 3".to_string())).unwrap();
        writeln!(s, "}}\n").unwrap();

        Some(s)
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // item: Guid
        w.write_all(&self.item.guid().to_le_bytes())?;

        // reason: ReadItemFailedReason
        w.write_all(&(self.reason.as_int().to_le_bytes()))?;

        match &self.reason {
            SMSG_READ_ITEM_FAILED_ReadItemFailedReason::Translating {
                delay,
            } => {
                // delay: Milliseconds
                w.write_all((delay.as_millis() as u32).to_le_bytes().as_slice())?;

            }
            _ => {}
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(175, "SMSG_READ_ITEM_FAILED", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_READ_ITEM_FAILED {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_READ_ITEM_FAILED {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_READ_ITEM_FAILED {}

impl SMSG_READ_ITEM_FAILED {
    pub(crate) const fn size(&self) -> usize {
        8 // item: Guid
        + self.reason.size() // reason: SMSG_READ_ITEM_FAILED_ReadItemFailedReason
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SMSG_READ_ITEM_FAILED_ReadItemFailedReason {
    ShowText,
    Translating {
        delay: Duration,
    },
    Close,
}

impl Default for SMSG_READ_ITEM_FAILED_ReadItemFailedReason {
    fn default() -> Self {
        // First enumerator without any fields
        Self::ShowText
    }
}

impl SMSG_READ_ITEM_FAILED_ReadItemFailedReason {
    pub(crate) const fn as_int(&self) -> u8 {
        match self {
            Self::ShowText => 0,
            Self::Translating { .. } => 1,
            Self::Close => 2,
        }
    }

}

impl std::fmt::Display for SMSG_READ_ITEM_FAILED_ReadItemFailedReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ShowText => f.write_str("ShowText"),
            Self::Translating{ .. } => f.write_str("Translating"),
            Self::Close => f.write_str("Close"),
        }
    }
}

impl SMSG_READ_ITEM_FAILED_ReadItemFailedReason {
    pub(crate) const fn size(&self) -> usize {
        match self {
            Self::Translating {
                ..
            } => {
                1
                + 4 // delay: Milliseconds
            }
            _ => 1,
        }
    }
}

