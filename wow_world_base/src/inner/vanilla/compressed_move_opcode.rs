/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/smsg/smsg_compressed_moves.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/smsg/smsg_compressed_moves.wowm#L1):
/// ```text
/// enum CompressedMoveOpcode : u16 {
///     SMSG_MONSTER_MOVE = 0x00DD;
///     SMSG_MONSTER_MOVE_TRANSPORT = 0x02AE;
///     SMSG_SPLINE_SET_RUN_SPEED = 0x02FE;
///     SMSG_SPLINE_SET_RUN_BACK_SPEED = 0x02FF;
///     SMSG_SPLINE_SET_SWIM_SPEED = 0x0300;
///     SMSG_SPLINE_SET_WALK_SPEED = 0x0301;
///     SMSG_SPLINE_SET_SWIM_BACK_SPEED = 0x0302;
///     SMSG_SPLINE_SET_TURN_RATE = 0x0303;
///     SMSG_SPLINE_MOVE_UNROOT = 0x0304;
///     SMSG_SPLINE_MOVE_FEATHER_FALL = 0x0305;
///     SMSG_SPLINE_MOVE_NORMAL_FALL = 0x0306;
///     SMSG_SPLINE_MOVE_SET_HOVER = 0x0307;
///     SMSG_SPLINE_MOVE_UNSET_HOVER = 0x0308;
///     SMSG_SPLINE_MOVE_WATER_WALK = 0x0309;
///     SMSG_SPLINE_MOVE_LAND_WALK = 0x030A;
///     SMSG_SPLINE_MOVE_SET_RUN_MODE = 0x030D;
///     SMSG_SPLINE_MOVE_SET_WALK_MODE = 0x030E;
///     SMSG_SPLINE_MOVE_ROOT = 0x031A;
/// }
/// ```
#[derive(Debug, Default, PartialEq, Eq, Hash, Ord, PartialOrd, Copy, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum CompressedMoveOpcode {
    #[default]
    SmsgMonsterMove,
    SmsgMonsterMoveTransport,
    SmsgSplineSetRunSpeed,
    SmsgSplineSetRunBackSpeed,
    SmsgSplineSetSwimSpeed,
    SmsgSplineSetWalkSpeed,
    SmsgSplineSetSwimBackSpeed,
    SmsgSplineSetTurnRate,
    SmsgSplineMoveUnroot,
    SmsgSplineMoveFeatherFall,
    SmsgSplineMoveNormalFall,
    SmsgSplineMoveSetHover,
    SmsgSplineMoveUnsetHover,
    SmsgSplineMoveWaterWalk,
    SmsgSplineMoveLandWalk,
    SmsgSplineMoveSetRunMode,
    SmsgSplineMoveSetWalkMode,
    SmsgSplineMoveRoot,
}

impl CompressedMoveOpcode {
    pub const fn as_int(&self) -> u16 {
        match self {
            Self::SmsgMonsterMove => 0xdd,
            Self::SmsgMonsterMoveTransport => 0x2ae,
            Self::SmsgSplineSetRunSpeed => 0x2fe,
            Self::SmsgSplineSetRunBackSpeed => 0x2ff,
            Self::SmsgSplineSetSwimSpeed => 0x300,
            Self::SmsgSplineSetWalkSpeed => 0x301,
            Self::SmsgSplineSetSwimBackSpeed => 0x302,
            Self::SmsgSplineSetTurnRate => 0x303,
            Self::SmsgSplineMoveUnroot => 0x304,
            Self::SmsgSplineMoveFeatherFall => 0x305,
            Self::SmsgSplineMoveNormalFall => 0x306,
            Self::SmsgSplineMoveSetHover => 0x307,
            Self::SmsgSplineMoveUnsetHover => 0x308,
            Self::SmsgSplineMoveWaterWalk => 0x309,
            Self::SmsgSplineMoveLandWalk => 0x30a,
            Self::SmsgSplineMoveSetRunMode => 0x30d,
            Self::SmsgSplineMoveSetWalkMode => 0x30e,
            Self::SmsgSplineMoveRoot => 0x31a,
        }
    }

