use std::io::{Read, Write};

use crate::Guid;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_bidder_items.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_bidder_items.wowm#L1):
/// ```text
/// cmsg CMSG_AUCTION_LIST_BIDDER_ITEMS = 0x0264 {
///     Guid auctioneer;
///     u32 start_from_page;
///     u32 amount_of_outbid_items;
///     u32[amount_of_outbid_items] outbid_item_ids;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CMSG_AUCTION_LIST_BIDDER_ITEMS {
    pub auctioneer: Guid,
    pub start_from_page: u32,
    pub outbid_item_ids: Vec<u32>,
}

impl crate::private::Sealed for CMSG_AUCTION_LIST_BIDDER_ITEMS {}
impl CMSG_AUCTION_LIST_BIDDER_ITEMS {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(16..=10240).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // auctioneer: Guid
        let auctioneer = crate::util::read_guid(&mut r)?;

        // start_from_page: u32
        let start_from_page = crate::util::read_u32_le(&mut r)?;

        // amount_of_outbid_items: u32
        let amount_of_outbid_items = crate::util::read_u32_le(&mut r)?;

        // outbid_item_ids: u32[amount_of_outbid_items]
        let outbid_item_ids = {
            let mut outbid_item_ids = Vec::with_capacity(amount_of_outbid_items as usize);

            let allocation_size = u64::from(amount_of_outbid_items) * 4;
            if allocation_size > crate::errors::MAX_ALLOCATION_SIZE_WRATH {
                return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
            }

            for _ in 0..amount_of_outbid_items {
                outbid_item_ids.push(crate::util::read_u32_le(&mut r)?);
            }
            outbid_item_ids
        };

        Ok(Self {
            auctioneer,
            start_from_page,
            outbid_item_ids,
        })
    }

}

impl crate::Message for CMSG_AUCTION_LIST_BIDDER_ITEMS {
    const OPCODE: u32 = 0x0264;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "CMSG_AUCTION_LIST_BIDDER_ITEMS"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // auctioneer: Guid
        w.write_all(&self.auctioneer.guid().to_le_bytes())?;

        // start_from_page: u32
        w.write_all(&self.start_from_page.to_le_bytes())?;

        // amount_of_outbid_items: u32
        w.write_all(&(self.outbid_item_ids.len() as u32).to_le_bytes())?;

        // outbid_item_ids: u32[amount_of_outbid_items]
        for i in self.outbid_item_ids.iter() {
            w.write_all(&i.to_le_bytes())?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(612, "CMSG_AUCTION_LIST_BIDDER_ITEMS", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ClientMessage for CMSG_AUCTION_LIST_BIDDER_ITEMS {}

#[cfg(feature = "tbc")]
impl crate::tbc::ClientMessage for CMSG_AUCTION_LIST_BIDDER_ITEMS {}

#[cfg(feature = "wrath")]
impl crate::wrath::ClientMessage for CMSG_AUCTION_LIST_BIDDER_ITEMS {}

impl CMSG_AUCTION_LIST_BIDDER_ITEMS {
    pub(crate) fn size(&self) -> usize {
        8 // auctioneer: Guid
        + 4 // start_from_page: u32
        + 4 // amount_of_outbid_items: u32
        + self.outbid_item_ids.len() * core::mem::size_of::<u32>() // outbid_item_ids: u32[amount_of_outbid_items]
    }
}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 22] = [ 0x00, 0x14, 0x64, 0x02, 0x00, 0x00, 0x5B, 0x37, 0x01,
         0x2B, 0x3D, 0x00, 0x30, 0xF1, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, ];

    pub(crate) fn expected0() -> CMSG_AUCTION_LIST_BIDDER_ITEMS {
        CMSG_AUCTION_LIST_BIDDER_ITEMS {
            auctioneer: Guid::new(0xF130003D2B01375B),
            start_from_page: 0x0,
            outbid_item_ids: vec![ ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_bidder_items.wowm` line 10.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_auction_list_bidder_items0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUCTION_LIST_BIDDER_ITEMS(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUCTION_LIST_BIDDER_ITEMS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_bidder_items.wowm` line 10.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_auction_list_bidder_items0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUCTION_LIST_BIDDER_ITEMS(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUCTION_LIST_BIDDER_ITEMS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_bidder_items.wowm` line 10.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_auction_list_bidder_items0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUCTION_LIST_BIDDER_ITEMS(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUCTION_LIST_BIDDER_ITEMS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "tbc", test))]
mod test_tbc {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::tbc::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 22] = [ 0x00, 0x14, 0x64, 0x02, 0x00, 0x00, 0x5B, 0x37, 0x01,
         0x2B, 0x3D, 0x00, 0x30, 0xF1, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, ];

    pub(crate) fn expected0() -> CMSG_AUCTION_LIST_BIDDER_ITEMS {
        CMSG_AUCTION_LIST_BIDDER_ITEMS {
            auctioneer: Guid::new(0xF130003D2B01375B),
            start_from_page: 0x0,
            outbid_item_ids: vec![ ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_bidder_items.wowm` line 10.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_auction_list_bidder_items0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUCTION_LIST_BIDDER_ITEMS(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUCTION_LIST_BIDDER_ITEMS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_bidder_items.wowm` line 10.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_auction_list_bidder_items0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUCTION_LIST_BIDDER_ITEMS(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUCTION_LIST_BIDDER_ITEMS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_bidder_items.wowm` line 10.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_auction_list_bidder_items0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUCTION_LIST_BIDDER_ITEMS(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUCTION_LIST_BIDDER_ITEMS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

#[cfg(all(feature = "wrath", test))]
mod test_wrath {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::wrath::opcodes::ClientOpcodeMessage;
    use crate::Guid;
    use crate::wrath::*;

    const HEADER_SIZE: usize = 2 + 4;
    const RAW0: [u8; 22] = [ 0x00, 0x14, 0x64, 0x02, 0x00, 0x00, 0x5B, 0x37, 0x01,
         0x2B, 0x3D, 0x00, 0x30, 0xF1, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0x00, ];

    pub(crate) fn expected0() -> CMSG_AUCTION_LIST_BIDDER_ITEMS {
        CMSG_AUCTION_LIST_BIDDER_ITEMS {
            auctioneer: Guid::new(0xF130003D2B01375B),
            start_from_page: 0x0,
            outbid_item_ids: vec![ ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_bidder_items.wowm` line 10.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn cmsg_auction_list_bidder_items0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUCTION_LIST_BIDDER_ITEMS(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUCTION_LIST_BIDDER_ITEMS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_bidder_items.wowm` line 10.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_cmsg_auction_list_bidder_items0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUCTION_LIST_BIDDER_ITEMS(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUCTION_LIST_BIDDER_ITEMS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_client(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_bidder_items.wowm` line 10.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_cmsg_auction_list_bidder_items0() {
        let expected = expected0();
        let t = ClientOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ClientOpcodeMessage::CMSG_AUCTION_LIST_BIDDER_ITEMS(t) => t,
            opcode => panic!("incorrect opcode. Expected CMSG_AUCTION_LIST_BIDDER_ITEMS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_client(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

