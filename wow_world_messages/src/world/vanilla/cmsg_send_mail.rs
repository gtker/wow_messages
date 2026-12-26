use std::io::{Read, Write};

use crate::Guid;
use crate::shared::gold_vanilla_tbc_wrath::Gold;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/mail/cmsg_send_mail.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/mail/cmsg_send_mail.wowm#L1):
/// ```text
/// cmsg CMSG_SEND_MAIL = 0x0238 {
///     Guid mailbox;
///     CString receiver;
///     CString subject;
///     CString body;
///     u32 stationery;
///     u32 package;
///     Guid item;
///     Gold money;
///     u32 cash_on_delivery_amount;
///     u64 unknown3;
///     u8 unknown4;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CMSG_SEND_MAIL {
    pub mailbox: Guid,
    pub receiver: String,
    pub subject: String,
    pub body: String,
    pub stationery: u32,
    pub package: u32,
    pub item: Guid,
    pub money: Gold,
    pub cash_on_delivery_amount: u32,
    /// cmangos/vmangos/azerothcore: const 0
    pub unknown3: u64,
    /// cmangos/vmangos/azerothcore: const 0
    pub unknown4: u8,
}

impl crate::private::Sealed for CMSG_SEND_MAIL {}
impl CMSG_SEND_MAIL {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(44..=12329).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // mailbox: Guid
        let mailbox = crate::util::read_guid(&mut r)?;

        // receiver: CString
        let receiver = {
            let receiver = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(receiver)?
        };

        // subject: CString
        let subject = {
            let subject = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(subject)?
        };

        // body: CString
        let body = {
            let body = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(body)?
        };

        // stationery: u32
        let stationery = crate::util::read_u32_le(&mut r)?;

        // package: u32
        let package = crate::util::read_u32_le(&mut r)?;

        // item: Guid
        let item = crate::util::read_guid(&mut r)?;

        // money: Gold
        let money = Gold::new(crate::util::read_u32_le(&mut r)?);

        // cash_on_delivery_amount: u32
        let cash_on_delivery_amount = crate::util::read_u32_le(&mut r)?;

        // unknown3: u64
        let unknown3 = crate::util::read_u64_le(&mut r)?;

        // unknown4: u8
        let unknown4 = crate::util::read_u8_le(&mut r)?;

        Ok(Self {
            mailbox,
            receiver,
            subject,
            body,
            stationery,
            package,
            item,
            money,
            cash_on_delivery_amount,
            unknown3,
            unknown4,
        })
    }

}

impl crate::Message for CMSG_SEND_MAIL {
    const OPCODE: u32 = 0x0238;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_SEND_MAIL"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // mailbox: Guid
        w.write_all(&self.mailbox.guid().to_le_bytes())?;

        // receiver: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.receiver.as_bytes().iter().next_back(), Some(&0_u8), "String `receiver` must not be null-terminated.");
        w.write_all(self.receiver.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // subject: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.subject.as_bytes().iter().next_back(), Some(&0_u8), "String `subject` must not be null-terminated.");
        w.write_all(self.subject.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // body: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.body.as_bytes().iter().next_back(), Some(&0_u8), "String `body` must not be null-terminated.");
        w.write_all(self.body.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // stationery: u32
        w.write_all(&self.stationery.to_le_bytes())?;

        // package: u32
        w.write_all(&self.package.to_le_bytes())?;

        // item: Guid
        w.write_all(&self.item.guid().to_le_bytes())?;

        // money: Gold
        w.write_all((self.money.as_int()).to_le_bytes().as_slice())?;

        // cash_on_delivery_amount: u32
        w.write_all(&self.cash_on_delivery_amount.to_le_bytes())?;

        // unknown3: u64
        w.write_all(&self.unknown3.to_le_bytes())?;

        // unknown4: u8
        w.write_all(&self.unknown4.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(568, "CMSG_SEND_MAIL", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_SEND_MAIL {}

impl CMSG_SEND_MAIL {
    pub(crate) fn size(&self) -> usize {
        8 // mailbox: Guid
        + self.receiver.len() + 1 // receiver: CString
        + self.subject.len() + 1 // subject: CString
        + self.body.len() + 1 // body: CString
        + 4 // stationery: u32
        + 4 // package: u32
        + 8 // item: Guid
        + 4 // money: Gold
        + 4 // cash_on_delivery_amount: u32
        + 8 // unknown3: u64
        + 1 // unknown4: u8
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 154] = [ 0x00, 0x98, 0x38, 0x02, 0x00, 0x00, 0x13, 0x67, 0x00,
         0x03, 0x33, 0x02, 0x10, 0xF1, 0x48, 0x75, 0x6D, 0x77, 0x61, 0x72, 0x00,
         0x54, 0x68, 0x69, 0x73, 0x20, 0x69, 0x73, 0x20, 0x6D, 0x79, 0x20, 0x73,
         0x75, 0x62, 0x6A, 0x65, 0x63, 0x74, 0x00, 0x48, 0x65, 0x6C, 0x6C, 0x6F,
         0x2C, 0x0A, 0x0A, 0x54, 0x68, 0x69, 0x73, 0x20, 0x69, 0x73, 0x20, 0x6D,
         0x79, 0x20, 0x74, 0x65, 0x78, 0x74, 0x20, 0x69, 0x6E, 0x73, 0x69, 0x64,
         0x65, 0x20, 0x6D, 0x79, 0x20, 0x6C, 0x65, 0x74, 0x74, 0x65, 0x72, 0x2E,
         0x0A, 0x0A, 0x49, 0x20, 0x61, 0x6D, 0x20, 0x73, 0x65, 0x6E, 0x64, 0x69,
         0x6E, 0x67, 0x20, 0x61, 0x6E, 0x20, 0x69, 0x74, 0x65, 0x6D, 0x20, 0x61,
         0x73, 0x20, 0x77, 0x65, 0x6C, 0x6C, 0x20, 0x61, 0x73, 0x20, 0x67, 0x6F,
         0x6C, 0x64, 0x2E, 0x00, 0x29, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x27, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0xDB, 0x27, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, ];

    pub(crate) fn expected0() -> CMSG_SEND_MAIL {
        CMSG_SEND_MAIL {
            mailbox: Guid::new(0xF110023303006713),
            receiver: String::from("Humwar"),
            subject: String::from("This is my subject"),
            body: String::from("Hello,

This is my text inside my letter.

I am sending an item as well as gold."),
            stationery: 0x29,
            package: 0x0,
            item: Guid::new(0x4000000000000027),
            money: Gold::try_from(0x27DB).unwrap(),
            cash_on_delivery_amount: 0x0,
            unknown3: 0x0,
            unknown4: 0x0,
        }

    }

    // Generated from `wow_message_parser/wowm/world/mail/cmsg_send_mail.wowm` line 19.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_send_mail0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_SEND_MAIL(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_SEND_MAIL, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/mail/cmsg_send_mail.wowm` line 19.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_send_mail0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_SEND_MAIL(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_SEND_MAIL, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/mail/cmsg_send_mail.wowm` line 19.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_send_mail0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_SEND_MAIL(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_SEND_MAIL, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