    pub const fn variants() -> [Self; 18] {
        [
            Self::SmsgMonsterMove,
            Self::SmsgMonsterMoveTransport,
            Self::SmsgSplineSetRunSpeed,
            Self::SmsgSplineSetRunBackSpeed,
            Self::SmsgSplineSetSwimSpeed,
            Self::SmsgSplineSetWalkSpeed,
            Self::SmsgSplineSetSwimBackSpeed,
            Self::SmsgSplineSetTurnRate,
            Self::SmsgSplineMoveUnroot,
            Self::SmsgSplineMoveFeatherFall,
            Self::SmsgSplineMoveNormalFall,
            Self::SmsgSplineMoveSetHover,
            Self::SmsgSplineMoveUnsetHover,
            Self::SmsgSplineMoveWaterWalk,
            Self::SmsgSplineMoveLandWalk,
            Self::SmsgSplineMoveSetRunMode,
            Self::SmsgSplineMoveSetWalkMode,
            Self::SmsgSplineMoveRoot,
        ]
    }

    pub const fn from_int(value: u16) -> Result<Self, crate::errors::EnumError> {
        match value {
            221 => Ok(Self::SmsgMonsterMove),
            686 => Ok(Self::SmsgMonsterMoveTransport),
            766 => Ok(Self::SmsgSplineSetRunSpeed),
            767 => Ok(Self::SmsgSplineSetRunBackSpeed),
            768 => Ok(Self::SmsgSplineSetSwimSpeed),
            769 => Ok(Self::SmsgSplineSetWalkSpeed),
            770 => Ok(Self::SmsgSplineSetSwimBackSpeed),
            771 => Ok(Self::SmsgSplineSetTurnRate),
            772 => Ok(Self::SmsgSplineMoveUnroot),
            773 => Ok(Self::SmsgSplineMoveFeatherFall),
            774 => Ok(Self::SmsgSplineMoveNormalFall),
            775 => Ok(Self::SmsgSplineMoveSetHover),
            776 => Ok(Self::SmsgSplineMoveUnsetHover),
            777 => Ok(Self::SmsgSplineMoveWaterWalk),
            778 => Ok(Self::SmsgSplineMoveLandWalk),
            781 => Ok(Self::SmsgSplineMoveSetRunMode),
            782 => Ok(Self::SmsgSplineMoveSetWalkMode),
            794 => Ok(Self::SmsgSplineMoveRoot),
            v => Err(crate::errors::EnumError::new(NAME, v as i128),)
        }
    }
}

#[cfg(feature = "print-testcase")]
impl CompressedMoveOpcode {
    pub const fn as_test_case_value(&self) -> &'static str {
        match self {
            Self::SmsgMonsterMove => "SMSG_MONSTER_MOVE",
            Self::SmsgMonsterMoveTransport => "SMSG_MONSTER_MOVE_TRANSPORT",
            Self::SmsgSplineSetRunSpeed => "SMSG_SPLINE_SET_RUN_SPEED",
            Self::SmsgSplineSetRunBackSpeed => "SMSG_SPLINE_SET_RUN_BACK_SPEED",
            Self::SmsgSplineSetSwimSpeed => "SMSG_SPLINE_SET_SWIM_SPEED",
            Self::SmsgSplineSetWalkSpeed => "SMSG_SPLINE_SET_WALK_SPEED",
            Self::SmsgSplineSetSwimBackSpeed => "SMSG_SPLINE_SET_SWIM_BACK_SPEED",
            Self::SmsgSplineSetTurnRate => "SMSG_SPLINE_SET_TURN_RATE",
            Self::SmsgSplineMoveUnroot => "SMSG_SPLINE_MOVE_UNROOT",
            Self::SmsgSplineMoveFeatherFall => "SMSG_SPLINE_MOVE_FEATHER_FALL",
            Self::SmsgSplineMoveNormalFall => "SMSG_SPLINE_MOVE_NORMAL_FALL",
            Self::SmsgSplineMoveSetHover => "SMSG_SPLINE_MOVE_SET_HOVER",
            Self::SmsgSplineMoveUnsetHover => "SMSG_SPLINE_MOVE_UNSET_HOVER",
            Self::SmsgSplineMoveWaterWalk => "SMSG_SPLINE_MOVE_WATER_WALK",
            Self::SmsgSplineMoveLandWalk => "SMSG_SPLINE_MOVE_LAND_WALK",
            Self::SmsgSplineMoveSetRunMode => "SMSG_SPLINE_MOVE_SET_RUN_MODE",
            Self::SmsgSplineMoveSetWalkMode => "SMSG_SPLINE_MOVE_SET_WALK_MODE",
            Self::SmsgSplineMoveRoot => "SMSG_SPLINE_MOVE_ROOT",
        }
    }

}

