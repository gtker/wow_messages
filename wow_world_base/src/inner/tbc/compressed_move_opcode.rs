/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/smsg/smsg_compressed_moves_2_4_3.wowm:3`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/smsg/smsg_compressed_moves_2_4_3.wowm#L3):
/// ```text
/// enum CompressedMoveOpcode : u16 {
///     MSG_MOVE_START_FORWARD = 0x00B5;
///     MSG_MOVE_START_BACKWARD = 0x00B6;
///     MSG_MOVE_STOP = 0x00B7;
///     MSG_MOVE_START_STRAFE_LEFT = 0x00B8;
///     MSG_MOVE_START_STRAFE_RIGHT = 0x00B9;
///     MSG_MOVE_STOP_STRAFE = 0x00BA;
///     MSG_MOVE_JUMP = 0x00BB;
///     MSG_MOVE_START_TURN_LEFT = 0x00BC;
///     MSG_MOVE_START_TURN_RIGHT = 0x00BD;
///     MSG_MOVE_STOP_TURN = 0x00BE;
///     MSG_MOVE_START_PITCH_UP = 0x00BF;
///     MSG_MOVE_START_PITCH_DOWN = 0x00C0;
///     MSG_MOVE_STOP_PITCH = 0x00C1;
///     MSG_MOVE_SET_RUN_MODE = 0x00C2;
///     MSG_MOVE_SET_WALK_MODE = 0x00C3;
///     MSG_MOVE_FALL_LAND = 0x00C9;
///     MSG_MOVE_START_SWIM = 0x00CA;
///     MSG_MOVE_STOP_SWIM = 0x00CB;
///     MSG_MOVE_SET_RUN_SPEED = 0x00CD;
///     MSG_MOVE_SET_RUN_BACK_SPEED = 0x00CF;
///     MSG_MOVE_SET_WALK_SPEED = 0x00D1;
///     MSG_MOVE_SET_SWIM_SPEED = 0x00D3;
///     MSG_MOVE_SET_SWIM_BACK_SPEED = 0x00D5;
///     MSG_MOVE_SET_TURN_RATE = 0x00D8;
///     MSG_MOVE_SET_FACING = 0x00DA;
///     MSG_MOVE_SET_PITCH = 0x00DB;
///     SMSG_MONSTER_MOVE = 0x00DD;
///     MSG_MOVE_ROOT = 0x00EC;
///     MSG_MOVE_UNROOT = 0x00ED;
///     MSG_MOVE_HEARTBEAT = 0x00EE;
///     MSG_MOVE_KNOCK_BACK = 0x00F1;
///     MSG_MOVE_HOVER = 0x00F7;
///     SMSG_MONSTER_MOVE_TRANSPORT = 0x02AE;
///     MSG_MOVE_FEATHER_FALL = 0x02B0;
///     MSG_MOVE_WATER_WALK = 0x02B1;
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
///     SMSG_SPLINE_MOVE_START_SWIM = 0x030B;
///     SMSG_SPLINE_MOVE_STOP_SWIM = 0x030C;
///     SMSG_SPLINE_MOVE_SET_RUN_MODE = 0x030D;
///     SMSG_SPLINE_MOVE_SET_WALK_MODE = 0x030E;
///     MSG_MOVE_TIME_SKIPPED = 0x0319;
///     SMSG_SPLINE_MOVE_ROOT = 0x031A;
///     MSG_MOVE_START_ASCEND = 0x0359;
///     MSG_MOVE_STOP_ASCEND = 0x035A;
///     MSG_MOVE_SET_FLIGHT_SPEED = 0x037E;
///     MSG_MOVE_SET_FLIGHT_BACK_SPEED = 0x0380;
///     SMSG_SPLINE_SET_FLIGHT_SPEED = 0x0385;
///     SMSG_SPLINE_SET_FLIGHT_BACK_SPEED = 0x0386;
///     MSG_MOVE_START_DESCEND = 0x03A7;
///     SMSG_SPLINE_MOVE_SET_FLYING = 0x0421;
///     SMSG_SPLINE_MOVE_UNSET_FLYING = 0x0422;
/// }
/// ```
#[derive(Debug, Default, PartialEq, Eq, Hash, Ord, PartialOrd, Copy, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum CompressedMoveOpcode {
    #[default]
    MsgMoveStartForward,
    MsgMoveStartBackward,
    MsgMoveStop,
    MsgMoveStartStrafeLeft,
    MsgMoveStartStrafeRight,
    MsgMoveStopStrafe,
    MsgMoveJump,
    MsgMoveStartTurnLeft,
    MsgMoveStartTurnRight,
    MsgMoveStopTurn,
    MsgMoveStartPitchUp,
    MsgMoveStartPitchDown,
    MsgMoveStopPitch,
    MsgMoveSetRunMode,
    MsgMoveSetWalkMode,
    MsgMoveFallLand,
    MsgMoveStartSwim,
    MsgMoveStopSwim,
    MsgMoveSetRunSpeed,
    MsgMoveSetRunBackSpeed,
    MsgMoveSetWalkSpeed,
    MsgMoveSetSwimSpeed,
    MsgMoveSetSwimBackSpeed,
    MsgMoveSetTurnRate,
    MsgMoveSetFacing,
    MsgMoveSetPitch,
    SmsgMonsterMove,
    MsgMoveRoot,
    MsgMoveUnroot,
    MsgMoveHeartbeat,
    MsgMoveKnockBack,
    MsgMoveHover,
    SmsgMonsterMoveTransport,
    MsgMoveFeatherFall,
    MsgMoveWaterWalk,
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
    SmsgSplineMoveStartSwim,
    SmsgSplineMoveStopSwim,
    SmsgSplineMoveSetRunMode,
    SmsgSplineMoveSetWalkMode,
    MsgMoveTimeSkipped,
    SmsgSplineMoveRoot,
    MsgMoveStartAscend,
    MsgMoveStopAscend,
    MsgMoveSetFlightSpeed,
    MsgMoveSetFlightBackSpeed,
    SmsgSplineSetFlightSpeed,
    SmsgSplineSetFlightBackSpeed,
    MsgMoveStartDescend,
    SmsgSplineMoveSetFlying,
    SmsgSplineMoveUnsetFlying,
}

