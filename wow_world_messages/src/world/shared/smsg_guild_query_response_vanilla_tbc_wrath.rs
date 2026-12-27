use std::io::{Read, Write};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/queries/smsg_guild_query_response.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/queries/smsg_guild_query_response.wowm#L1):
/// ```text
/// smsg SMSG_GUILD_QUERY_RESPONSE = 0x0055 {
///     u32 id;
///     CString name;
///     CString[10] rank_names;
///     u32 emblem_style;
///     u32 emblem_color;
///     u32 border_style;
///     u32 border_color;
///     u32 background_color;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_GUILD_QUERY_RESPONSE {
    pub id: u32,
    pub name: String,
    pub rank_names: [String; 10],
    pub emblem_style: u32,
    pub emblem_color: u32,
    pub border_style: u32,
    pub border_color: u32,
    pub background_color: u32,
}

impl crate::private::Sealed for SMSG_GUILD_QUERY_RESPONSE {}
impl SMSG_GUILD_QUERY_RESPONSE {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(35..=45080).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // id: u32
        let id = crate::util::read_u32_le(&mut r)?;

        // name: CString
        let name = {
            let name = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(name)?
        };

        // rank_names: CString[10]
        let rank_names = {
            let mut rank_names = [(); 10].map(|_| String::default());
            for i in rank_names.iter_mut() {
                let s = crate::util::read_c_string_to_vec(&mut r)?;
                *i = String::from_utf8(s)?;
            }
            rank_names
        };

        // emblem_style: u32
        let emblem_style = crate::util::read_u32_le(&mut r)?;

        // emblem_color: u32
        let emblem_color = crate::util::read_u32_le(&mut r)?;

        // border_style: u32
        let border_style = crate::util::read_u32_le(&mut r)?;

        // border_color: u32
        let border_color = crate::util::read_u32_le(&mut r)?;

        // background_color: u32
        let background_color = crate::util::read_u32_le(&mut r)?;

        Ok(Self {
            id,
            name,
            rank_names,
            emblem_style,
            emblem_color,
            border_style,
            border_color,
            background_color,
        })
    }

}

impl crate::Message for SMSG_GUILD_QUERY_RESPONSE {
    const OPCODE: u32 = 0x0055;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_GUILD_QUERY_RESPONSE"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // id: u32
        w.write_all(&self.id.to_le_bytes())?;

