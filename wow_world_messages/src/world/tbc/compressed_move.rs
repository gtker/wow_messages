use std::io::{Read, Write};

use crate::Guid;
use crate::tbc::{
    CompressedMoveOpcode, MonsterMove, MonsterMoveType, MovementFlags, MovementInfo, 
    SplineFlag, TransportInfo, Vector3d, Vector4d,
};

/// Each move is the body of a normal server message with the given opcode.
/// No 2.4.3 emulator sends [`SMSG_COMPRESSED_MOVES`](crate::tbc::SMSG_COMPRESSED_MOVES), the layout is based on 1.12 and WowPacketParser `HandleCompressedMoves`.
/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/smsg/smsg_compressed_moves_2_4_3.wowm:94`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/smsg/smsg_compressed_moves_2_4_3.wowm#L94):
/// ```text
/// struct CompressedMove {
///     u8 size = self.size;
///     CompressedMoveOpcode opcode;
///     PackedGuid guid;
///     if (opcode == MSG_MOVE_START_FORWARD
///         || opcode == MSG_MOVE_START_BACKWARD
///         || opcode == MSG_MOVE_STOP
///         || opcode == MSG_MOVE_START_STRAFE_LEFT
///         || opcode == MSG_MOVE_START_STRAFE_RIGHT
///         || opcode == MSG_MOVE_STOP_STRAFE
///         || opcode == MSG_MOVE_JUMP
///         || opcode == MSG_MOVE_START_TURN_LEFT
///         || opcode == MSG_MOVE_START_TURN_RIGHT
///         || opcode == MSG_MOVE_STOP_TURN
///         || opcode == MSG_MOVE_START_PITCH_UP
///         || opcode == MSG_MOVE_START_PITCH_DOWN
///         || opcode == MSG_MOVE_STOP_PITCH
///         || opcode == MSG_MOVE_SET_RUN_MODE
///         || opcode == MSG_MOVE_SET_WALK_MODE
///         || opcode == MSG_MOVE_FALL_LAND
///         || opcode == MSG_MOVE_START_SWIM
///         || opcode == MSG_MOVE_STOP_SWIM
///         || opcode == MSG_MOVE_SET_FACING
///         || opcode == MSG_MOVE_SET_PITCH
///         || opcode == MSG_MOVE_ROOT
///         || opcode == MSG_MOVE_UNROOT
///         || opcode == MSG_MOVE_HEARTBEAT
///         || opcode == MSG_MOVE_HOVER
///         || opcode == MSG_MOVE_FEATHER_FALL
///         || opcode == MSG_MOVE_WATER_WALK
///         || opcode == MSG_MOVE_START_ASCEND
///         || opcode == MSG_MOVE_STOP_ASCEND
///         || opcode == MSG_MOVE_START_DESCEND
///         || opcode == MSG_MOVE_SET_RUN_SPEED
///         || opcode == MSG_MOVE_SET_RUN_BACK_SPEED
///         || opcode == MSG_MOVE_SET_WALK_SPEED
///         || opcode == MSG_MOVE_SET_SWIM_SPEED
///         || opcode == MSG_MOVE_SET_SWIM_BACK_SPEED
///         || opcode == MSG_MOVE_SET_TURN_RATE
///         || opcode == MSG_MOVE_SET_FLIGHT_SPEED
///         || opcode == MSG_MOVE_SET_FLIGHT_BACK_SPEED
///         || opcode == MSG_MOVE_KNOCK_BACK) {
///         MovementInfo info;
///     }
///     if (opcode == SMSG_SPLINE_SET_RUN_SPEED
///         || opcode == SMSG_SPLINE_SET_RUN_BACK_SPEED
///         || opcode == SMSG_SPLINE_SET_SWIM_SPEED
///         || opcode == SMSG_SPLINE_SET_WALK_SPEED
///         || opcode == SMSG_SPLINE_SET_SWIM_BACK_SPEED
///         || opcode == SMSG_SPLINE_SET_TURN_RATE
///         || opcode == SMSG_SPLINE_SET_FLIGHT_SPEED
///         || opcode == SMSG_SPLINE_SET_FLIGHT_BACK_SPEED
///         || opcode == MSG_MOVE_SET_RUN_SPEED
///         || opcode == MSG_MOVE_SET_RUN_BACK_SPEED
///         || opcode == MSG_MOVE_SET_WALK_SPEED
///         || opcode == MSG_MOVE_SET_SWIM_SPEED
///         || opcode == MSG_MOVE_SET_SWIM_BACK_SPEED
///         || opcode == MSG_MOVE_SET_TURN_RATE
///         || opcode == MSG_MOVE_SET_FLIGHT_SPEED
///         || opcode == MSG_MOVE_SET_FLIGHT_BACK_SPEED) {
///         f32 speed;
///     }
///     else if (opcode == MSG_MOVE_KNOCK_BACK) {
///         f32 cos_angle;
///         f32 sin_angle;
///         f32 x_y_speed;
///         f32 z_speed;
///     }
///     else if (opcode == MSG_MOVE_TIME_SKIPPED) {
///         u32 time_skipped;
///     }
///     else if (opcode == SMSG_MONSTER_MOVE) {
///         MonsterMove monster_move;
///     }
///     else if (opcode == SMSG_MONSTER_MOVE_TRANSPORT) {
///         PackedGuid transport;
///         MonsterMove monster_move_transport;
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct CompressedMove {
    pub opcode: CompressedMove_CompressedMoveOpcode,
    pub guid: Guid,
}

impl CompressedMove {
    pub(crate) fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // size: u8
        w.write_all(&((self.size() - 1) as u8).to_le_bytes())?;