impl CompressedMoveOpcode {
    pub const fn as_int(&self) -> u16 {
        match self {
            Self::MsgMoveStartForward => 0xb5,
            Self::MsgMoveStartBackward => 0xb6,
            Self::MsgMoveStop => 0xb7,
            Self::MsgMoveStartStrafeLeft => 0xb8,
            Self::MsgMoveStartStrafeRight => 0xb9,
            Self::MsgMoveStopStrafe => 0xba,
            Self::MsgMoveJump => 0xbb,
            Self::MsgMoveStartTurnLeft => 0xbc,
            Self::MsgMoveStartTurnRight => 0xbd,
            Self::MsgMoveStopTurn => 0xbe,
            Self::MsgMoveStartPitchUp => 0xbf,
            Self::MsgMoveStartPitchDown => 0xc0,
            Self::MsgMoveStopPitch => 0xc1,
            Self::MsgMoveSetRunMode => 0xc2,
            Self::MsgMoveSetWalkMode => 0xc3,
            Self::MsgMoveFallLand => 0xc9,
            Self::MsgMoveStartSwim => 0xca,
            Self::MsgMoveStopSwim => 0xcb,
            Self::MsgMoveSetRunSpeed => 0xcd,
            Self::MsgMoveSetRunBackSpeed => 0xcf,
            Self::MsgMoveSetWalkSpeed => 0xd1,
            Self::MsgMoveSetSwimSpeed => 0xd3,
            Self::MsgMoveSetSwimBackSpeed => 0xd5,
            Self::MsgMoveSetTurnRate => 0xd8,
            Self::MsgMoveSetFacing => 0xda,
            Self::MsgMoveSetPitch => 0xdb,
            Self::SmsgMonsterMove => 0xdd,
            Self::MsgMoveRoot => 0xec,
            Self::MsgMoveUnroot => 0xed,
            Self::MsgMoveHeartbeat => 0xee,
            Self::MsgMoveKnockBack => 0xf1,
            Self::MsgMoveHover => 0xf7,
            Self::SmsgMonsterMoveTransport => 0x2ae,
            Self::MsgMoveFeatherFall => 0x2b0,
            Self::MsgMoveWaterWalk => 0x2b1,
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
            Self::SmsgSplineMoveStartSwim => 0x30b,
            Self::SmsgSplineMoveStopSwim => 0x30c,
            Self::SmsgSplineMoveSetRunMode => 0x30d,
            Self::SmsgSplineMoveSetWalkMode => 0x30e,
            Self::MsgMoveTimeSkipped => 0x319,
            Self::SmsgSplineMoveRoot => 0x31a,
            Self::MsgMoveStartAscend => 0x359,
            Self::MsgMoveStopAscend => 0x35a,
            Self::MsgMoveSetFlightSpeed => 0x37e,
            Self::MsgMoveSetFlightBackSpeed => 0x380,
            Self::SmsgSplineSetFlightSpeed => 0x385,
            Self::SmsgSplineSetFlightBackSpeed => 0x386,
            Self::MsgMoveStartDescend => 0x3a7,
            Self::SmsgSplineMoveSetFlying => 0x421,
            Self::SmsgSplineMoveUnsetFlying => 0x422,
        }
    }

