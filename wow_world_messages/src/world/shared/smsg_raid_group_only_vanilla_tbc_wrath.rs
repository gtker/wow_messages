use std::io::{Read, Write};

use wow_world_base::shared::raid_group_error_vanilla_tbc_wrath::RaidGroupError;

/// used when player leaves raid group inside instance
/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/social/smsg_raid_group_only.wowm:9`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/social/smsg_raid_group_only.wowm#L9):
/// ```text
/// smsg SMSG_RAID_GROUP_ONLY = 0x0286 {
///     u32 homebind_timer;
///     RaidGroupError error;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_RAID_GROUP_ONLY {
    pub homebind_timer: u32,
    pub error: RaidGroupError,
}

impl crate::private::Sealed for SMSG_RAID_GROUP_ONLY {}
impl SMSG_RAID_GROUP_ONLY {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 8 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // homebind_timer: u32
        let homebind_timer = crate::util::read_u32_le(&mut r)?;

        // error: RaidGroupError
        let error = crate::util::read_u32_le(&mut r)?.try_into()?;

        Ok(Self {
            homebind_timer,
            error,
        })
    }

}

impl crate::Message for SMSG_RAID_GROUP_ONLY {
    const OPCODE: u32 = 0x0286;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_RAID_GROUP_ONLY"
    }

    fn size_without_header(&self) -> u32 {
        8
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // homebind_timer: u32
        w.write_all(&self.homebind_timer.to_le_bytes())?;

        // error: RaidGroupError
        w.write_all(&(self.error.as_int().to_le_bytes()))?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(646, "SMSG_RAID_GROUP_ONLY", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_RAID_GROUP_ONLY {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_RAID_GROUP_ONLY {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_RAID_GROUP_ONLY {}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 12] = [ 0x00, 0x0A, 0x86, 0x02, 0x00, 0x00, 0x00, 0x00, 0x01,
         0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_RAID_GROUP_ONLY {
        SMSG_RAID_GROUP_ONLY {
            homebind_timer: 0x0,
            error: RaidGroupError::Required,
        }

    }

    // Generated from `wow_message_parser/wowm/world/social/smsg_raid_group_only.wowm` line 16.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_raid_group_only0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_RAID_GROUP_ONLY(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_RAID_GROUP_ONLY, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/social/smsg_raid_group_only.wowm` line 16.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_raid_group_only0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_RAID_GROUP_ONLY(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_RAID_GROUP_ONLY, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/social/smsg_raid_group_only.wowm` line 16.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_raid_group_only0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_RAID_GROUP_ONLY(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_RAID_GROUP_ONLY, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 12] = [ 0x00, 0x0A, 0x86, 0x02, 0x00, 0x00, 0x00, 0x00, 0x01,
         0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_RAID_GROUP_ONLY {
        SMSG_RAID_GROUP_ONLY {
            homebind_timer: 0x0,
            error: RaidGroupError::Required,
        }

    }

    // Generated from `wow_message_parser/wowm/world/social/smsg_raid_group_only.wowm` line 16.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_raid_group_only0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_RAID_GROUP_ONLY(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_RAID_GROUP_ONLY, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/social/smsg_raid_group_only.wowm` line 16.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_raid_group_only0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_RAID_GROUP_ONLY(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_RAID_GROUP_ONLY, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/social/smsg_raid_group_only.wowm` line 16.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_raid_group_only0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_RAID_GROUP_ONLY(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_RAID_GROUP_ONLY, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 12] = [ 0x00, 0x0A, 0x86, 0x02, 0x00, 0x00, 0x00, 0x00, 0x01,
         0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_RAID_GROUP_ONLY {
        SMSG_RAID_GROUP_ONLY {
            homebind_timer: 0x0,
            error: RaidGroupError::Required,
        }

    }

    // Generated from `wow_message_parser/wowm/world/social/smsg_raid_group_only.wowm` line 16.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_raid_group_only0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_RAID_GROUP_ONLY(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_RAID_GROUP_ONLY, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/social/smsg_raid_group_only.wowm` line 16.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_raid_group_only0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_RAID_GROUP_ONLY(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_RAID_GROUP_ONLY, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/social/smsg_raid_group_only.wowm` line 16.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_raid_group_only0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_RAID_GROUP_ONLY(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_RAID_GROUP_ONLY, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(8 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

