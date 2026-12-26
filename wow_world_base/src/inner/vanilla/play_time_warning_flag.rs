/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/login_logout/smsg_play_time_warning.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/login_logout/smsg_play_time_warning.wowm#L1):
/// ```text
/// flag PlayTimeWarningFlag : u32 {
///     APPROACHING_PARTIAL_PLAY_TIME = 0x1000;
///     APPROACHING_NO_PLAY_TIME = 0x2000;
///     UNHEALTHY_TIME = 0x80000000;
/// }
/// ```
#[derive(Debug, PartialEq, Eq, Hash, Ord, PartialOrd, Copy, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct PlayTimeWarningFlag {
    inner: u32,
}

#[cfg(feature = "print-testcase")]
impl PlayTimeWarningFlag {
    #[allow(clippy::missing_const_for_fn)]
    pub fn as_test_case_value(&self) -> String {
        use std::fmt::Write;
        let mut s = String::new();
        let mut first = true;
        if self.is_approaching_partial_play_time() {
            if !first {
                write!(s, " | ").unwrap();
            }
            write!(s, "APPROACHING_PARTIAL_PLAY_TIME").unwrap();
            first = false;
        }
        if self.is_approaching_no_play_time() {
            if !first {
                write!(s, " | ").unwrap();
            }
            write!(s, "APPROACHING_NO_PLAY_TIME").unwrap();
            first = false;
        }
        if self.is_unhealthy_time() {
            if !first {
                write!(s, " | ").unwrap();
            }
            write!(s, "UNHEALTHY_TIME").unwrap();
            first = false;
        }
        if first {
            write!(s, "NONE").unwrap();
        }
        s
    }

}

impl PlayTimeWarningFlag {
    pub const fn new(inner: u32) -> Self {
        Self { inner }
    }

    pub const APPROACHING_PARTIAL_PLAY_TIME: u32 = 0x1000;
    pub const APPROACHING_NO_PLAY_TIME: u32 = 0x2000;
    pub const UNHEALTHY_TIME: u32 = 0x80000000;

    pub const fn empty() -> Self {
        Self { inner: 0 }
    }

    pub const fn is_empty(&self) -> bool {
        self.inner == 0
    }

    pub const fn all() -> Self {
        Self {
            inner: Self::APPROACHING_PARTIAL_PLAY_TIME
                | Self::APPROACHING_NO_PLAY_TIME
                | Self::UNHEALTHY_TIME
        }
    }

    pub const fn is_approaching_partial_play_time(&self) -> bool {
        (self.inner & Self::APPROACHING_PARTIAL_PLAY_TIME) != 0
    }

    pub const fn new_approaching_partial_play_time() -> Self {
        Self { inner: Self::APPROACHING_PARTIAL_PLAY_TIME }
    }

    pub fn set_approaching_partial_play_time(&mut self) -> Self {
        self.inner |= Self::APPROACHING_PARTIAL_PLAY_TIME;
        *self
    }

    pub fn clear_approaching_partial_play_time(&mut self) -> Self {
        self.inner &= Self::APPROACHING_PARTIAL_PLAY_TIME.reverse_bits();
        *self
    }

    pub const fn is_approaching_no_play_time(&self) -> bool {
        (self.inner & Self::APPROACHING_NO_PLAY_TIME) != 0
    }

    pub const fn new_approaching_no_play_time() -> Self {
        Self { inner: Self::APPROACHING_NO_PLAY_TIME }
    }

    pub fn set_approaching_no_play_time(&mut self) -> Self {
        self.inner |= Self::APPROACHING_NO_PLAY_TIME;
        *self
    }

    pub fn clear_approaching_no_play_time(&mut self) -> Self {
        self.inner &= Self::APPROACHING_NO_PLAY_TIME.reverse_bits();
        *self
    }

    pub const fn is_unhealthy_time(&self) -> bool {
        (self.inner & Self::UNHEALTHY_TIME) != 0
    }