    pub const fn variants() -> [Self; 63] {
        [
            Self::MsgMoveStartForward,
            Self::MsgMoveStartBackward,
            Self::MsgMoveStop,
            Self::MsgMoveStartStrafeLeft,
            Self::MsgMoveStartStrafeRight,
            Self::MsgMoveStopStrafe,
            Self::MsgMoveJump,
            Self::MsgMoveStartTurnLeft,
            Self::MsgMoveStartTurnRight,
            Self::MsgMoveStopTurn,
            Self::MsgMoveStartPitchUp,
            Self::MsgMoveStartPitchDown,
            Self::MsgMoveStopPitch,
            Self::MsgMoveSetRunMode,
            Self::MsgMoveSetWalkMode,
            Self::MsgMoveFallLand,
            Self::MsgMoveStartSwim,
            Self::MsgMoveStopSwim,
            Self::MsgMoveSetRunSpeed,
            Self::MsgMoveSetRunBackSpeed,
            Self::MsgMoveSetWalkSpeed,
            Self::MsgMoveSetSwimSpeed,
            Self::MsgMoveSetSwimBackSpeed,
            Self::MsgMoveSetTurnRate,
            Self::MsgMoveSetFacing,
            Self::MsgMoveSetPitch,
            Self::SmsgMonsterMove,
            Self::MsgMoveRoot,
            Self::MsgMoveUnroot,
            Self::MsgMoveHeartbeat,
            Self::MsgMoveKnockBack,
            Self::MsgMoveHover,
            Self::SmsgMonsterMoveTransport,
            Self::MsgMoveFeatherFall,
            Self::MsgMoveWaterWalk,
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
            Self::SmsgSplineMoveStartSwim,
            Self::SmsgSplineMoveStopSwim,
            Self::SmsgSplineMoveSetRunMode,
            Self::SmsgSplineMoveSetWalkMode,
            Self::MsgMoveTimeSkipped,
            Self::SmsgSplineMoveRoot,
            Self::MsgMoveStartAscend,
            Self::MsgMoveStopAscend,
            Self::MsgMoveSetFlightSpeed,
            Self::MsgMoveSetFlightBackSpeed,
            Self::SmsgSplineSetFlightSpeed,
            Self::SmsgSplineSetFlightBackSpeed,
            Self::MsgMoveStartDescend,
            Self::SmsgSplineMoveSetFlying,
            Self::SmsgSplineMoveUnsetFlying,
        ]
    }

