use std::io::{Read, Write};

use crate::vanilla::{
    CorpseQueryResult, Map, Vector3d,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/queries/msg_corpse_query_server.wowm:8`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/queries/msg_corpse_query_server.wowm#L8):
/// ```text
/// smsg MSG_CORPSE_QUERY_Server = 0x0216 {
///     CorpseQueryResult result;
///     if (result == FOUND) {
///         Map map;
///         Vector3d position;
///         Map corpse_map;
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum MSG_CORPSE_QUERY_Server {
    NotFound,
    Found {
        corpse_map: Map,
        map: Map,
        position: Vector3d,
    },
}

impl crate::private::Sealed for MSG_CORPSE_QUERY_Server {}
impl MSG_CORPSE_QUERY_Server {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(1..=21).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // result: CorpseQueryResult
        let result = crate::util::read_u8_le(&mut r)?.try_into()?;

        let result_if = match result {
            CorpseQueryResult::NotFound => MSG_CORPSE_QUERY_Server::NotFound,
            CorpseQueryResult::Found => {
                // map: Map
                let map = crate::util::read_u32_le(&mut r)?.try_into()?;

                // position: Vector3d
                let position = crate::util::vanilla_tbc_wrath_vector3d_read(&mut r)?;

                // corpse_map: Map
                let corpse_map = crate::util::read_u32_le(&mut r)?.try_into()?;

                MSG_CORPSE_QUERY_Server::Found {
                    corpse_map,
                    map,
                    position,
                }
            }
        };

        Ok(result_if)
    }

}

impl crate::Message for MSG_CORPSE_QUERY_Server {
    const OPCODE: u32 = 0x0216;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "MSG_CORPSE_QUERY_Server"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // result: CorpseQueryResult
        w.write_all(&(self.as_int().to_le_bytes()))?;

        match &self {
            MSG_CORPSE_QUERY_Server::Found {
                corpse_map,
                map,
                position,
            } => {
                // map: Map
                w.write_all(&(map.as_int().to_le_bytes()))?;

                // position: Vector3d
                crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(&position, &mut w)?;

                // corpse_map: Map
                w.write_all(&(corpse_map.as_int().to_le_bytes()))?;

            }
            _ => {}
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(534, "MSG_CORPSE_QUERY_Server", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for MSG_CORPSE_QUERY_Server {}

impl MSG_CORPSE_QUERY_Server {
    pub(crate) const fn size(&self) -> usize {
        (match self {
            Self::Found {
                ..
            } => {
                1
                + 4 // corpse_map: Map
                + 4 // map: Map
                + 12 // position: Vector3d
            }
            _ => 1,
        }) // result: MSG_CORPSE_QUERY_Server
    }
}

impl Default for MSG_CORPSE_QUERY_Server {
    fn default() -> Self {
        // First enumerator without any fields
        Self::NotFound
    }
}

impl MSG_CORPSE_QUERY_Server {
    pub(crate) const fn as_int(&self) -> u8 {
        match self {
            Self::NotFound => 0,
            Self::Found { .. } => 1,
        }
    }

}

impl std::fmt::Display for MSG_CORPSE_QUERY_Server {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => f.write_str("NotFound"),
            Self::Found{ .. } => f.write_str("Found"),
        }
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
    const RAW0: [u8; 25] = [ 0x00, 0x17, 0x16, 0x02, 0x01, 0x01, 0x00, 0x00, 0x00,
         0xB0, 0x3D, 0x2A, 0xC4, 0x04, 0xC0, 0x87, 0xC5, 0x06, 0x04, 0x32, 0x42,
         0x01, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> MSG_CORPSE_QUERY_Server {
        MSG_CORPSE_QUERY_Server::Found {
            corpse_map: Map::Kalimdor,
            map: Map::Kalimdor,
            position: Vector3d {
                x: -680.96387_f32,
                y: -4344.002_f32,
                z: 44.50393_f32,
            },
        }
    }

    // Generated from `wow_message_parser/wowm/world/queries/msg_corpse_query_server.wowm` line 31.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn msg_corpse_query_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_CORPSE_QUERY(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_CORPSE_QUERY, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/queries/msg_corpse_query_server.wowm` line 31.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_msg_corpse_query_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_CORPSE_QUERY(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_CORPSE_QUERY, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/queries/msg_corpse_query_server.wowm` line 31.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_msg_corpse_query_server0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::MSG_CORPSE_QUERY(t) => t,
            opcode => panic!("incorrect opcode. Expected MSG_CORPSE_QUERY, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

