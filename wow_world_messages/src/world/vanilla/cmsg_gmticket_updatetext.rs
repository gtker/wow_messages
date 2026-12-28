use std::io::{Read, Write};

use crate::vanilla::GmTicketType;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/gamemaster/cmsg_gmticket_updatetext.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/gamemaster/cmsg_gmticket_updatetext.wowm#L1):
/// ```text
/// cmsg CMSG_GMTICKET_UPDATETEXT = 0x0207 {
///     GmTicketType ticket_type;
///     CString message;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CMSG_GMTICKET_UPDATETEXT {
    /// cmangos does not have this field, vmangos does.
    pub ticket_type: GmTicketType,
    pub message: String,
}

impl crate::private::Sealed for CMSG_GMTICKET_UPDATETEXT {}
impl CMSG_GMTICKET_UPDATETEXT {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(2..=4097).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // ticket_type: GmTicketType
        let ticket_type = crate::util::read_u8_le(&mut r)?.try_into()?;

        // message: CString
        let message = {
            let message = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(message)?
        };

        Ok(Self {
            ticket_type,
            message,
        })
    }

}

impl crate::Message for CMSG_GMTICKET_UPDATETEXT {
    const OPCODE: u32 = 0x0207;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_GMTICKET_UPDATETEXT"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // ticket_type: GmTicketType
        w.write_all(&(self.ticket_type.as_int().to_le_bytes()))?;

        // message: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.message.as_bytes().iter().next_back(), Some(&0_u8), "String `message` must not be null-terminated.");
        w.write_all(self.message.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(519, "CMSG_GMTICKET_UPDATETEXT", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_GMTICKET_UPDATETEXT {}

impl CMSG_GMTICKET_UPDATETEXT {
    pub(crate) fn size(&self) -> usize {
        1 // ticket_type: GmTicketType
        + self.message.len() + 1 // message: CString
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ClientOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 121] = [ 0x00, 0x77, 0x07, 0x02, 0x00, 0x00, 0x02, 0x54, 0x68,
         0x69, 0x73, 0x20, 0x69, 0x73, 0x20, 0x74, 0x68, 0x65, 0x20, 0x66, 0x69,
         0x72, 0x73, 0x74, 0x20, 0x6C, 0x69, 0x6E, 0x65, 0x20, 0x6F, 0x66, 0x20,
         0x74, 0x68, 0x65, 0x20, 0x74, 0x65, 0x78, 0x74, 0x2E, 0x0A, 0x0A, 0x54,
         0x68, 0x69, 0x73, 0x20, 0x69, 0x73, 0x20, 0x74, 0x68, 0x65, 0x20, 0x74,
         0x68, 0x69, 0x72, 0x64, 0x2E, 0x0A, 0x0A, 0x0A, 0x0A, 0x0A, 0x0A, 0x54,
         0x68, 0x69, 0x73, 0x20, 0x69, 0x73, 0x20, 0x74, 0x68, 0x65, 0x20, 0x6C,
         0x61, 0x73, 0x74, 0x20, 0x6C, 0x69, 0x6E, 0x65, 0x2E, 0x0A, 0x0A, 0x0A,
         0x0A, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4A, 0x4B,
         0x4C, 0x4D, 0x4E, 0x4F, 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57,
         0x58, 0x59, 0x5A, 0x00, ];

    pub(crate) fn expected0() -> CMSG_GMTICKET_UPDATETEXT {
        CMSG_GMTICKET_UPDATETEXT {
            ticket_type: GmTicketType::BehaviorHarassment,
            message: String::from("This is the first line of the text.

This is the third.





This is the last line.



ABCDEFGHIJKLMNOPQRSTUVWXYZ"),
        }

    }

    // Generated from `wow_message_parser/wowm/world/gamemaster/cmsg_gmticket_updatetext.wowm` line 16.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_gmticket_updatetext0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_GMTICKET_UPDATETEXT(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_GMTICKET_UPDATETEXT, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/gamemaster/cmsg_gmticket_updatetext.wowm` line 16.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_gmticket_updatetext0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_GMTICKET_UPDATETEXT(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_GMTICKET_UPDATETEXT, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/gamemaster/cmsg_gmticket_updatetext.wowm` line 16.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_gmticket_updatetext0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_GMTICKET_UPDATETEXT(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_GMTICKET_UPDATETEXT, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