const NAME: &str = "CompressedMoveOpcode";

impl std::fmt::Display for CompressedMoveOpcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::SmsgMonsterMove => "SmsgMonsterMove",
            Self::SmsgMonsterMoveTransport => "SmsgMonsterMoveTransport",
            Self::SmsgSplineSetRunSpeed => "SmsgSplineSetRunSpeed",
            Self::SmsgSplineSetRunBackSpeed => "SmsgSplineSetRunBackSpeed",
            Self::SmsgSplineSetSwimSpeed => "SmsgSplineSetSwimSpeed",
            Self::SmsgSplineSetWalkSpeed => "SmsgSplineSetWalkSpeed",
            Self::SmsgSplineSetSwimBackSpeed => "SmsgSplineSetSwimBackSpeed",
            Self::SmsgSplineSetTurnRate => "SmsgSplineSetTurnRate",
            Self::SmsgSplineMoveUnroot => "SmsgSplineMoveUnroot",
            Self::SmsgSplineMoveFeatherFall => "SmsgSplineMoveFeatherFall",
            Self::SmsgSplineMoveNormalFall => "SmsgSplineMoveNormalFall",
            Self::SmsgSplineMoveSetHover => "SmsgSplineMoveSetHover",
            Self::SmsgSplineMoveUnsetHover => "SmsgSplineMoveUnsetHover",
            Self::SmsgSplineMoveWaterWalk => "SmsgSplineMoveWaterWalk",
            Self::SmsgSplineMoveLandWalk => "SmsgSplineMoveLandWalk",
            Self::SmsgSplineMoveSetRunMode => "SmsgSplineMoveSetRunMode",
            Self::SmsgSplineMoveSetWalkMode => "SmsgSplineMoveSetWalkMode",
            Self::SmsgSplineMoveRoot => "SmsgSplineMoveRoot",
        })
    }
}

impl TryFrom<u16> for CompressedMoveOpcode {
    type Error = crate::errors::EnumError;
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        Self::from_int(value)
    }
}

impl TryFrom<u8> for CompressedMoveOpcode {
    type Error = crate::errors::EnumError;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_int(value.into())
    }
}

impl TryFrom<u32> for CompressedMoveOpcode {
    type Error = crate::errors::EnumError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        TryInto::<u16>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<u64> for CompressedMoveOpcode {
    type Error = crate::errors::EnumError;
    fn try_from(value: u64) -> Result<Self, Self::Error> {
        TryInto::<u16>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<i8> for CompressedMoveOpcode {
    type Error = crate::errors::EnumError;
    fn try_from(value: i8) -> Result<Self, Self::Error> {
        TryInto::<u16>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<i16> for CompressedMoveOpcode {
    type Error = crate::errors::EnumError;
    fn try_from(value: i16) -> Result<Self, Self::Error> {
        let v = u16::from_le_bytes(value.to_le_bytes());
        Self::from_int(v)
    }
}

impl TryFrom<i32> for CompressedMoveOpcode {
    type Error = crate::errors::EnumError;
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        TryInto::<u16>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<i64> for CompressedMoveOpcode {
    type Error = crate::errors::EnumError;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        TryInto::<u16>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value.into()))?
            .try_into()
    }
}

impl TryFrom<usize> for CompressedMoveOpcode {
    type Error = crate::errors::EnumError;
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        TryInto::<u16>::try_into(value)
            .map_err(|_| crate::errors::EnumError::new(NAME, value as i128))?
            .try_into()
    }
}

