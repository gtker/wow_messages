use std::io::{Read, Write};

use crate::shared::gold_vanilla_tbc_wrath::Gold;
use crate::vanilla::TradeSlot;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/trade/smsg_trade_status_extended.wowm:21`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/trade/smsg_trade_status_extended.wowm#L21):
/// ```text
/// smsg SMSG_TRADE_STATUS_EXTENDED = 0x0121 {
///     Bool self_player;
///     u32 trade_slot_count1;
///     u32 trade_slot_count2;
///     Gold money_in_trade;
///     Spell spell_on_lowest_slot;
///     TradeSlot[7] trade_slots;
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_TRADE_STATUS_EXTENDED {
    /// cmangos/vmangos/mangoszero: send trader or own trade windows state (last need for proper show spell apply to non-trade slot)
    pub self_player: bool,
    /// cmangos/vmangos/mangoszero: sets to 7
    /// cmangos/vmangos/mangoszero: trade slots count/number?, = next field in most cases
    pub trade_slot_count1: u32,
    /// cmangos/vmangos/mangoszero: sets to 7
    /// cmangos/vmangos/mangoszero: trade slots count/number?, = prev field in most cases
    pub trade_slot_count2: u32,
    pub money_in_trade: Gold,
    pub spell_on_lowest_slot: u32,
    /// vmangos/cmangos/mangoszero: All set to same as trade_slot_count* (7), unsure which determines how big this is. Unused slots are 0.
    pub trade_slots: [TradeSlot; 7],
}

impl crate::private::Sealed for SMSG_TRADE_STATUS_EXTENDED {}
impl SMSG_TRADE_STATUS_EXTENDED {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size != 444 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // self_player: Bool
        let self_player = crate::util::read_bool_u8(&mut r)?;

        // trade_slot_count1: u32
        let trade_slot_count1 = crate::util::read_u32_le(&mut r)?;

        // trade_slot_count2: u32
        let trade_slot_count2 = crate::util::read_u32_le(&mut r)?;

        // money_in_trade: Gold
        let money_in_trade = Gold::new(crate::util::read_u32_le(&mut r)?);

        // spell_on_lowest_slot: Spell
        let spell_on_lowest_slot = crate::util::read_u32_le(&mut r)?;

        // trade_slots: TradeSlot[7]
        let trade_slots = {
            let mut trade_slots = [TradeSlot::default(); 7];
            for i in trade_slots.iter_mut() {
                *i = TradeSlot::read(&mut r)?;
            }
            trade_slots
        };

        Ok(Self {
            self_player,
            trade_slot_count1,
            trade_slot_count2,
            money_in_trade,
            spell_on_lowest_slot,
            trade_slots,
        })
    }

}

