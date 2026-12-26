use std::io::{Read, Write};

use wow_world_base::shared::pet_feedback_vanilla_tbc_wrath::PetFeedback;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/pet/smsg_pet_action_feedback.wowm:10`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/pet/smsg_pet_action_feedback.wowm#L10):
/// ```text
/// smsg SMSG_PET_ACTION_FEEDBACK = 0x02C6 {
///     PetFeedback feedback;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_PET_ACTION_FEEDBACK {
    pub feedback: PetFeedback,
}

impl crate::private::Sealed for SMSG_PET_ACTION_FEEDBACK {}
impl SMSG_PET_ACTION_FEEDBACK {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 1 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // feedback: PetFeedback
        let feedback = crate::util::read_u8_le(&mut r)?.try_into()?;

        Ok(Self {
            feedback,
        })
    }

}

impl crate::Message for SMSG_PET_ACTION_FEEDBACK {
    const OPCODE: u32 = 0x02c6;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_PET_ACTION_FEEDBACK"
    }

    fn size_without_header(&self) -> u32 {
        1
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // feedback: PetFeedback
        w.write_all(&(self.feedback.as_int().to_le_bytes()))?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(710, "SMSG_PET_ACTION_FEEDBACK", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_PET_ACTION_FEEDBACK {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_PET_ACTION_FEEDBACK {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_PET_ACTION_FEEDBACK {}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 5] = [ 0x00, 0x03, 0xC6, 0x02, 0x02, ];

    pub(crate) fn expected0() -> SMSG_PET_ACTION_FEEDBACK {
        SMSG_PET_ACTION_FEEDBACK {
            feedback: PetFeedback::NothingToAttack,
        }

    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_action_feedback.wowm` line 16.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_pet_action_feedback0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_ACTION_FEEDBACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_ACTION_FEEDBACK, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(1 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_action_feedback.wowm` line 16.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_pet_action_feedback0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_ACTION_FEEDBACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_ACTION_FEEDBACK, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(1 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_action_feedback.wowm` line 16.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_pet_action_feedback0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_ACTION_FEEDBACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_ACTION_FEEDBACK, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(1 + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 5] = [ 0x00, 0x03, 0xC6, 0x02, 0x02, ];

    pub(crate) fn expected0() -> SMSG_PET_ACTION_FEEDBACK {
        SMSG_PET_ACTION_FEEDBACK {
            feedback: PetFeedback::NothingToAttack,
        }

    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_action_feedback.wowm` line 16.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_pet_action_feedback0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_ACTION_FEEDBACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_ACTION_FEEDBACK, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(1 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_action_feedback.wowm` line 16.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_pet_action_feedback0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_ACTION_FEEDBACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_ACTION_FEEDBACK, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(1 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_action_feedback.wowm` line 16.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_pet_action_feedback0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_ACTION_FEEDBACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_ACTION_FEEDBACK, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(1 + HEADER_SIZE, RAW0.len());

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
    const RAW0: [u8; 5] = [ 0x00, 0x03, 0xC6, 0x02, 0x02, ];

    pub(crate) fn expected0() -> SMSG_PET_ACTION_FEEDBACK {
        SMSG_PET_ACTION_FEEDBACK {
            feedback: PetFeedback::NothingToAttack,
        }

    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_action_feedback.wowm` line 16.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_pet_action_feedback0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_ACTION_FEEDBACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_ACTION_FEEDBACK, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(1 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_action_feedback.wowm` line 16.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_pet_action_feedback0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_ACTION_FEEDBACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_ACTION_FEEDBACK, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(1 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/pet/smsg_pet_action_feedback.wowm` line 16.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_pet_action_feedback0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_PET_ACTION_FEEDBACK(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_PET_ACTION_FEEDBACK, got {opcode:#?}"),
        };

        assert_eq!(&t, &expected);
        assert_eq!(1 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

