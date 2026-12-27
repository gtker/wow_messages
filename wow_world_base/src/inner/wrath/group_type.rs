/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/social/smsg_group_list.wowm:110`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/social/smsg_group_list.wowm#L110):
/// ```text
/// flag GroupType : u8 {
///     NORMAL = 0x00;
///     BG = 0x01;
///     RAID = 0x02;
///     BG_RAID = 0x03;
///     LFG_RESTRICTED = 0x04;
///     LFG = 0x08;
/// }
/// ```
#[derive(Debug, PartialEq, Eq, Hash, Ord, PartialOrd, Copy, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct GroupType {
    inner: u8,
}

#[cfg(feature = "print-testcase")]
impl GroupType {
    #[allow(clippy::missing_const_for_fn)]
    pub fn as_test_case_value(&self) -> String {
        use std::fmt::Write;
        let mut s = String::new();
        let mut first = true;
        if self.is_empty() {
            if !first {
                write!(s, " | ").unwrap();
            }
            write!(s, "NORMAL").unwrap();
            first = false;
        }
        if self.is_bg() {
            if !first {
                write!(s, " | ").unwrap();
            }
            write!(s, "BG").unwrap();
            first = false;
        }
        if self.is_raid() {
            if !first {
                write!(s, " | ").unwrap();
            }
            write!(s, "RAID").unwrap();
            first = false;
        }
        if self.is_bg_raid() {
            if !first {
                write!(s, " | ").unwrap();
            }
            write!(s, "BG_RAID").unwrap();
            first = false;
        }
        if self.is_lfg_restricted() {
            if !first {
                write!(s, " | ").unwrap();
            }
            write!(s, "LFG_RESTRICTED").unwrap();
            first = false;
        }
        if self.is_lfg() {
            if !first {
                write!(s, " | ").unwrap();
            }
            write!(s, "LFG").unwrap();
            first = false;
        }
        if first {
            write!(s, "NONE").unwrap();
        }
        s
    }

}

impl GroupType {
    pub const fn new(inner: u8) -> Self {
        Self { inner }
    }

    pub const NORMAL: u8 = 0x00;
    pub const BG: u8 = 0x01;
    pub const RAID: u8 = 0x02;
    pub const BG_RAID: u8 = 0x03;
    pub const LFG_RESTRICTED: u8 = 0x04;
    pub const LFG: u8 = 0x08;

    pub const fn empty() -> Self {
        Self { inner: 0 }
    }

    pub const fn is_empty(&self) -> bool {
        self.inner == 0
    }

    pub const fn all() -> Self {
        Self {
            inner: Self::NORMAL
                | Self::BG
                | Self::RAID
                | Self::BG_RAID
                | Self::LFG_RESTRICTED
                | Self::LFG
        }
    }

    pub const fn is_bg(&self) -> bool {
        (self.inner & Self::BG) != 0
    }

    pub const fn new_bg() -> Self {
        Self { inner: Self::BG }
    }

    pub fn set_bg(&mut self) -> Self {
        self.inner |= Self::BG;
        *self
    }

    pub fn clear_bg(&mut self) -> Self {
        self.inner &= Self::BG.reverse_bits();
        *self
    }

    pub const fn is_raid(&self) -> bool {
        (self.inner & Self::RAID) != 0
    }

    pub const fn new_raid() -> Self {
        Self { inner: Self::RAID }
    }

    pub fn set_raid(&mut self) -> Self {
        self.inner |= Self::RAID;
        *self
    }

    pub fn clear_raid(&mut self) -> Self {
        self.inner &= Self::RAID.reverse_bits();
        *self
    }

    pub const fn is_bg_raid(&self) -> bool {
        (self.inner & Self::BG_RAID) != 0
    }

    pub const fn new_bg_raid() -> Self {
        Self { inner: Self::BG_RAID }
    }

    pub fn set_bg_raid(&mut self) -> Self {
        self.inner |= Self::BG_RAID;
        *self
    }

    pub fn clear_bg_raid(&mut self) -> Self {
        self.inner &= Self::BG_RAID.reverse_bits();
        *self
    }

    pub const fn is_lfg_restricted(&self) -> bool {
        (self.inner & Self::LFG_RESTRICTED) != 0
    }