    pub const fn new_unhealthy_time() -> Self {
        Self { inner: Self::UNHEALTHY_TIME }
    }

    pub fn set_unhealthy_time(&mut self) -> Self {
        self.inner |= Self::UNHEALTHY_TIME;
        *self
    }

    pub fn clear_unhealthy_time(&mut self) -> Self {
        self.inner &= Self::UNHEALTHY_TIME.reverse_bits();
        *self
    }

    pub const fn as_int(&self) -> u32 {
        self.inner
    }

}

impl std::fmt::UpperHex for PlayTimeWarningFlag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::UpperHex::fmt(&self.inner, f)
    }
}

impl std::fmt::LowerHex for PlayTimeWarningFlag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::LowerHex::fmt(&self.inner, f)
    }
}

impl std::fmt::Octal for PlayTimeWarningFlag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Octal::fmt(&self.inner, f)
    }
}

impl std::fmt::Binary for PlayTimeWarningFlag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Binary::fmt(&self.inner, f)
    }
}

impl std::ops::BitAnd for PlayTimeWarningFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self::Output {
        Self { inner: self.inner.bitand(rhs.inner), }
    }
}

impl std::ops::BitAndAssign for PlayTimeWarningFlag {
    fn bitand_assign(&mut self, rhs: Self) {
        self.inner.bitand_assign(rhs.inner)
    }
}

impl std::ops::BitOr for PlayTimeWarningFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Self { inner: self.inner.bitor(rhs.inner), }
    }
}

impl std::ops::BitOrAssign for PlayTimeWarningFlag {
    fn bitor_assign(&mut self, rhs: Self) {
        self.inner.bitor_assign(rhs.inner)
    }
}

impl std::ops::BitXor for PlayTimeWarningFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self::Output {
        Self { inner: self.inner.bitxor(rhs.inner), }
    }
}

impl std::ops::BitXorAssign for PlayTimeWarningFlag {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.inner.bitxor_assign(rhs.inner)
    }
}

impl From<u32> for PlayTimeWarningFlag {
    fn from(value: u32) -> Self {
        Self::new(value)
    }
}

impl From<u8> for PlayTimeWarningFlag {
    fn from(value: u8) -> Self {
        Self::new(value.into())
    }
}

impl From<u16> for PlayTimeWarningFlag {
    fn from(value: u16) -> Self {
        Self::new(value.into())
    }
}

impl TryFrom<u64> for PlayTimeWarningFlag {
    type Error = u64;
    fn try_from(value: u64) -> Result<Self, Self::Error> {
        let a = TryInto::<u32>::try_into(value).ok().ok_or(value)?;
        Ok(Self::new(a))
    }
}

impl TryFrom<i8> for PlayTimeWarningFlag {
    type Error = i8;
    fn try_from(value: i8) -> Result<Self, Self::Error> {
        let v = u8::from_le_bytes(value.to_le_bytes());
        Ok(Self::new(v.into()))
    }
}

impl TryFrom<i16> for PlayTimeWarningFlag {
    type Error = i16;
    fn try_from(value: i16) -> Result<Self, Self::Error> {
        let v = u16::from_le_bytes(value.to_le_bytes());
        Ok(Self::new(v.into()))
    }
}

impl From<i32> for PlayTimeWarningFlag {
    fn from(value: i32) -> Self {
        Self::new(u32::from_le_bytes(value.to_le_bytes()))
    }
}

impl TryFrom<i64> for PlayTimeWarningFlag {
    type Error = i64;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        let v = u64::from_le_bytes(value.to_le_bytes());
        let a = TryInto::<u32>::try_into(v).ok().ok_or(value)?;
        Ok(Self::new(a))
    }
}

impl TryFrom<usize> for PlayTimeWarningFlag {
    type Error = usize;
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        let a = TryInto::<u32>::try_into(value).ok().ok_or(value)?;
        Ok(Self::new(a))
    }
}

