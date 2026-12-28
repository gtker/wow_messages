/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/raid/raid_target.wowm:8`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/raid/raid_target.wowm#L8):
/// ```text
/// enum RaidTargetIndex : u8 {
///     STAR = 0;
///     CIRCLE = 1;
///     DIAMOND = 2;
///     TRIANGLE = 3;
///     MOON = 4;
///     SQUARE = 5;
///     CROSS = 6;
///     SKULL = 7;
///     REQUEST_ICONS = 0xFF;
/// }
/// ```
#[derive(Debug, Default, PartialEq, Eq, Hash, Ord, PartialOrd, Copy, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum RaidTargetIndex {
    /// Yellow four-pointed star.
    #[default]
    Star,
    /// Orange circle.
    Circle,
    /// Purple diamond.
    Diamond,
    /// Green triangle.
    Triangle,
    /// White crescent moon.
    Moon,
    /// Blue square.
    Square,
    /// Red cross.
    Cross,
    /// White skull.
    Skull,
    /// Only sent by the client to request the full list of icons.
    RequestIcons,
}

impl RaidTargetIndex {
    pub const fn as_int(&self) -> u8 {
        match self {
            Self::Star => 0x0,
            Self::Circle => 0x1,
            Self::Diamond => 0x2,
            Self::Triangle => 0x3,
            Self::Moon => 0x4,
            Self::Square => 0x5,
            Self::Cross => 0x6,
            Self::Skull => 0x7,
            Self::RequestIcons => 0xff,
        }
    }

    pub const fn variants() -> [Self; 9] {
        [
            Self::Star,
            Self::Circle,
            Self::Diamond,
            Self::Triangle,
            Self::Moon,
            Self::Square,
            Self::Cross,
            Self::Skull,
            Self::RequestIcons,
        ]
    }

    pub const fn from_int(value: u8) -> Result<Self, crate::errors::EnumError> {
        match value {
            0 => Ok(Self::Star),
            1 => Ok(Self::Circle),
            2 => Ok(Self::Diamond),
            3 => Ok(Self::Triangle),
            4 => Ok(Self::Moon),
            5 => Ok(Self::Square),
            6 => Ok(Self::Cross),
            7 => Ok(Self::Skull),
            255 => Ok(Self::RequestIcons),
            v => Err(crate::errors::EnumError::new(NAME, v as i128),)
        }
    }
}

#[cfg(feature = "print-testcase")]
impl RaidTargetIndex {
    pub const fn as_test_case_value(&self) -> &'static str {
        match self {
            Self::Star => "STAR",
            Self::Circle => "CIRCLE",
            Self::Diamond => "DIAMOND",
            Self::Triangle => "TRIANGLE",
            Self::Moon => "MOON",
            Self::Square => "SQUARE",
            Self::Cross => "CROSS",
            Self::Skull => "SKULL",
            Self::RequestIcons => "REQUEST_ICONS",
        }
    }

}

const NAME: &str = "RaidTargetIndex";

impl std::fmt::Display for RaidTargetIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Star => "Star",
            Self::Circle => "Circle",
            Self::Diamond => "Diamond",
            Self::Triangle => "Triangle",
            Self::Moon => "Moon",
            Self::Square => "Square",
            Self::Cross => "Cross",
            Self::Skull => "Skull",
            Self::RequestIcons => "RequestIcons",
        })
    }
}

impl TryFrom<u8> for RaidTargetIndex {
    type Error = crate::errors::EnumError;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_int(value)
    }
}

impl TryFrom<u16> for RaidTargetIndex {
    type Error = crate::errors::EnumError;
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<u32> for RaidTargetIndex {
    type Error = crate::errors::EnumError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<u64> for RaidTargetIndex {
    type Error = crate::errors::EnumError;
    fn try_from(value: u64) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<i8> for RaidTargetIndex {
    type Error = crate::errors::EnumError;
    fn try_from(value: i8) -> Result<Self, Self::Error> {
        let v = u8::from_le_bytes(value.to_le_bytes());
        Self::from_int(v)
    }
}

impl TryFrom<i16> for RaidTargetIndex {
    type Error = crate::errors::EnumError;
    fn try_from(value: i16) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<i32> for RaidTargetIndex {
    type Error = crate::errors::EnumError;
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<i64> for RaidTargetIndex {
    type Error = crate::errors::EnumError;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<usize> for RaidTargetIndex {
    type Error = crate::errors::EnumError;
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        TryInto::<u8>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value as i128))?
            .try_into()
    }
}