impl crate::Message for SMSG_TRADE_STATUS_EXTENDED {
    const OPCODE: u32 = 0x0121;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_TRADE_STATUS_EXTENDED"
    }

    fn size_without_header(&self) -> u32 {
        444
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // self_player: Bool
        w.write_all(u8::from(self.self_player).to_le_bytes().as_slice())?;

        // trade_slot_count1: u32
        w.write_all(&self.trade_slot_count1.to_le_bytes())?;

        // trade_slot_count2: u32
        w.write_all(&self.trade_slot_count2.to_le_bytes())?;

        // money_in_trade: Gold
        w.write_all((self.money_in_trade.as_int()).to_le_bytes().as_slice())?;

        // spell_on_lowest_slot: Spell
        w.write_all(&self.spell_on_lowest_slot.to_le_bytes())?;

        // trade_slots: TradeSlot[7]
        for i in self.trade_slots.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(289, "SMSG_TRADE_STATUS_EXTENDED", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_TRADE_STATUS_EXTENDED {}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 448] = [ 0x01, 0xBE, 0x21, 0x01, 0x01, 0x07, 0x00, 0x00, 0x00,
         0x07, 0x00, 0x00, 0x00, 0x10, 0x27, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, ];

    pub(crate) fn expected0() -> SMSG_TRADE_STATUS_EXTENDED {
        SMSG_TRADE_STATUS_EXTENDED {
            self_player: true, 
            trade_slot_count1: 0x7,
            trade_slot_count2: 0x7,
            money_in_trade: Gold::try_from(0x2710).unwrap(),
            spell_on_lowest_slot: 0x0,
            trade_slots: [
                TradeSlot {
                    trade_slot_number: 0x0,
                    item: 0x0,
                    display_id: 0x0,
                    stack_count: 0x0,
                    wrapped: false, 
                    gift_wrapper: Guid::new(0x0),
                    enchantment: 0x0,
                    item_creator: Guid::new(0x0),
                    spell_charges: 0x0,
                    item_suffix_factor: 0x0,
                    item_random_properties_id: 0x0,
                    lock_id: 0x0,
                    max_durability: 0x0,
                    durability: 0x0,
                },
                TradeSlot {
                    trade_slot_number: 0x1,
                    item: 0x0,
                    display_id: 0x0,
                    stack_count: 0x0,
                    wrapped: false, 
                    gift_wrapper: Guid::new(0x0),
                    enchantment: 0x0,
                    item_creator: Guid::new(0x0),
                    spell_charges: 0x0,
                    item_suffix_factor: 0x0,
                    item_random_properties_id: 0x0,
                    lock_id: 0x0,
                    max_durability: 0x0,
                    durability: 0x0,
                },
                TradeSlot {
                    trade_slot_number: 0x2,
                    item: 0x0,
                    display_id: 0x0,
                    stack_count: 0x0,
                    wrapped: false, 
                    gift_wrapper: Guid::new(0x0),
                    enchantment: 0x0,
                    item_creator: Guid::new(0x0),
                    spell_charges: 0x0,
                    item_suffix_factor: 0x0,
                    item_random_properties_id: 0x0,
                    lock_id: 0x0,
                    max_durability: 0x0,
                    durability: 0x0,
                },
                TradeSlot {
                    trade_slot_number: 0x3,
                    item: 0x0,
                    display_id: 0x0,
                    stack_count: 0x0,
                    wrapped: false, 
                    gift_wrapper: Guid::new(0x0),
                    enchantment: 0x0,
                    item_creator: Guid::new(0x0),
                    spell_charges: 0x0,
                    item_suffix_factor: 0x0,
                    item_random_properties_id: 0x0,
                    lock_id: 0x0,
                    max_durability: 0x0,
                    durability: 0x0,
                },
                TradeSlot {
                    trade_slot_number: 0x4,
                    item: 0x0,
                    display_id: 0x0,
                    stack_count: 0x0,
                    wrapped: false, 
                    gift_wrapper: Guid::new(0x0),
                    enchantment: 0x0,
                    item_creator: Guid::new(0x0),
                    spell_charges: 0x0,
                    item_suffix_factor: 0x0,
                    item_random_properties_id: 0x0,
                    lock_id: 0x0,
                    max_durability: 0x0,
                    durability: 0x0,
                },
                TradeSlot {
                    trade_slot_number: 0x5,
                    item: 0x0,
                    display_id: 0x0,
                    stack_count: 0x0,
                    wrapped: false, 
                    gift_wrapper: Guid::new(0x0),
                    enchantment: 0x0,
                    item_creator: Guid::new(0x0),
                    spell_charges: 0x0,
                    item_suffix_factor: 0x0,
                    item_random_properties_id: 0x0,
                    lock_id: 0x0,
                    max_durability: 0x0,
                    durability: 0x0,
                },
                TradeSlot {
                    trade_slot_number: 0x6,
                    item: 0x0,
                    display_id: 0x0,
                    stack_count: 0x0,
                    wrapped: false, 
                    gift_wrapper: Guid::new(0x0),
                    enchantment: 0x0,
                    item_creator: Guid::new(0x0),
                    spell_charges: 0x0,
                    item_suffix_factor: 0x0,
                    item_random_properties_id: 0x0,
                    lock_id: 0x0,
                    max_durability: 0x0,
                    durability: 0x0,
                },
            ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/trade/smsg_trade_status_extended.wowm` line 82.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_trade_status_extended0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_TRADE_STATUS_EXTENDED(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_TRADE_STATUS_EXTENDED, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(444 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/trade/smsg_trade_status_extended.wowm` line 82.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_trade_status_extended0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_TRADE_STATUS_EXTENDED(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_TRADE_STATUS_EXTENDED, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(444 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/trade/smsg_trade_status_extended.wowm` line 82.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_trade_status_extended0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_TRADE_STATUS_EXTENDED(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_TRADE_STATUS_EXTENDED, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(444 + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