    pub const fn from_int(value: u16) -> Result<Self, crate::errors::EnumError> {
        match value {
            181 => Ok(Self::MsgMoveStartForward),
            182 => Ok(Self::MsgMoveStartBackward),
            183 => Ok(Self::MsgMoveStop),
            184 => Ok(Self::MsgMoveStartStrafeLeft),
            185 => Ok(Self::MsgMoveStartStrafeRight),
            186 => Ok(Self::MsgMoveStopStrafe),
            187 => Ok(Self::MsgMoveJump),
            188 => Ok(Self::MsgMoveStartTurnLeft),
            189 => Ok(Self::MsgMoveStartTurnRight),
            190 => Ok(Self::MsgMoveStopTurn),
            191 => Ok(Self::MsgMoveStartPitchUp),
            192 => Ok(Self::MsgMoveStartPitchDown),
            193 => Ok(Self::MsgMoveStopPitch),
            194 => Ok(Self::MsgMoveSetRunMode),
            195 => Ok(Self::MsgMoveSetWalkMode),
            201 => Ok(Self::MsgMoveFallLand),
            202 => Ok(Self::MsgMoveStartSwim),
            203 => Ok(Self::MsgMoveStopSwim),
            205 => Ok(Self::MsgMoveSetRunSpeed),
            207 => Ok(Self::MsgMoveSetRunBackSpeed),
            209 => Ok(Self::MsgMoveSetWalkSpeed),
            211 => Ok(Self::MsgMoveSetSwimSpeed),
            213 => Ok(Self::MsgMoveSetSwimBackSpeed),
            216 => Ok(Self::MsgMoveSetTurnRate),
            218 => Ok(Self::MsgMoveSetFacing),
            219 => Ok(Self::MsgMoveSetPitch),
            221 => Ok(Self::SmsgMonsterMove),
            236 => Ok(Self::MsgMoveRoot),
            237 => Ok(Self::MsgMoveUnroot),
            238 => Ok(Self::MsgMoveHeartbeat),
            241 => Ok(Self::MsgMoveKnockBack),
            247 => Ok(Self::MsgMoveHover),
            686 => Ok(Self::SmsgMonsterMoveTransport),
            688 => Ok(Self::MsgMoveFeatherFall),
            689 => Ok(Self::MsgMoveWaterWalk),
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
            779 => Ok(Self::SmsgSplineMoveStartSwim),
            780 => Ok(Self::SmsgSplineMoveStopSwim),
            781 => Ok(Self::SmsgSplineMoveSetRunMode),
            782 => Ok(Self::SmsgSplineMoveSetWalkMode),
            793 => Ok(Self::MsgMoveTimeSkipped),
            794 => Ok(Self::SmsgSplineMoveRoot),
            857 => Ok(Self::MsgMoveStartAscend),
            858 => Ok(Self::MsgMoveStopAscend),
            894 => Ok(Self::MsgMoveSetFlightSpeed),
            896 => Ok(Self::MsgMoveSetFlightBackSpeed),
            901 => Ok(Self::SmsgSplineSetFlightSpeed),
            902 => Ok(Self::SmsgSplineSetFlightBackSpeed),
            935 => Ok(Self::MsgMoveStartDescend),
            1057 => Ok(Self::SmsgSplineMoveSetFlying),
            1058 => Ok(Self::SmsgSplineMoveUnsetFlying),
            v => Err(crate::errors::EnumError::new(NAME, v as i128),)
        }
    }
}