        // opcode: CompressedMoveOpcode
        w.write_all(&(self.opcode.as_int().to_le_bytes()))?;

        // guid: PackedGuid
        crate::util::write_packed_guid(&self.guid, &mut w)?;

        match &self.opcode {
            CompressedMove_CompressedMoveOpcode::MsgMoveStartForward {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartBackward {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStop {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartStrafeLeft {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartStrafeRight {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStopStrafe {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveJump {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartTurnLeft {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartTurnRight {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStopTurn {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartPitchUp {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartPitchDown {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStopPitch {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetRunMode {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetWalkMode {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveFallLand {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartSwim {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStopSwim {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetRunSpeed {
                info,
                speed,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetRunBackSpeed {
                info,
                speed,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetWalkSpeed {
                info,
                speed,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetSwimSpeed {
                info,
                speed,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetSwimBackSpeed {
                info,
                speed,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetTurnRate {
                info,
                speed,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetFacing {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetPitch {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::SmsgMonsterMove {
                monster_move,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveRoot {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveUnroot {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveHeartbeat {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveKnockBack {
                cos_angle,
                info,
                sin_angle,
                x_y_speed,
                z_speed,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveHover {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::SmsgMonsterMoveTransport {
                monster_move_transport,
                transport,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveFeatherFall {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveWaterWalk {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetRunSpeed {
                speed,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetRunBackSpeed {
                speed,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetSwimSpeed {
                speed,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetWalkSpeed {
                speed,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetSwimBackSpeed {
                speed,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetTurnRate {
                speed,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveTimeSkipped {
                time_skipped,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartAscend {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStopAscend {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetFlightSpeed {
                info,
                speed,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetFlightBackSpeed {
                info,
                speed,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetFlightSpeed {
                speed,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetFlightBackSpeed {
                speed,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartDescend {
                info,
            } => {
                // info: MovementInfo
                info.write_into_vec(&mut w)?;

            }
            _ => {}
        }

        match &self.opcode {
            CompressedMove_CompressedMoveOpcode::MsgMoveStartForward {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartBackward {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStop {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartStrafeLeft {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartStrafeRight {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStopStrafe {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveJump {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartTurnLeft {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartTurnRight {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStopTurn {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartPitchUp {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartPitchDown {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStopPitch {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetRunMode {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetWalkMode {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveFallLand {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartSwim {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStopSwim {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetRunSpeed {
                info,
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetRunBackSpeed {
                info,
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetWalkSpeed {
                info,
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetSwimSpeed {
                info,
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetSwimBackSpeed {
                info,
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetTurnRate {
                info,
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetFacing {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetPitch {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::SmsgMonsterMove {
                monster_move,
            } => {
                // monster_move: MonsterMove
                monster_move.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveRoot {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveUnroot {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveHeartbeat {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveKnockBack {
                cos_angle,
                info,
                sin_angle,
                x_y_speed,
                z_speed,
            } => {
                // cos_angle: f32
                w.write_all(&cos_angle.to_le_bytes())?;

                // sin_angle: f32
                w.write_all(&sin_angle.to_le_bytes())?;

                // x_y_speed: f32
                w.write_all(&x_y_speed.to_le_bytes())?;

                // z_speed: f32
                w.write_all(&z_speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveHover {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::SmsgMonsterMoveTransport {
                monster_move_transport,
                transport,
            } => {
                // transport: PackedGuid
                crate::util::write_packed_guid(&transport, &mut w)?;

                // monster_move_transport: MonsterMove
                monster_move_transport.write_into_vec(&mut w)?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveFeatherFall {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveWaterWalk {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetRunSpeed {
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetRunBackSpeed {
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetSwimSpeed {
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetWalkSpeed {
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetSwimBackSpeed {
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetTurnRate {
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveTimeSkipped {
                time_skipped,
            } => {
                // time_skipped: u32
                w.write_all(&time_skipped.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartAscend {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStopAscend {
                info,
            } => {
            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetFlightSpeed {
                info,
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveSetFlightBackSpeed {
                info,
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetFlightSpeed {
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::SmsgSplineSetFlightBackSpeed {
                speed,
            } => {
                // speed: f32
                w.write_all(&speed.to_le_bytes())?;

            }
            CompressedMove_CompressedMoveOpcode::MsgMoveStartDescend {
                info,
            } => {
            }
            _ => {}
        }

        Ok(())
    }
}

impl CompressedMove {
    pub(crate) fn read<R: std::io::Read>(mut r: R) -> Result<Self, crate::errors::ParseErrorKind> {
        let mut opcode_if_info = Default::default();
        let mut opcode_if_speed = Default::default();
        let mut opcode_if_cos_angle = Default::default();
        let mut opcode_if_sin_angle = Default::default();
        let mut opcode_if_x_y_speed = Default::default();
        let mut opcode_if_z_speed = Default::default();
        let mut opcode_if_time_skipped = Default::default();
        let mut opcode_if_monster_move = Default::default();
        let mut opcode_if_transport = Default::default();
        let mut opcode_if_monster_move_transport = Default::default();

        // size: u8
        let _size = crate::util::read_u8_le(&mut r)?;
        // size is dynamic size of the object

        // opcode: CompressedMoveOpcode
        let opcode = crate::util::read_u16_le(&mut r)?.try_into()?;

        // guid: PackedGuid
        let guid = crate::util::read_packed_guid(&mut r)?;

        match opcode {
            CompressedMoveOpcode::MsgMoveStartForward => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStartBackward => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStop => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStartStrafeLeft => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStartStrafeRight => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStopStrafe => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveJump => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStartTurnLeft => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStartTurnRight => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStopTurn => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStartPitchUp => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStartPitchDown => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStopPitch => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetRunMode => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetWalkMode => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveFallLand => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStartSwim => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStopSwim => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetRunSpeed => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetRunBackSpeed => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetWalkSpeed => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetSwimSpeed => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetSwimBackSpeed => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetTurnRate => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetFacing => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetPitch => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::SmsgMonsterMove => {
            }
            CompressedMoveOpcode::MsgMoveRoot => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveUnroot => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveHeartbeat => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveKnockBack => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveHover => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::SmsgMonsterMoveTransport => {
            }
            CompressedMoveOpcode::MsgMoveFeatherFall => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveWaterWalk => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::SmsgSplineSetRunSpeed => {
            }
            CompressedMoveOpcode::SmsgSplineSetRunBackSpeed => {
            }
            CompressedMoveOpcode::SmsgSplineSetSwimSpeed => {
            }
            CompressedMoveOpcode::SmsgSplineSetWalkSpeed => {
            }
            CompressedMoveOpcode::SmsgSplineSetSwimBackSpeed => {
            }
            CompressedMoveOpcode::SmsgSplineSetTurnRate => {
            }
            CompressedMoveOpcode::SmsgSplineMoveUnroot => {}
            CompressedMoveOpcode::SmsgSplineMoveFeatherFall => {}
            CompressedMoveOpcode::SmsgSplineMoveNormalFall => {}
            CompressedMoveOpcode::SmsgSplineMoveSetHover => {}
            CompressedMoveOpcode::SmsgSplineMoveUnsetHover => {}
            CompressedMoveOpcode::SmsgSplineMoveWaterWalk => {}
            CompressedMoveOpcode::SmsgSplineMoveLandWalk => {}
            CompressedMoveOpcode::SmsgSplineMoveStartSwim => {}
            CompressedMoveOpcode::SmsgSplineMoveStopSwim => {}
            CompressedMoveOpcode::SmsgSplineMoveSetRunMode => {}
            CompressedMoveOpcode::SmsgSplineMoveSetWalkMode => {}
            CompressedMoveOpcode::MsgMoveTimeSkipped => {
            }
            CompressedMoveOpcode::SmsgSplineMoveRoot => {}
            CompressedMoveOpcode::MsgMoveStartAscend => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStopAscend => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetFlightSpeed => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetFlightBackSpeed => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::SmsgSplineSetFlightSpeed => {
            }
            CompressedMoveOpcode::SmsgSplineSetFlightBackSpeed => {
            }
            CompressedMoveOpcode::MsgMoveStartDescend => {
                // info: MovementInfo
                opcode_if_info = MovementInfo::read(&mut r)?;

            }
            CompressedMoveOpcode::SmsgSplineMoveSetFlying => {}
            CompressedMoveOpcode::SmsgSplineMoveUnsetFlying => {}
        };

        match opcode {
            CompressedMoveOpcode::MsgMoveStartForward => {
            }
            CompressedMoveOpcode::MsgMoveStartBackward => {
            }
            CompressedMoveOpcode::MsgMoveStop => {
            }
            CompressedMoveOpcode::MsgMoveStartStrafeLeft => {
            }
            CompressedMoveOpcode::MsgMoveStartStrafeRight => {
            }
            CompressedMoveOpcode::MsgMoveStopStrafe => {
            }
            CompressedMoveOpcode::MsgMoveJump => {
            }
            CompressedMoveOpcode::MsgMoveStartTurnLeft => {
            }
            CompressedMoveOpcode::MsgMoveStartTurnRight => {
            }
            CompressedMoveOpcode::MsgMoveStopTurn => {
            }
            CompressedMoveOpcode::MsgMoveStartPitchUp => {
            }
            CompressedMoveOpcode::MsgMoveStartPitchDown => {
            }
            CompressedMoveOpcode::MsgMoveStopPitch => {
            }
            CompressedMoveOpcode::MsgMoveSetRunMode => {
            }
            CompressedMoveOpcode::MsgMoveSetWalkMode => {
            }
            CompressedMoveOpcode::MsgMoveFallLand => {
            }
            CompressedMoveOpcode::MsgMoveStartSwim => {
            }
            CompressedMoveOpcode::MsgMoveStopSwim => {
            }
            CompressedMoveOpcode::MsgMoveSetRunSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetRunBackSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetWalkSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetSwimSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetSwimBackSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetTurnRate => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetFacing => {
            }
            CompressedMoveOpcode::MsgMoveSetPitch => {
            }
            CompressedMoveOpcode::SmsgMonsterMove => {
                // monster_move: MonsterMove
                opcode_if_monster_move = MonsterMove::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveRoot => {
            }
            CompressedMoveOpcode::MsgMoveUnroot => {
            }
            CompressedMoveOpcode::MsgMoveHeartbeat => {
            }
            CompressedMoveOpcode::MsgMoveKnockBack => {
                // cos_angle: f32
                opcode_if_cos_angle = crate::util::read_f32_le(&mut r)?;

                // sin_angle: f32
                opcode_if_sin_angle = crate::util::read_f32_le(&mut r)?;

                // x_y_speed: f32
                opcode_if_x_y_speed = crate::util::read_f32_le(&mut r)?;

                // z_speed: f32
                opcode_if_z_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveHover => {
            }
            CompressedMoveOpcode::SmsgMonsterMoveTransport => {
                // transport: PackedGuid
                opcode_if_transport = crate::util::read_packed_guid(&mut r)?;

                // monster_move_transport: MonsterMove
                opcode_if_monster_move_transport = MonsterMove::read(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveFeatherFall => {
            }
            CompressedMoveOpcode::MsgMoveWaterWalk => {
            }
            CompressedMoveOpcode::SmsgSplineSetRunSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::SmsgSplineSetRunBackSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::SmsgSplineSetSwimSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::SmsgSplineSetWalkSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::SmsgSplineSetSwimBackSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::SmsgSplineSetTurnRate => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::SmsgSplineMoveUnroot => {}
            CompressedMoveOpcode::SmsgSplineMoveFeatherFall => {}
            CompressedMoveOpcode::SmsgSplineMoveNormalFall => {}
            CompressedMoveOpcode::SmsgSplineMoveSetHover => {}
            CompressedMoveOpcode::SmsgSplineMoveUnsetHover => {}
            CompressedMoveOpcode::SmsgSplineMoveWaterWalk => {}
            CompressedMoveOpcode::SmsgSplineMoveLandWalk => {}
            CompressedMoveOpcode::SmsgSplineMoveStartSwim => {}
            CompressedMoveOpcode::SmsgSplineMoveStopSwim => {}
            CompressedMoveOpcode::SmsgSplineMoveSetRunMode => {}
            CompressedMoveOpcode::SmsgSplineMoveSetWalkMode => {}
            CompressedMoveOpcode::MsgMoveTimeSkipped => {
                // time_skipped: u32
                opcode_if_time_skipped = crate::util::read_u32_le(&mut r)?;

            }
            CompressedMoveOpcode::SmsgSplineMoveRoot => {}
            CompressedMoveOpcode::MsgMoveStartAscend => {
            }
            CompressedMoveOpcode::MsgMoveStopAscend => {
            }
            CompressedMoveOpcode::MsgMoveSetFlightSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveSetFlightBackSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::SmsgSplineSetFlightSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::SmsgSplineSetFlightBackSpeed => {
                // speed: f32
                opcode_if_speed = crate::util::read_f32_le(&mut r)?;

            }
            CompressedMoveOpcode::MsgMoveStartDescend => {
            }
            CompressedMoveOpcode::SmsgSplineMoveSetFlying => {}
            CompressedMoveOpcode::SmsgSplineMoveUnsetFlying => {}
        };

        let opcode_if = match opcode {
            CompressedMoveOpcode::MsgMoveStartForward => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStartForward {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStartBackward => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStartBackward {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStop => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStop {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStartStrafeLeft => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStartStrafeLeft {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStartStrafeRight => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStartStrafeRight {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStopStrafe => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStopStrafe {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveJump => {
                CompressedMove_CompressedMoveOpcode::MsgMoveJump {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStartTurnLeft => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStartTurnLeft {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStartTurnRight => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStartTurnRight {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStopTurn => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStopTurn {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStartPitchUp => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStartPitchUp {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStartPitchDown => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStartPitchDown {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStopPitch => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStopPitch {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveSetRunMode => {
                CompressedMove_CompressedMoveOpcode::MsgMoveSetRunMode {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveSetWalkMode => {
                CompressedMove_CompressedMoveOpcode::MsgMoveSetWalkMode {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveFallLand => {
                CompressedMove_CompressedMoveOpcode::MsgMoveFallLand {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStartSwim => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStartSwim {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStopSwim => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStopSwim {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveSetRunSpeed => {
                CompressedMove_CompressedMoveOpcode::MsgMoveSetRunSpeed {
                    info: opcode_if_info,
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::MsgMoveSetRunBackSpeed => {
                CompressedMove_CompressedMoveOpcode::MsgMoveSetRunBackSpeed {
                    info: opcode_if_info,
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::MsgMoveSetWalkSpeed => {
                CompressedMove_CompressedMoveOpcode::MsgMoveSetWalkSpeed {
                    info: opcode_if_info,
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::MsgMoveSetSwimSpeed => {
                CompressedMove_CompressedMoveOpcode::MsgMoveSetSwimSpeed {
                    info: opcode_if_info,
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::MsgMoveSetSwimBackSpeed => {
                CompressedMove_CompressedMoveOpcode::MsgMoveSetSwimBackSpeed {
                    info: opcode_if_info,
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::MsgMoveSetTurnRate => {
                CompressedMove_CompressedMoveOpcode::MsgMoveSetTurnRate {
                    info: opcode_if_info,
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::MsgMoveSetFacing => {
                CompressedMove_CompressedMoveOpcode::MsgMoveSetFacing {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveSetPitch => {
                CompressedMove_CompressedMoveOpcode::MsgMoveSetPitch {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::SmsgMonsterMove => {
                CompressedMove_CompressedMoveOpcode::SmsgMonsterMove {
                    monster_move: opcode_if_monster_move,
                }
            }
            CompressedMoveOpcode::MsgMoveRoot => {
                CompressedMove_CompressedMoveOpcode::MsgMoveRoot {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveUnroot => {
                CompressedMove_CompressedMoveOpcode::MsgMoveUnroot {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveHeartbeat => {
                CompressedMove_CompressedMoveOpcode::MsgMoveHeartbeat {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveKnockBack => {
                CompressedMove_CompressedMoveOpcode::MsgMoveKnockBack {
                    cos_angle: opcode_if_cos_angle,
                    info: opcode_if_info,
                    sin_angle: opcode_if_sin_angle,
                    x_y_speed: opcode_if_x_y_speed,
                    z_speed: opcode_if_z_speed,
                }
            }
            CompressedMoveOpcode::MsgMoveHover => {
                CompressedMove_CompressedMoveOpcode::MsgMoveHover {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::SmsgMonsterMoveTransport => {
                CompressedMove_CompressedMoveOpcode::SmsgMonsterMoveTransport {
                    monster_move_transport: opcode_if_monster_move_transport,
                    transport: opcode_if_transport,
                }
            }
            CompressedMoveOpcode::MsgMoveFeatherFall => {
                CompressedMove_CompressedMoveOpcode::MsgMoveFeatherFall {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveWaterWalk => {
                CompressedMove_CompressedMoveOpcode::MsgMoveWaterWalk {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::SmsgSplineSetRunSpeed => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineSetRunSpeed {
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::SmsgSplineSetRunBackSpeed => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineSetRunBackSpeed {
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::SmsgSplineSetSwimSpeed => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineSetSwimSpeed {
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::SmsgSplineSetWalkSpeed => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineSetWalkSpeed {
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::SmsgSplineSetSwimBackSpeed => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineSetSwimBackSpeed {
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::SmsgSplineSetTurnRate => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineSetTurnRate {
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveUnroot => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveUnroot {
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveFeatherFall => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveFeatherFall {
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveNormalFall => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveNormalFall {
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveSetHover => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveSetHover {
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveUnsetHover => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveUnsetHover {
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveWaterWalk => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveWaterWalk {
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveLandWalk => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveLandWalk {
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveStartSwim => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveStartSwim {
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveStopSwim => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveStopSwim {
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveSetRunMode => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveSetRunMode {
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveSetWalkMode => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveSetWalkMode {
                }
            }
            CompressedMoveOpcode::MsgMoveTimeSkipped => {
                CompressedMove_CompressedMoveOpcode::MsgMoveTimeSkipped {
                    time_skipped: opcode_if_time_skipped,
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveRoot => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveRoot {
                }
            }
            CompressedMoveOpcode::MsgMoveStartAscend => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStartAscend {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveStopAscend => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStopAscend {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::MsgMoveSetFlightSpeed => {
                CompressedMove_CompressedMoveOpcode::MsgMoveSetFlightSpeed {
                    info: opcode_if_info,
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::MsgMoveSetFlightBackSpeed => {
                CompressedMove_CompressedMoveOpcode::MsgMoveSetFlightBackSpeed {
                    info: opcode_if_info,
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::SmsgSplineSetFlightSpeed => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineSetFlightSpeed {
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::SmsgSplineSetFlightBackSpeed => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineSetFlightBackSpeed {
                    speed: opcode_if_speed,
                }
            }
            CompressedMoveOpcode::MsgMoveStartDescend => {
                CompressedMove_CompressedMoveOpcode::MsgMoveStartDescend {
                    info: opcode_if_info,
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveSetFlying => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveSetFlying {
                }
            }
            CompressedMoveOpcode::SmsgSplineMoveUnsetFlying => {
                CompressedMove_CompressedMoveOpcode::SmsgSplineMoveUnsetFlying {
                }
            }
        };

        Ok(Self {
            opcode: opcode_if,
            guid,
        })
    }

}

impl CompressedMove {
    pub(crate) fn size(&self) -> usize {
        1 // size: u8
        + self.opcode.size() // opcode: CompressedMove_CompressedMoveOpcode
        + crate::util::packed_guid_size(&self.guid) // guid: PackedGuid
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum CompressedMove_CompressedMoveOpcode {
    MsgMoveStartForward {
        info: MovementInfo,
    },
    MsgMoveStartBackward {
        info: MovementInfo,
    },
    MsgMoveStop {
        info: MovementInfo,
    },
    MsgMoveStartStrafeLeft {
        info: MovementInfo,
    },
    MsgMoveStartStrafeRight {
        info: MovementInfo,
    },
    MsgMoveStopStrafe {
        info: MovementInfo,
    },
    MsgMoveJump {
        info: MovementInfo,
    },
    MsgMoveStartTurnLeft {
        info: MovementInfo,
    },
    MsgMoveStartTurnRight {
        info: MovementInfo,
    },
    MsgMoveStopTurn {
        info: MovementInfo,
    },
    MsgMoveStartPitchUp {
        info: MovementInfo,
    },
    MsgMoveStartPitchDown {
        info: MovementInfo,
    },
    MsgMoveStopPitch {
        info: MovementInfo,
    },
    MsgMoveSetRunMode {
        info: MovementInfo,
    },
    MsgMoveSetWalkMode {
        info: MovementInfo,
    },
    MsgMoveFallLand {
        info: MovementInfo,
    },
    MsgMoveStartSwim {
        info: MovementInfo,
    },
    MsgMoveStopSwim {
        info: MovementInfo,
    },
    MsgMoveSetRunSpeed {
        info: MovementInfo,
        speed: f32,
    },
    MsgMoveSetRunBackSpeed {
        info: MovementInfo,
        speed: f32,
    },
    MsgMoveSetWalkSpeed {
        info: MovementInfo,
        speed: f32,
    },
    MsgMoveSetSwimSpeed {
        info: MovementInfo,
        speed: f32,
    },
    MsgMoveSetSwimBackSpeed {
        info: MovementInfo,
        speed: f32,
    },
    MsgMoveSetTurnRate {
        info: MovementInfo,
        speed: f32,
    },
    MsgMoveSetFacing {
        info: MovementInfo,
    },
    MsgMoveSetPitch {
        info: MovementInfo,
    },
    SmsgMonsterMove {
        monster_move: MonsterMove,
    },
    MsgMoveRoot {
        info: MovementInfo,
    },
    MsgMoveUnroot {
        info: MovementInfo,
    },
    MsgMoveHeartbeat {
        info: MovementInfo,
    },
    MsgMoveKnockBack {
        cos_angle: f32,
        info: MovementInfo,
        sin_angle: f32,
        x_y_speed: f32,
        z_speed: f32,
    },
    MsgMoveHover {
        info: MovementInfo,
    },
    SmsgMonsterMoveTransport {
        monster_move_transport: MonsterMove,
        transport: Guid,
    },
    MsgMoveFeatherFall {
        info: MovementInfo,
    },
    MsgMoveWaterWalk {
        info: MovementInfo,
    },
    SmsgSplineSetRunSpeed {
        speed: f32,
    },
    SmsgSplineSetRunBackSpeed {
        speed: f32,
    },
    SmsgSplineSetSwimSpeed {
        speed: f32,
    },
    SmsgSplineSetWalkSpeed {
        speed: f32,
    },
    SmsgSplineSetSwimBackSpeed {
        speed: f32,
    },
    SmsgSplineSetTurnRate {
        speed: f32,
    },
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
    MsgMoveTimeSkipped {
        time_skipped: u32,
    },
    SmsgSplineMoveRoot,
    MsgMoveStartAscend {
        info: MovementInfo,
    },
    MsgMoveStopAscend {
        info: MovementInfo,
    },
    MsgMoveSetFlightSpeed {
        info: MovementInfo,
        speed: f32,
    },
    MsgMoveSetFlightBackSpeed {
        info: MovementInfo,
        speed: f32,
    },
    SmsgSplineSetFlightSpeed {
        speed: f32,
    },
    SmsgSplineSetFlightBackSpeed {
        speed: f32,
    },
    MsgMoveStartDescend {
        info: MovementInfo,
    },
    SmsgSplineMoveSetFlying,
    SmsgSplineMoveUnsetFlying,
}

impl Default for CompressedMove_CompressedMoveOpcode {
    fn default() -> Self {
        // First enumerator without any fields
        Self::SmsgSplineMoveUnroot
    }
}

impl CompressedMove_CompressedMoveOpcode {
    pub(crate) const fn as_int(&self) -> u16 {
        match self {
            Self::MsgMoveStartForward { .. } => 181,
            Self::MsgMoveStartBackward { .. } => 182,
            Self::MsgMoveStop { .. } => 183,
            Self::MsgMoveStartStrafeLeft { .. } => 184,
            Self::MsgMoveStartStrafeRight { .. } => 185,
            Self::MsgMoveStopStrafe { .. } => 186,
            Self::MsgMoveJump { .. } => 187,
            Self::MsgMoveStartTurnLeft { .. } => 188,
            Self::MsgMoveStartTurnRight { .. } => 189,
            Self::MsgMoveStopTurn { .. } => 190,
            Self::MsgMoveStartPitchUp { .. } => 191,
            Self::MsgMoveStartPitchDown { .. } => 192,
            Self::MsgMoveStopPitch { .. } => 193,
            Self::MsgMoveSetRunMode { .. } => 194,
            Self::MsgMoveSetWalkMode { .. } => 195,
            Self::MsgMoveFallLand { .. } => 201,
            Self::MsgMoveStartSwim { .. } => 202,
            Self::MsgMoveStopSwim { .. } => 203,
            Self::MsgMoveSetRunSpeed { .. } => 205,
            Self::MsgMoveSetRunBackSpeed { .. } => 207,
            Self::MsgMoveSetWalkSpeed { .. } => 209,
            Self::MsgMoveSetSwimSpeed { .. } => 211,
            Self::MsgMoveSetSwimBackSpeed { .. } => 213,
            Self::MsgMoveSetTurnRate { .. } => 216,
            Self::MsgMoveSetFacing { .. } => 218,
            Self::MsgMoveSetPitch { .. } => 219,
            Self::SmsgMonsterMove { .. } => 221,
            Self::MsgMoveRoot { .. } => 236,
            Self::MsgMoveUnroot { .. } => 237,
            Self::MsgMoveHeartbeat { .. } => 238,
            Self::MsgMoveKnockBack { .. } => 241,
            Self::MsgMoveHover { .. } => 247,
            Self::SmsgMonsterMoveTransport { .. } => 686,
            Self::MsgMoveFeatherFall { .. } => 688,
            Self::MsgMoveWaterWalk { .. } => 689,
            Self::SmsgSplineSetRunSpeed { .. } => 766,
            Self::SmsgSplineSetRunBackSpeed { .. } => 767,
            Self::SmsgSplineSetSwimSpeed { .. } => 768,
            Self::SmsgSplineSetWalkSpeed { .. } => 769,
            Self::SmsgSplineSetSwimBackSpeed { .. } => 770,
            Self::SmsgSplineSetTurnRate { .. } => 771,
            Self::SmsgSplineMoveUnroot => 772,
            Self::SmsgSplineMoveFeatherFall => 773,
            Self::SmsgSplineMoveNormalFall => 774,
            Self::SmsgSplineMoveSetHover => 775,
            Self::SmsgSplineMoveUnsetHover => 776,
            Self::SmsgSplineMoveWaterWalk => 777,
            Self::SmsgSplineMoveLandWalk => 778,
            Self::SmsgSplineMoveStartSwim => 779,
            Self::SmsgSplineMoveStopSwim => 780,
            Self::SmsgSplineMoveSetRunMode => 781,
            Self::SmsgSplineMoveSetWalkMode => 782,
            Self::MsgMoveTimeSkipped { .. } => 793,
            Self::SmsgSplineMoveRoot => 794,
            Self::MsgMoveStartAscend { .. } => 857,
            Self::MsgMoveStopAscend { .. } => 858,
            Self::MsgMoveSetFlightSpeed { .. } => 894,
            Self::MsgMoveSetFlightBackSpeed { .. } => 896,
            Self::SmsgSplineSetFlightSpeed { .. } => 901,
            Self::SmsgSplineSetFlightBackSpeed { .. } => 902,
            Self::MsgMoveStartDescend { .. } => 935,
            Self::SmsgSplineMoveSetFlying => 1057,
            Self::SmsgSplineMoveUnsetFlying => 1058,
        }
    }

}

impl std::fmt::Display for CompressedMove_CompressedMoveOpcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MsgMoveStartForward{ .. } => f.write_str("MsgMoveStartForward"),
            Self::MsgMoveStartBackward{ .. } => f.write_str("MsgMoveStartBackward"),
            Self::MsgMoveStop{ .. } => f.write_str("MsgMoveStop"),
            Self::MsgMoveStartStrafeLeft{ .. } => f.write_str("MsgMoveStartStrafeLeft"),
            Self::MsgMoveStartStrafeRight{ .. } => f.write_str("MsgMoveStartStrafeRight"),
            Self::MsgMoveStopStrafe{ .. } => f.write_str("MsgMoveStopStrafe"),
            Self::MsgMoveJump{ .. } => f.write_str("MsgMoveJump"),
            Self::MsgMoveStartTurnLeft{ .. } => f.write_str("MsgMoveStartTurnLeft"),
            Self::MsgMoveStartTurnRight{ .. } => f.write_str("MsgMoveStartTurnRight"),
            Self::MsgMoveStopTurn{ .. } => f.write_str("MsgMoveStopTurn"),
            Self::MsgMoveStartPitchUp{ .. } => f.write_str("MsgMoveStartPitchUp"),
            Self::MsgMoveStartPitchDown{ .. } => f.write_str("MsgMoveStartPitchDown"),
            Self::MsgMoveStopPitch{ .. } => f.write_str("MsgMoveStopPitch"),
            Self::MsgMoveSetRunMode{ .. } => f.write_str("MsgMoveSetRunMode"),
            Self::MsgMoveSetWalkMode{ .. } => f.write_str("MsgMoveSetWalkMode"),
            Self::MsgMoveFallLand{ .. } => f.write_str("MsgMoveFallLand"),
            Self::MsgMoveStartSwim{ .. } => f.write_str("MsgMoveStartSwim"),
            Self::MsgMoveStopSwim{ .. } => f.write_str("MsgMoveStopSwim"),
            Self::MsgMoveSetRunSpeed{ .. } => f.write_str("MsgMoveSetRunSpeed"),
            Self::MsgMoveSetRunBackSpeed{ .. } => f.write_str("MsgMoveSetRunBackSpeed"),
            Self::MsgMoveSetWalkSpeed{ .. } => f.write_str("MsgMoveSetWalkSpeed"),
            Self::MsgMoveSetSwimSpeed{ .. } => f.write_str("MsgMoveSetSwimSpeed"),
            Self::MsgMoveSetSwimBackSpeed{ .. } => f.write_str("MsgMoveSetSwimBackSpeed"),
            Self::MsgMoveSetTurnRate{ .. } => f.write_str("MsgMoveSetTurnRate"),
            Self::MsgMoveSetFacing{ .. } => f.write_str("MsgMoveSetFacing"),
            Self::MsgMoveSetPitch{ .. } => f.write_str("MsgMoveSetPitch"),
            Self::SmsgMonsterMove{ .. } => f.write_str("SmsgMonsterMove"),
            Self::MsgMoveRoot{ .. } => f.write_str("MsgMoveRoot"),
            Self::MsgMoveUnroot{ .. } => f.write_str("MsgMoveUnroot"),
            Self::MsgMoveHeartbeat{ .. } => f.write_str("MsgMoveHeartbeat"),
            Self::MsgMoveKnockBack{ .. } => f.write_str("MsgMoveKnockBack"),
            Self::MsgMoveHover{ .. } => f.write_str("MsgMoveHover"),
            Self::SmsgMonsterMoveTransport{ .. } => f.write_str("SmsgMonsterMoveTransport"),
            Self::MsgMoveFeatherFall{ .. } => f.write_str("MsgMoveFeatherFall"),
            Self::MsgMoveWaterWalk{ .. } => f.write_str("MsgMoveWaterWalk"),
            Self::SmsgSplineSetRunSpeed{ .. } => f.write_str("SmsgSplineSetRunSpeed"),
            Self::SmsgSplineSetRunBackSpeed{ .. } => f.write_str("SmsgSplineSetRunBackSpeed"),
            Self::SmsgSplineSetSwimSpeed{ .. } => f.write_str("SmsgSplineSetSwimSpeed"),
            Self::SmsgSplineSetWalkSpeed{ .. } => f.write_str("SmsgSplineSetWalkSpeed"),
            Self::SmsgSplineSetSwimBackSpeed{ .. } => f.write_str("SmsgSplineSetSwimBackSpeed"),
            Self::SmsgSplineSetTurnRate{ .. } => f.write_str("SmsgSplineSetTurnRate"),
            Self::SmsgSplineMoveUnroot => f.write_str("SmsgSplineMoveUnroot"),
            Self::SmsgSplineMoveFeatherFall => f.write_str("SmsgSplineMoveFeatherFall"),
            Self::SmsgSplineMoveNormalFall => f.write_str("SmsgSplineMoveNormalFall"),
            Self::SmsgSplineMoveSetHover => f.write_str("SmsgSplineMoveSetHover"),
            Self::SmsgSplineMoveUnsetHover => f.write_str("SmsgSplineMoveUnsetHover"),
            Self::SmsgSplineMoveWaterWalk => f.write_str("SmsgSplineMoveWaterWalk"),
            Self::SmsgSplineMoveLandWalk => f.write_str("SmsgSplineMoveLandWalk"),
            Self::SmsgSplineMoveStartSwim => f.write_str("SmsgSplineMoveStartSwim"),
            Self::SmsgSplineMoveStopSwim => f.write_str("SmsgSplineMoveStopSwim"),
            Self::SmsgSplineMoveSetRunMode => f.write_str("SmsgSplineMoveSetRunMode"),
            Self::SmsgSplineMoveSetWalkMode => f.write_str("SmsgSplineMoveSetWalkMode"),
            Self::MsgMoveTimeSkipped{ .. } => f.write_str("MsgMoveTimeSkipped"),
            Self::SmsgSplineMoveRoot => f.write_str("SmsgSplineMoveRoot"),
            Self::MsgMoveStartAscend{ .. } => f.write_str("MsgMoveStartAscend"),
            Self::MsgMoveStopAscend{ .. } => f.write_str("MsgMoveStopAscend"),
            Self::MsgMoveSetFlightSpeed{ .. } => f.write_str("MsgMoveSetFlightSpeed"),
            Self::MsgMoveSetFlightBackSpeed{ .. } => f.write_str("MsgMoveSetFlightBackSpeed"),
            Self::SmsgSplineSetFlightSpeed{ .. } => f.write_str("SmsgSplineSetFlightSpeed"),
            Self::SmsgSplineSetFlightBackSpeed{ .. } => f.write_str("SmsgSplineSetFlightBackSpeed"),
            Self::MsgMoveStartDescend{ .. } => f.write_str("MsgMoveStartDescend"),
            Self::SmsgSplineMoveSetFlying => f.write_str("SmsgSplineMoveSetFlying"),
            Self::SmsgSplineMoveUnsetFlying => f.write_str("SmsgSplineMoveUnsetFlying"),
        }
    }
}

impl CompressedMove_CompressedMoveOpcode {
    pub(crate) fn size(&self) -> usize {
        match self {
            Self::MsgMoveStartForward {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStartBackward {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStop {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStartStrafeLeft {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStartStrafeRight {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStopStrafe {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveJump {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStartTurnLeft {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStartTurnRight {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStopTurn {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStartPitchUp {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStartPitchDown {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStopPitch {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveSetRunMode {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveSetWalkMode {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveFallLand {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStartSwim {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStopSwim {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveSetRunSpeed {
                info,
                ..
            } => {
                2
                + info.size() // info: MovementInfo
                + 4 // speed: f32
            }
            Self::MsgMoveSetRunBackSpeed {
                info,
                ..
            } => {
                2
                + info.size() // info: MovementInfo
                + 4 // speed: f32
            }
            Self::MsgMoveSetWalkSpeed {
                info,
                ..
            } => {
                2
                + info.size() // info: MovementInfo
                + 4 // speed: f32
            }
            Self::MsgMoveSetSwimSpeed {
                info,
                ..
            } => {
                2
                + info.size() // info: MovementInfo
                + 4 // speed: f32
            }
            Self::MsgMoveSetSwimBackSpeed {
                info,
                ..
            } => {
                2
                + info.size() // info: MovementInfo
                + 4 // speed: f32
            }
            Self::MsgMoveSetTurnRate {
                info,
                ..
            } => {
                2
                + info.size() // info: MovementInfo
                + 4 // speed: f32
            }
            Self::MsgMoveSetFacing {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveSetPitch {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::SmsgMonsterMove {
                monster_move,
            } => {
                2
                + monster_move.size() // monster_move: MonsterMove
            }
            Self::MsgMoveRoot {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveUnroot {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveHeartbeat {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveKnockBack {
                info,
                ..
            } => {
                2
                + 4 // cos_angle: f32
                + info.size() // info: MovementInfo
                + 4 // sin_angle: f32
                + 4 // x_y_speed: f32
                + 4 // z_speed: f32
            }
            Self::MsgMoveHover {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::SmsgMonsterMoveTransport {
                monster_move_transport,
                transport,
            } => {
                2
                + monster_move_transport.size() // monster_move_transport: MonsterMove
                + crate::util::packed_guid_size(&transport) // transport: PackedGuid
            }
            Self::MsgMoveFeatherFall {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveWaterWalk {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::SmsgSplineSetRunSpeed {
                ..
            } => {
                2
                + 4 // speed: f32
            }
            Self::SmsgSplineSetRunBackSpeed {
                ..
            } => {
                2
                + 4 // speed: f32
            }
            Self::SmsgSplineSetSwimSpeed {
                ..
            } => {
                2
                + 4 // speed: f32
            }
            Self::SmsgSplineSetWalkSpeed {
                ..
            } => {
                2
                + 4 // speed: f32
            }
            Self::SmsgSplineSetSwimBackSpeed {
                ..
            } => {
                2
                + 4 // speed: f32
            }
            Self::SmsgSplineSetTurnRate {
                ..
            } => {
                2
                + 4 // speed: f32
            }
            Self::MsgMoveTimeSkipped {
                ..
            } => {
                2
                + 4 // time_skipped: u32
            }
            Self::MsgMoveStartAscend {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveStopAscend {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            Self::MsgMoveSetFlightSpeed {
                info,
                ..
            } => {
                2
                + info.size() // info: MovementInfo
                + 4 // speed: f32
            }
            Self::MsgMoveSetFlightBackSpeed {
                info,
                ..
            } => {
                2
                + info.size() // info: MovementInfo
                + 4 // speed: f32
            }
            Self::SmsgSplineSetFlightSpeed {
                ..
            } => {
                2
                + 4 // speed: f32
            }
            Self::SmsgSplineSetFlightBackSpeed {
                ..
            } => {
                2
                + 4 // speed: f32
            }
            Self::MsgMoveStartDescend {
                info,
            } => {
                2
                + info.size() // info: MovementInfo
            }
            _ => 2,
        }
    }
}