    pub const fn new_lfg_restricted() -> Self {
        Self { inner: Self::LFG_RESTRICTED }
    }

    pub fn set_lfg_restricted(&mut self) -> Self {
        self.inner |= Self::LFG_RESTRICTED;
        *self
    }

    pub fn clear_lfg_restricted(&mut self) -> Self {
        self.inner &= Self::LFG_RESTRICTED.reverse_bits();
        *self
    }

    pub const fn is_lfg(&self) -> bool {
        (self.inner & Self::LFG) != 0
    }

    pub const fn new_lfg() -> Self {
        Self { inner: Self::LFG }
    }

    pub fn set_lfg(&mut self) -> Self {
        self.inner |= Self::LFG;
        *self
    }

    pub fn clear_lfg(&mut self) -> Self {
        self.inner &= Self::LFG.reverse_bits();
        *self
    }

    pub const fn as_int(&self) -> u8 {
        self.inner
    }

}

impl std::fmt::UpperHex for GroupType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::UpperHex::fmt(&self.inner, f)
    }
}

impl std::fmt::LowerHex for GroupType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::LowerHex::fmt(&self.inner, f)
    }
}

impl std::fmt::Octal for GroupType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Octal::fmt(&self.inner, f)
    }
}

impl std::fmt::Binary for GroupType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Binary::fmt(&self.inner, f)
    }
}

impl std::ops::BitAnd for GroupType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self::Output {
        Self { inner: self.inner.bitand(rhs.inner), }
    }
}

impl std::ops::BitAndAssign for GroupType {
    fn bitand_assign(&mut self, rhs: Self) {
        self.inner.bitand_assign(rhs.inner)
    }
}

impl std::ops::BitOr for GroupType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Self { inner: self.inner.bitor(rhs.inner), }
    }
}

impl std::ops::BitOrAssign for GroupType {
    fn bitor_assign(&mut self, rhs: Self) {
        self.inner.bitor_assign(rhs.inner)
    }
}

impl std::ops::BitXor for GroupType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self::Output {
        Self { inner: self.inner.bitxor(rhs.inner), }
    }
}

impl std::ops::BitXorAssign for GroupType {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.inner.bitxor_assign(rhs.inner)
    }
}

impl From<u8> for GroupType {
    fn from(value: u8) -> Self {
        Self::new(value)
    }
}

impl TryFrom<u16> for GroupType {
    type Error = u16;
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let a = TryInto::<u8>::try_into(value).ok().ok_or(value)?;
        Ok(Self::new(a))
    }
}

impl TryFrom<u32> for GroupType {
    type Error = u32;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        let a = TryInto::<u8>::try_into(value).ok().ok_or(value)?;
        Ok(Self::new(a))
    }
}

impl TryFrom<u64> for GroupType {
    type Error = u64;
    fn try_from(value: u64) -> Result<Self, Self::Error> {
        let a = TryInto::<u8>::try_into(value).ok().ok_or(value)?;
        Ok(Self::new(a))
    }
}

impl From<i8> for GroupType {
    fn from(value: i8) -> Self {
        Self::new(u8::from_le_bytes(value.to_le_bytes()))
    }
}

impl TryFrom<i16> for GroupType {
    type Error = i16;
    fn try_from(value: i16) -> Result<Self, Self::Error> {
        let v = u16::from_le_bytes(value.to_le_bytes());
        let a = TryInto::<u8>::try_into(v).ok().ok_or(value)?;
        Ok(Self::new(a))
    }
}

impl TryFrom<i32> for GroupType {
    type Error = i32;
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        let v = u32::from_le_bytes(value.to_le_bytes());
        let a = TryInto::<u8>::try_into(v).ok().ok_or(value)?;
        Ok(Self::new(a))
    }
}

impl TryFrom<i64> for GroupType {
    type Error = i64;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        let v = u64::from_le_bytes(value.to_le_bytes());
        let a = TryInto::<u8>::try_into(v).ok().ok_or(value)?;
        Ok(Self::new(a))
    }
}

impl TryFrom<usize> for GroupType {
    type Error = usize;
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        let a = TryInto::<u8>::try_into(value).ok().ok_or(value)?;
        Ok(Self::new(a))
    }
}