#[cfg(feature = "print-testcase")]
impl CompressedMoveOpcode {
    pub const fn as_test_case_value(&self) -> &'static str {
        match self {
            Self::MsgMoveStartForward => "MSG_MOVE_START_FORWARD",
            Self::MsgMoveStartBackward => "MSG_MOVE_START_BACKWARD",
            Self::MsgMoveStop => "MSG_MOVE_STOP",
            Self::MsgMoveStartStrafeLeft => "MSG_MOVE_START_STRAFE_LEFT",
            Self::MsgMoveStartStrafeRight => "MSG_MOVE_START_STRAFE_RIGHT",
            Self::MsgMoveStopStrafe => "MSG_MOVE_STOP_STRAFE",
            Self::MsgMoveJump => "MSG_MOVE_JUMP",
            Self::MsgMoveStartTurnLeft => "MSG_MOVE_START_TURN_LEFT",
            Self::MsgMoveStartTurnRight => "MSG_MOVE_START_TURN_RIGHT",
            Self::MsgMoveStopTurn => "MSG_MOVE_STOP_TURN",
            Self::MsgMoveStartPitchUp => "MSG_MOVE_START_PITCH_UP",
            Self::MsgMoveStartPitchDown => "MSG_MOVE_START_PITCH_DOWN",
            Self::MsgMoveStopPitch => "MSG_MOVE_STOP_PITCH",
            Self::MsgMoveSetRunMode => "MSG_MOVE_SET_RUN_MODE",
            Self::MsgMoveSetWalkMode => "MSG_MOVE_SET_WALK_MODE",
            Self::MsgMoveFallLand => "MSG_MOVE_FALL_LAND",
            Self::MsgMoveStartSwim => "MSG_MOVE_START_SWIM",
            Self::MsgMoveStopSwim => "MSG_MOVE_STOP_SWIM",
            Self::MsgMoveSetRunSpeed => "MSG_MOVE_SET_RUN_SPEED",
            Self::MsgMoveSetRunBackSpeed => "MSG_MOVE_SET_RUN_BACK_SPEED",
            Self::MsgMoveSetWalkSpeed => "MSG_MOVE_SET_WALK_SPEED",
            Self::MsgMoveSetSwimSpeed => "MSG_MOVE_SET_SWIM_SPEED",
            Self::MsgMoveSetSwimBackSpeed => "MSG_MOVE_SET_SWIM_BACK_SPEED",
            Self::MsgMoveSetTurnRate => "MSG_MOVE_SET_TURN_RATE",
            Self::MsgMoveSetFacing => "MSG_MOVE_SET_FACING",
            Self::MsgMoveSetPitch => "MSG_MOVE_SET_PITCH",
            Self::SmsgMonsterMove => "SMSG_MONSTER_MOVE",
            Self::MsgMoveRoot => "MSG_MOVE_ROOT",
            Self::MsgMoveUnroot => "MSG_MOVE_UNROOT",
            Self::MsgMoveHeartbeat => "MSG_MOVE_HEARTBEAT",
            Self::MsgMoveKnockBack => "MSG_MOVE_KNOCK_BACK",
            Self::MsgMoveHover => "MSG_MOVE_HOVER",
            Self::SmsgMonsterMoveTransport => "SMSG_MONSTER_MOVE_TRANSPORT",
            Self::MsgMoveFeatherFall => "MSG_MOVE_FEATHER_FALL",
            Self::MsgMoveWaterWalk => "MSG_MOVE_WATER_WALK",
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
            Self::SmsgSplineMoveStartSwim => "SMSG_SPLINE_MOVE_START_SWIM",
            Self::SmsgSplineMoveStopSwim => "SMSG_SPLINE_MOVE_STOP_SWIM",
            Self::SmsgSplineMoveSetRunMode => "SMSG_SPLINE_MOVE_SET_RUN_MODE",
            Self::SmsgSplineMoveSetWalkMode => "SMSG_SPLINE_MOVE_SET_WALK_MODE",
            Self::MsgMoveTimeSkipped => "MSG_MOVE_TIME_SKIPPED",
            Self::SmsgSplineMoveRoot => "SMSG_SPLINE_MOVE_ROOT",
            Self::MsgMoveStartAscend => "MSG_MOVE_START_ASCEND",
            Self::MsgMoveStopAscend => "MSG_MOVE_STOP_ASCEND",
            Self::MsgMoveSetFlightSpeed => "MSG_MOVE_SET_FLIGHT_SPEED",
            Self::MsgMoveSetFlightBackSpeed => "MSG_MOVE_SET_FLIGHT_BACK_SPEED",
            Self::SmsgSplineSetFlightSpeed => "SMSG_SPLINE_SET_FLIGHT_SPEED",
            Self::SmsgSplineSetFlightBackSpeed => "SMSG_SPLINE_SET_FLIGHT_BACK_SPEED",
            Self::MsgMoveStartDescend => "MSG_MOVE_START_DESCEND",
            Self::SmsgSplineMoveSetFlying => "SMSG_SPLINE_MOVE_SET_FLYING",
            Self::SmsgSplineMoveUnsetFlying => "SMSG_SPLINE_MOVE_UNSET_FLYING",
        }
    }

}

const NAME: &str = "CompressedMoveOpcode";