        // name: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.name.as_bytes().iter().next_back(), Some(&0_u8), "String `name` must not be null-terminated.");
        w.write_all(self.name.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // rank_names: CString[10]
        for i in self.rank_names.iter() {
            w.write_all(i.as_bytes())?;
            w.write_all(&[0])?;
        }

        // emblem_style: u32
        w.write_all(&self.emblem_style.to_le_bytes())?;

        // emblem_color: u32
        w.write_all(&self.emblem_color.to_le_bytes())?;

        // border_style: u32
        w.write_all(&self.border_style.to_le_bytes())?;

        // border_color: u32
        w.write_all(&self.border_color.to_le_bytes())?;

        // background_color: u32
        w.write_all(&self.background_color.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(85, "SMSG_GUILD_QUERY_RESPONSE", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_GUILD_QUERY_RESPONSE {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_GUILD_QUERY_RESPONSE {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_GUILD_QUERY_RESPONSE {}

impl SMSG_GUILD_QUERY_RESPONSE {
    pub(crate) fn size(&self) -> usize {
        4 // id: u32
        + self.name.len() + 1 // name: CString
        + self.rank_names.iter().fold(0, |acc, x| acc + x.len() + 1) // rank_names: CString[10]
        + 4 // emblem_style: u32
        + 4 // emblem_color: u32
        + 4 // border_style: u32
        + 4 // border_color: u32
        + 4 // background_color: u32
    }
}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 92] = [ 0x00, 0x5A, 0x55, 0x00, 0x01, 0x00, 0x00, 0x00, 0x4D,
         0x79, 0x20, 0x47, 0x75, 0x69, 0x6C, 0x64, 0x20, 0x4E, 0x61, 0x6D, 0x65,
         0x00, 0x47, 0x75, 0x69, 0x6C, 0x64, 0x20, 0x4D, 0x61, 0x73, 0x74, 0x65,
         0x72, 0x00, 0x4F, 0x66, 0x66, 0x69, 0x63, 0x65, 0x72, 0x00, 0x56, 0x65,
         0x74, 0x65, 0x72, 0x61, 0x6E, 0x00, 0x4D, 0x65, 0x6D, 0x62, 0x65, 0x72,
         0x00, 0x49, 0x6E, 0x69, 0x74, 0x69, 0x61, 0x74, 0x65, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
         0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, ];

    pub(crate) fn expected0() -> SMSG_GUILD_QUERY_RESPONSE {
        SMSG_GUILD_QUERY_RESPONSE {
            id: 0x1,
            name: String::from("My Guild Name"),
            rank_names: [ "Guild Master".to_string(), "Officer".to_string(), "Veteran".to_string(),
                 "Member".to_string(), "Initiate".to_string(), "".to_string(), "".to_string(),
                 "".to_string(), "".to_string(), "".to_string(), ],
            emblem_style: 0xFFFFFFFF,
            emblem_color: 0xFFFFFFFF,
            border_style: 0xFFFFFFFF,
            border_color: 0xFFFFFFFF,
            background_color: 0xFFFFFFFF,
        }

    }

    // Generated from `wow_message_parser/wowm/world/queries/smsg_guild_query_response.wowm` line 14.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_guild_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/queries/smsg_guild_query_response.wowm` line 14.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_guild_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/queries/smsg_guild_query_response.wowm` line 14.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_guild_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "tbc", test))]
mod test_tbc {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::tbc::opcodes::ServerOpcodeMessage;
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 92] = [ 0x00, 0x5A, 0x55, 0x00, 0x01, 0x00, 0x00, 0x00, 0x4D,
         0x79, 0x20, 0x47, 0x75, 0x69, 0x6C, 0x64, 0x20, 0x4E, 0x61, 0x6D, 0x65,
         0x00, 0x47, 0x75, 0x69, 0x6C, 0x64, 0x20, 0x4D, 0x61, 0x73, 0x74, 0x65,
         0x72, 0x00, 0x4F, 0x66, 0x66, 0x69, 0x63, 0x65, 0x72, 0x00, 0x56, 0x65,
         0x74, 0x65, 0x72, 0x61, 0x6E, 0x00, 0x4D, 0x65, 0x6D, 0x62, 0x65, 0x72,
         0x00, 0x49, 0x6E, 0x69, 0x74, 0x69, 0x61, 0x74, 0x65, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
         0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, ];

    pub(crate) fn expected0() -> SMSG_GUILD_QUERY_RESPONSE {
        SMSG_GUILD_QUERY_RESPONSE {
            id: 0x1,
            name: String::from("My Guild Name"),
            rank_names: [ "Guild Master".to_string(), "Officer".to_string(), "Veteran".to_string(),
                 "Member".to_string(), "Initiate".to_string(), "".to_string(), "".to_string(),
                 "".to_string(), "".to_string(), "".to_string(), ],
            emblem_style: 0xFFFFFFFF,
            emblem_color: 0xFFFFFFFF,
            border_style: 0xFFFFFFFF,
            border_color: 0xFFFFFFFF,
            background_color: 0xFFFFFFFF,
        }

    }

    // Generated from `wow_message_parser/wowm/world/queries/smsg_guild_query_response.wowm` line 14.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_guild_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/queries/smsg_guild_query_response.wowm` line 14.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_guild_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/queries/smsg_guild_query_response.wowm` line 14.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_guild_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "wrath", test))]
mod test_wrath {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::wrath::opcodes::ServerOpcodeMessage;
    use crate::wrath::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 92] = [ 0x00, 0x5A, 0x55, 0x00, 0x01, 0x00, 0x00, 0x00, 0x4D,
         0x79, 0x20, 0x47, 0x75, 0x69, 0x6C, 0x64, 0x20, 0x4E, 0x61, 0x6D, 0x65,
         0x00, 0x47, 0x75, 0x69, 0x6C, 0x64, 0x20, 0x4D, 0x61, 0x73, 0x74, 0x65,
         0x72, 0x00, 0x4F, 0x66, 0x66, 0x69, 0x63, 0x65, 0x72, 0x00, 0x56, 0x65,
         0x74, 0x65, 0x72, 0x61, 0x6E, 0x00, 0x4D, 0x65, 0x6D, 0x62, 0x65, 0x72,
         0x00, 0x49, 0x6E, 0x69, 0x74, 0x69, 0x61, 0x74, 0x65, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
         0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, ];

    pub(crate) fn expected0() -> SMSG_GUILD_QUERY_RESPONSE {
        SMSG_GUILD_QUERY_RESPONSE {
            id: 0x1,
            name: String::from("My Guild Name"),
            rank_names: [ "Guild Master".to_string(), "Officer".to_string(), "Veteran".to_string(),
                 "Member".to_string(), "Initiate".to_string(), "".to_string(), "".to_string(),
                 "".to_string(), "".to_string(), "".to_string(), ],
            emblem_style: 0xFFFFFFFF,
            emblem_color: 0xFFFFFFFF,
            border_style: 0xFFFFFFFF,
            border_color: 0xFFFFFFFF,
            background_color: 0xFFFFFFFF,
        }

    }

    // Generated from `wow_message_parser/wowm/world/queries/smsg_guild_query_response.wowm` line 14.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_guild_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/queries/smsg_guild_query_response.wowm` line 14.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_guild_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/queries/smsg_guild_query_response.wowm` line 14.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_guild_query_response0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_GUILD_QUERY_RESPONSE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_GUILD_QUERY_RESPONSE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

