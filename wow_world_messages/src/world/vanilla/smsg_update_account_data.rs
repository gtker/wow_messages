use std::io::{Read, Write};

/// Sent as response to [`CMSG_REQUEST_ACCOUNT_DATA`](crate::vanilla::CMSG_REQUEST_ACCOUNT_DATA)
/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/login_logout/smsg_update_account_data.wowm:2`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/login_logout/smsg_update_account_data.wowm#L2):
/// ```text
/// smsg SMSG_UPDATE_ACCOUNT_DATA = 0x020C {
///     u32 data_type;
///     u32 decompressed_size;
///     u8[-] compressed_data;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_UPDATE_ACCOUNT_DATA {
    pub data_type: u32,
    pub decompressed_size: u32,
    pub compressed_data: Vec<u8>,
}

impl crate::private::Sealed for SMSG_UPDATE_ACCOUNT_DATA {}
impl SMSG_UPDATE_ACCOUNT_DATA {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(8..=65543).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // data_type: u32
        let data_type = crate::util::read_u32_le(&mut r)?;

        // decompressed_size: u32
        let decompressed_size = crate::util::read_u32_le(&mut r)?;

        // compressed_data: u8[-]
        let compressed_data = {
            let mut current_size = {
                4 // data_type: u32
                + 4 // decompressed_size: u32
            };
            let mut compressed_data = Vec::with_capacity(body_size as usize - current_size);
            while current_size < (body_size as usize) {
                compressed_data.push(crate::util::read_u8_le(&mut r)?);
                current_size += 1;
            }
            compressed_data
        };

        Ok(Self {
            data_type,
            decompressed_size,
            compressed_data,
        })
    }

}

impl crate::Message for SMSG_UPDATE_ACCOUNT_DATA {
    const OPCODE: u32 = 0x020c;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_UPDATE_ACCOUNT_DATA"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // data_type: u32
        w.write_all(&self.data_type.to_le_bytes())?;

        // decompressed_size: u32
        w.write_all(&self.decompressed_size.to_le_bytes())?;

        // compressed_data: u8[-]
        for i in self.compressed_data.iter() {
            w.write_all(&i.to_le_bytes())?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(524, "SMSG_UPDATE_ACCOUNT_DATA", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_UPDATE_ACCOUNT_DATA {}

impl SMSG_UPDATE_ACCOUNT_DATA {
    pub(crate) fn size(&self) -> usize {
        4 // data_type: u32
        + 4 // decompressed_size: u32
        + self.compressed_data.len() * core::mem::size_of::<u8>() // compressed_data: u8[-]
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 78] = [ 0x00, 0x4C, 0x0C, 0x02, 0x06, 0x00, 0x00, 0x00, 0x6A,
         0x00, 0x00, 0x00, 0x78, 0x9C, 0x73, 0x2B, 0x4A, 0xCC, 0x4D, 0xB5, 0x52,
         0x08, 0x4A, 0xCC, 0x4C, 0x71, 0x2F, 0xCA, 0x2F, 0x2D, 0x70, 0x2A, 0x2D,
         0x29, 0xC9, 0xCF, 0x33, 0xE4, 0x72, 0x03, 0x89, 0xFB, 0xA4, 0x96, 0xA5,
         0xE6, 0x58, 0x29, 0x18, 0x9A, 0x71, 0x45, 0x00, 0x49, 0x4B, 0xAE, 0x48,
         0x2B, 0x05, 0x5D, 0x43, 0x73, 0x73, 0x88, 0x24, 0x86, 0x26, 0x23, 0x3C,
         0x9A, 0x2C, 0x8D, 0xB8, 0x00, 0x16, 0x28, 0x1F, 0xCB, ];

    pub(crate) fn expected0() -> SMSG_UPDATE_ACCOUNT_DATA {
        SMSG_UPDATE_ACCOUNT_DATA {
            data_type: 0x6,
            decompressed_size: 0x6A,
            compressed_data: vec![ 0x78, 0x9C, 0x73, 0x2B, 0x4A, 0xCC, 0x4D, 0xB5,
                 0x52, 0x08, 0x4A, 0xCC, 0x4C, 0x71, 0x2F, 0xCA, 0x2F, 0x2D, 0x70,
                 0x2A, 0x2D, 0x29, 0xC9, 0xCF, 0x33, 0xE4, 0x72, 0x03, 0x89, 0xFB,
                 0xA4, 0x96, 0xA5, 0xE6, 0x58, 0x29, 0x18, 0x9A, 0x71, 0x45, 0x00,
                 0x49, 0x4B, 0xAE, 0x48, 0x2B, 0x05, 0x5D, 0x43, 0x73, 0x73, 0x88,
                 0x24, 0x86, 0x26, 0x23, 0x3C, 0x9A, 0x2C, 0x8D, 0xB8, 0x00, 0x16,
                 0x28, 0x1F, 0xCB, ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/login_logout/smsg_update_account_data.wowm` line 22.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_update_account_data0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_UPDATE_ACCOUNT_DATA(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_UPDATE_ACCOUNT_DATA, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/login_logout/smsg_update_account_data.wowm` line 22.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_update_account_data0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_UPDATE_ACCOUNT_DATA(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_UPDATE_ACCOUNT_DATA, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/login_logout/smsg_update_account_data.wowm` line 22.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_update_account_data0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_UPDATE_ACCOUNT_DATA(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_UPDATE_ACCOUNT_DATA, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