impl std::fmt::Display for CompressedMoveOpcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::MsgMoveStartForward => "MsgMoveStartForward",
            Self::MsgMoveStartBackward => "MsgMoveStartBackward",
            Self::MsgMoveStop => "MsgMoveStop",
            Self::MsgMoveStartStrafeLeft => "MsgMoveStartStrafeLeft",
            Self::MsgMoveStartStrafeRight => "MsgMoveStartStrafeRight",
            Self::MsgMoveStopStrafe => "MsgMoveStopStrafe",
            Self::MsgMoveJump => "MsgMoveJump",
            Self::MsgMoveStartTurnLeft => "MsgMoveStartTurnLeft",
            Self::MsgMoveStartTurnRight => "MsgMoveStartTurnRight",
            Self::MsgMoveStopTurn => "MsgMoveStopTurn",
            Self::MsgMoveStartPitchUp => "MsgMoveStartPitchUp",
            Self::MsgMoveStartPitchDown => "MsgMoveStartPitchDown",
            Self::MsgMoveStopPitch => "MsgMoveStopPitch",
            Self::MsgMoveSetRunMode => "MsgMoveSetRunMode",
            Self::MsgMoveSetWalkMode => "MsgMoveSetWalkMode",
            Self::MsgMoveFallLand => "MsgMoveFallLand",
            Self::MsgMoveStartSwim => "MsgMoveStartSwim",
            Self::MsgMoveStopSwim => "MsgMoveStopSwim",
            Self::MsgMoveSetRunSpeed => "MsgMoveSetRunSpeed",
            Self::MsgMoveSetRunBackSpeed => "MsgMoveSetRunBackSpeed",
            Self::MsgMoveSetWalkSpeed => "MsgMoveSetWalkSpeed",
            Self::MsgMoveSetSwimSpeed => "MsgMoveSetSwimSpeed",
            Self::MsgMoveSetSwimBackSpeed => "MsgMoveSetSwimBackSpeed",
            Self::MsgMoveSetTurnRate => "MsgMoveSetTurnRate",
            Self::MsgMoveSetFacing => "MsgMoveSetFacing",
            Self::MsgMoveSetPitch => "MsgMoveSetPitch",
            Self::SmsgMonsterMove => "SmsgMonsterMove",
            Self::MsgMoveRoot => "MsgMoveRoot",
            Self::MsgMoveUnroot => "MsgMoveUnroot",
            Self::MsgMoveHeartbeat => "MsgMoveHeartbeat",
            Self::MsgMoveKnockBack => "MsgMoveKnockBack",
            Self::MsgMoveHover => "MsgMoveHover",
            Self::SmsgMonsterMoveTransport => "SmsgMonsterMoveTransport",
            Self::MsgMoveFeatherFall => "MsgMoveFeatherFall",
            Self::MsgMoveWaterWalk => "MsgMoveWaterWalk",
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
            Self::SmsgSplineMoveStartSwim => "SmsgSplineMoveStartSwim",
            Self::SmsgSplineMoveStopSwim => "SmsgSplineMoveStopSwim",
            Self::SmsgSplineMoveSetRunMode => "SmsgSplineMoveSetRunMode",
            Self::SmsgSplineMoveSetWalkMode => "SmsgSplineMoveSetWalkMode",
            Self::MsgMoveTimeSkipped => "MsgMoveTimeSkipped",
            Self::SmsgSplineMoveRoot => "SmsgSplineMoveRoot",
            Self::MsgMoveStartAscend => "MsgMoveStartAscend",
            Self::MsgMoveStopAscend => "MsgMoveStopAscend",
            Self::MsgMoveSetFlightSpeed => "MsgMoveSetFlightSpeed",
            Self::MsgMoveSetFlightBackSpeed => "MsgMoveSetFlightBackSpeed",
            Self::SmsgSplineSetFlightSpeed => "SmsgSplineSetFlightSpeed",
            Self::SmsgSplineSetFlightBackSpeed => "SmsgSplineSetFlightBackSpeed",
            Self::MsgMoveStartDescend => "MsgMoveStartDescend",
            Self::SmsgSplineMoveSetFlying => "SmsgSplineMoveSetFlying",
            Self::SmsgSplineMoveUnsetFlying => "SmsgSplineMoveUnsetFlying",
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

