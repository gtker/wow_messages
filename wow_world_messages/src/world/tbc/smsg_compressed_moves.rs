use crate::Message;
use std::io::{Read, Write};

use crate::Guid;
use crate::tbc::{
    CompressedMove, CompressedMoveOpcode, MonsterMove, MonsterMoveType, MovementFlags, 
    MovementInfo, SplineFlag, TransportInfo, Vector3d, Vector4d,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/smsg/smsg_compressed_moves_2_4_3.wowm:173`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/smsg/smsg_compressed_moves_2_4_3.wowm#L173):
/// ```text
/// smsg SMSG_COMPRESSED_MOVES = 0x02FB {
///     CompressedMove[-] moves;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct SMSG_COMPRESSED_MOVES {
    pub moves: Vec<CompressedMove>,
}

impl crate::private::Sealed for SMSG_COMPRESSED_MOVES {}
impl SMSG_COMPRESSED_MOVES {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if body_size > 65535 {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        let decompressed_size = crate::util::read_u32_le(r)?;;
        let decompressed_buffer = vec![0; decompressed_size as usize];
        let mut r = &mut flate2::read::ZlibDecoder::new_with_buf(r, decompressed_buffer);
        let mut buf = Vec::with_capacity(decompressed_size as usize);
        r.read_to_end(&mut buf).unwrap();
        let mut r = &buf[..];

        // moves: CompressedMove[-]
        let moves = {
            let mut current_size = {
                0
            };
            let mut moves = Vec::with_capacity(body_size as usize - current_size);
            while !r.is_empty() {
                let a = CompressedMove::read(&mut r)?;
                current_size += a.size();
                moves.push(a);
            }
            moves
        };

        Ok(Self {
            moves,
        })
    }

}

impl crate::Message for SMSG_COMPRESSED_MOVES {
    const OPCODE: u32 = 0x02fb;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_COMPRESSED_MOVES"
    }

    #[cfg(feature = "print-testcase")]
    fn to_test_case_string(&self) -> Option<String> {
        use std::fmt::Write;
        use crate::traits::Message;

        let mut s = String::new();

        writeln!(s, "test SMSG_COMPRESSED_MOVES {{").unwrap();
        // Members
        writeln!(s, "    moves = [").unwrap();
        for v in self.moves.as_slice() {
            writeln!(s, "        {{").unwrap();
            // Members
            writeln!(s, "            opcode = {};", CompressedMoveOpcode::try_from(v.opcode.as_int()).unwrap().as_test_case_value()).unwrap();
            writeln!(s, "            guid = {};", v.guid.guid()).unwrap();
            match &v.opcode {
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartForward {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartBackward {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStop {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartStrafeLeft {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartStrafeRight {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStopStrafe {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveJump {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartTurnLeft {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartTurnRight {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStopTurn {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartPitchUp {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartPitchDown {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStopPitch {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetRunMode {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetWalkMode {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveFallLand {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartSwim {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStopSwim {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetRunSpeed {
                    info,
                    speed,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetRunBackSpeed {
                    info,
                    speed,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetWalkSpeed {
                    info,
                    speed,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetSwimSpeed {
                    info,
                    speed,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetSwimBackSpeed {
                    info,
                    speed,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetTurnRate {
                    info,
                    speed,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetFacing {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetPitch {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgMonsterMove {
                    monster_move,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveRoot {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveUnroot {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveHeartbeat {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveKnockBack {
                    cos_angle,
                    info,
                    sin_angle,
                    x_y_speed,
                    z_speed,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveHover {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgMonsterMoveTransport {
                    monster_move_transport,
                    transport,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveFeatherFall {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveWaterWalk {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetRunSpeed {
                    speed,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetRunBackSpeed {
                    speed,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetSwimSpeed {
                    speed,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetWalkSpeed {
                    speed,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetSwimBackSpeed {
                    speed,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetTurnRate {
                    speed,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveTimeSkipped {
                    time_skipped,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartAscend {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStopAscend {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetFlightSpeed {
                    info,
                    speed,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetFlightBackSpeed {
                    info,
                    speed,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetFlightSpeed {
                    speed,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetFlightBackSpeed {
                    speed,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartDescend {
                    info,
                } => {
                    // info: MovementInfo
                    writeln!(s, "            info = {{").unwrap();
                    // Members
                    writeln!(s, "                flags = {};", MovementFlags::new(info.flags.as_int()).as_test_case_value()).unwrap();
                    writeln!(s, "                extra_flags = {};", info.extra_flags).unwrap();
                    writeln!(s, "                timestamp = {};", info.timestamp).unwrap();
                    // position: Vector4d
                    writeln!(s, "                position = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if info.position.x.to_string().contains('.') { info.position.x.to_string() } else { format!("{}.0", info.position.x) }).unwrap();
                    writeln!(s, "                    y = {};", if info.position.y.to_string().contains('.') { info.position.y.to_string() } else { format!("{}.0", info.position.y) }).unwrap();
                    writeln!(s, "                    z = {};", if info.position.z.to_string().contains('.') { info.position.z.to_string() } else { format!("{}.0", info.position.z) }).unwrap();
                    writeln!(s, "                    orientation = {};", if info.position.orientation.to_string().contains('.') { info.position.orientation.to_string() } else { format!("{}.0", info.position.orientation) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    if let Some(if_statement) = &info.flags.get_on_transport() {
                        // transport: TransportInfo
                        writeln!(s, "                transport = {{").unwrap();
                        // Members
                        writeln!(s, "                    guid = {};", if_statement.transport.guid.guid()).unwrap();
                        // position: Vector4d
                        writeln!(s, "                    position = {{").unwrap();
                        // Members
                        writeln!(s, "                        x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
                        writeln!(s, "                        y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
                        writeln!(s, "                        z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
                        writeln!(s, "                        orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

                        writeln!(s, "                    }};").unwrap();
                        writeln!(s, "                    timestamp = {};", if_statement.transport.timestamp).unwrap();

                        writeln!(s, "                }};").unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_swimming() {
                        match if_statement {
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Swimming {
                                pitch1,
                            } => {
                                writeln!(s, "                pitch1 = {};", if pitch1.to_string().contains('.') { pitch1.to_string() } else { format!("{}.0", pitch1) }).unwrap();
                            }
                            crate::tbc::MovementInfo_MovementFlags_Swimming::Ontransport {
                                pitch2,
                            } => {
                                writeln!(s, "                pitch2 = {};", if pitch2.to_string().contains('.') { pitch2.to_string() } else { format!("{}.0", pitch2) }).unwrap();
                            }
                        }
                    }

                    writeln!(s, "                fall_time = {};", if info.fall_time.to_string().contains('.') { info.fall_time.to_string() } else { format!("{}.0", info.fall_time) }).unwrap();
                    if let Some(if_statement) = &info.flags.get_jumping() {
                        writeln!(s, "                z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
                        writeln!(s, "                cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
                        writeln!(s, "                sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
                        writeln!(s, "                xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
                    }

                    if let Some(if_statement) = &info.flags.get_spline_elevation() {
                        writeln!(s, "                spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
                    }


                    writeln!(s, "            }};").unwrap();
                }
                _ => {}
            }

            match &v.opcode {
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartForward {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartBackward {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStop {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartStrafeLeft {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartStrafeRight {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStopStrafe {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveJump {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartTurnLeft {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartTurnRight {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStopTurn {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartPitchUp {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartPitchDown {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStopPitch {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetRunMode {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetWalkMode {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveFallLand {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartSwim {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStopSwim {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetRunSpeed {
                    info,
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetRunBackSpeed {
                    info,
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetWalkSpeed {
                    info,
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetSwimSpeed {
                    info,
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetSwimBackSpeed {
                    info,
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetTurnRate {
                    info,
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetFacing {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetPitch {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgMonsterMove {
                    monster_move,
                } => {
                    // monster_move: MonsterMove
                    writeln!(s, "            monster_move = {{").unwrap();
                    // Members
                    // spline_point: Vector3d
                    writeln!(s, "                spline_point = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if monster_move.spline_point.x.to_string().contains('.') { monster_move.spline_point.x.to_string() } else { format!("{}.0", monster_move.spline_point.x) }).unwrap();
                    writeln!(s, "                    y = {};", if monster_move.spline_point.y.to_string().contains('.') { monster_move.spline_point.y.to_string() } else { format!("{}.0", monster_move.spline_point.y) }).unwrap();
                    writeln!(s, "                    z = {};", if monster_move.spline_point.z.to_string().contains('.') { monster_move.spline_point.z.to_string() } else { format!("{}.0", monster_move.spline_point.z) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    writeln!(s, "                spline_id = {};", monster_move.spline_id).unwrap();
                    writeln!(s, "                move_type = {};", MonsterMoveType::try_from(monster_move.move_type.as_int()).unwrap().as_test_case_value()).unwrap();
                    match &monster_move.move_type {
                        crate::tbc::MonsterMove_MonsterMoveType::Normal {
                            duration,
                            spline_flags,
                        } => {
                        }
                        crate::tbc::MonsterMove_MonsterMoveType::FacingSpot {
                            duration,
                            position,
                            spline_flags,
                        } => {
                            // position: Vector3d
                            writeln!(s, "                position = {{").unwrap();
                            // Members
                            writeln!(s, "                    x = {};", if position.x.to_string().contains('.') { position.x.to_string() } else { format!("{}.0", position.x) }).unwrap();
                            writeln!(s, "                    y = {};", if position.y.to_string().contains('.') { position.y.to_string() } else { format!("{}.0", position.y) }).unwrap();
                            writeln!(s, "                    z = {};", if position.z.to_string().contains('.') { position.z.to_string() } else { format!("{}.0", position.z) }).unwrap();

                            writeln!(s, "                }};").unwrap();
                        }
                        crate::tbc::MonsterMove_MonsterMoveType::FacingTarget {
                            duration,
                            spline_flags,
                            target,
                        } => {
                            writeln!(s, "                target = {};", target.guid()).unwrap();
                        }
                        crate::tbc::MonsterMove_MonsterMoveType::FacingAngle {
                            angle,
                            duration,
                            spline_flags,
                        } => {
                            writeln!(s, "                angle = {};", if angle.to_string().contains('.') { angle.to_string() } else { format!("{}.0", angle) }).unwrap();
                        }
                        _ => {}
                    }

                    match &monster_move.move_type {
                        crate::tbc::MonsterMove_MonsterMoveType::Normal {
                            duration,
                            spline_flags,
                        } => {
                            writeln!(s, "                spline_flags = {};", SplineFlag::new(spline_flags.as_int()).as_test_case_value()).unwrap();
                            writeln!(s, "                duration = {};", duration).unwrap();
                            if let Some(if_statement) = &spline_flags.get_flying() {
                                match if_statement {
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Flying {
                                        points,
                                    } => {
                                        writeln!(s, "                amount_of_points = {};", points.len()).unwrap();
                                        writeln!(s, "                points = [").unwrap();
                                        for v in points.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            // Members
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();

                                            writeln!(s, "                    }},").unwrap();
                                        }
                                        writeln!(s, "                ];").unwrap();
                                    }
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Else {
                                        splines,
                                    } => {
                                        writeln!(s, "                splines = [").unwrap();
                                        for v in splines.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();
                                            writeln!(s, "                    }},").unwrap();
                                        }

                                        writeln!(s, "                ];").unwrap();
                                    }
                                }
                            }

                        }
                        crate::tbc::MonsterMove_MonsterMoveType::FacingSpot {
                            duration,
                            position,
                            spline_flags,
                        } => {
                            writeln!(s, "                spline_flags = {};", SplineFlag::new(spline_flags.as_int()).as_test_case_value()).unwrap();
                            writeln!(s, "                duration = {};", duration).unwrap();
                            if let Some(if_statement) = &spline_flags.get_flying() {
                                match if_statement {
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Flying {
                                        points,
                                    } => {
                                        writeln!(s, "                amount_of_points = {};", points.len()).unwrap();
                                        writeln!(s, "                points = [").unwrap();
                                        for v in points.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            // Members
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();

                                            writeln!(s, "                    }},").unwrap();
                                        }
                                        writeln!(s, "                ];").unwrap();
                                    }
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Else {
                                        splines,
                                    } => {
                                        writeln!(s, "                splines = [").unwrap();
                                        for v in splines.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();
                                            writeln!(s, "                    }},").unwrap();
                                        }

                                        writeln!(s, "                ];").unwrap();
                                    }
                                }
                            }

                        }
                        crate::tbc::MonsterMove_MonsterMoveType::FacingTarget {
                            duration,
                            spline_flags,
                            target,
                        } => {
                            writeln!(s, "                spline_flags = {};", SplineFlag::new(spline_flags.as_int()).as_test_case_value()).unwrap();
                            writeln!(s, "                duration = {};", duration).unwrap();
                            if let Some(if_statement) = &spline_flags.get_flying() {
                                match if_statement {
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Flying {
                                        points,
                                    } => {
                                        writeln!(s, "                amount_of_points = {};", points.len()).unwrap();
                                        writeln!(s, "                points = [").unwrap();
                                        for v in points.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            // Members
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();

                                            writeln!(s, "                    }},").unwrap();
                                        }
                                        writeln!(s, "                ];").unwrap();
                                    }
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Else {
                                        splines,
                                    } => {
                                        writeln!(s, "                splines = [").unwrap();
                                        for v in splines.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();
                                            writeln!(s, "                    }},").unwrap();
                                        }

                                        writeln!(s, "                ];").unwrap();
                                    }
                                }
                            }

                        }
                        crate::tbc::MonsterMove_MonsterMoveType::FacingAngle {
                            angle,
                            duration,
                            spline_flags,
                        } => {
                            writeln!(s, "                spline_flags = {};", SplineFlag::new(spline_flags.as_int()).as_test_case_value()).unwrap();
                            writeln!(s, "                duration = {};", duration).unwrap();
                            if let Some(if_statement) = &spline_flags.get_flying() {
                                match if_statement {
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Flying {
                                        points,
                                    } => {
                                        writeln!(s, "                amount_of_points = {};", points.len()).unwrap();
                                        writeln!(s, "                points = [").unwrap();
                                        for v in points.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            // Members
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();

                                            writeln!(s, "                    }},").unwrap();
                                        }
                                        writeln!(s, "                ];").unwrap();
                                    }
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Else {
                                        splines,
                                    } => {
                                        writeln!(s, "                splines = [").unwrap();
                                        for v in splines.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();
                                            writeln!(s, "                    }},").unwrap();
                                        }

                                        writeln!(s, "                ];").unwrap();
                                    }
                                }
                            }

                        }
                        _ => {}
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveRoot {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveUnroot {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveHeartbeat {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveKnockBack {
                    cos_angle,
                    info,
                    sin_angle,
                    x_y_speed,
                    z_speed,
                } => {
                    writeln!(s, "            cos_angle = {};", if cos_angle.to_string().contains('.') { cos_angle.to_string() } else { format!("{}.0", cos_angle) }).unwrap();
                    writeln!(s, "            sin_angle = {};", if sin_angle.to_string().contains('.') { sin_angle.to_string() } else { format!("{}.0", sin_angle) }).unwrap();
                    writeln!(s, "            x_y_speed = {};", if x_y_speed.to_string().contains('.') { x_y_speed.to_string() } else { format!("{}.0", x_y_speed) }).unwrap();
                    writeln!(s, "            z_speed = {};", if z_speed.to_string().contains('.') { z_speed.to_string() } else { format!("{}.0", z_speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveHover {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgMonsterMoveTransport {
                    monster_move_transport,
                    transport,
                } => {
                    writeln!(s, "            transport = {};", transport.guid()).unwrap();
                    // monster_move_transport: MonsterMove
                    writeln!(s, "            monster_move_transport = {{").unwrap();
                    // Members
                    // spline_point: Vector3d
                    writeln!(s, "                spline_point = {{").unwrap();
                    // Members
                    writeln!(s, "                    x = {};", if monster_move_transport.spline_point.x.to_string().contains('.') { monster_move_transport.spline_point.x.to_string() } else { format!("{}.0", monster_move_transport.spline_point.x) }).unwrap();
                    writeln!(s, "                    y = {};", if monster_move_transport.spline_point.y.to_string().contains('.') { monster_move_transport.spline_point.y.to_string() } else { format!("{}.0", monster_move_transport.spline_point.y) }).unwrap();
                    writeln!(s, "                    z = {};", if monster_move_transport.spline_point.z.to_string().contains('.') { monster_move_transport.spline_point.z.to_string() } else { format!("{}.0", monster_move_transport.spline_point.z) }).unwrap();

                    writeln!(s, "                }};").unwrap();
                    writeln!(s, "                spline_id = {};", monster_move_transport.spline_id).unwrap();
                    writeln!(s, "                move_type = {};", MonsterMoveType::try_from(monster_move_transport.move_type.as_int()).unwrap().as_test_case_value()).unwrap();
                    match &monster_move_transport.move_type {
                        crate::tbc::MonsterMove_MonsterMoveType::Normal {
                            duration,
                            spline_flags,
                        } => {
                        }
                        crate::tbc::MonsterMove_MonsterMoveType::FacingSpot {
                            duration,
                            position,
                            spline_flags,
                        } => {
                            // position: Vector3d
                            writeln!(s, "                position = {{").unwrap();
                            // Members
                            writeln!(s, "                    x = {};", if position.x.to_string().contains('.') { position.x.to_string() } else { format!("{}.0", position.x) }).unwrap();
                            writeln!(s, "                    y = {};", if position.y.to_string().contains('.') { position.y.to_string() } else { format!("{}.0", position.y) }).unwrap();
                            writeln!(s, "                    z = {};", if position.z.to_string().contains('.') { position.z.to_string() } else { format!("{}.0", position.z) }).unwrap();

                            writeln!(s, "                }};").unwrap();
                        }
                        crate::tbc::MonsterMove_MonsterMoveType::FacingTarget {
                            duration,
                            spline_flags,
                            target,
                        } => {
                            writeln!(s, "                target = {};", target.guid()).unwrap();
                        }
                        crate::tbc::MonsterMove_MonsterMoveType::FacingAngle {
                            angle,
                            duration,
                            spline_flags,
                        } => {
                            writeln!(s, "                angle = {};", if angle.to_string().contains('.') { angle.to_string() } else { format!("{}.0", angle) }).unwrap();
                        }
                        _ => {}
                    }

                    match &monster_move_transport.move_type {
                        crate::tbc::MonsterMove_MonsterMoveType::Normal {
                            duration,
                            spline_flags,
                        } => {
                            writeln!(s, "                spline_flags = {};", SplineFlag::new(spline_flags.as_int()).as_test_case_value()).unwrap();
                            writeln!(s, "                duration = {};", duration).unwrap();
                            if let Some(if_statement) = &spline_flags.get_flying() {
                                match if_statement {
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Flying {
                                        points,
                                    } => {
                                        writeln!(s, "                amount_of_points = {};", points.len()).unwrap();
                                        writeln!(s, "                points = [").unwrap();
                                        for v in points.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            // Members
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();

                                            writeln!(s, "                    }},").unwrap();
                                        }
                                        writeln!(s, "                ];").unwrap();
                                    }
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Else {
                                        splines,
                                    } => {
                                        writeln!(s, "                splines = [").unwrap();
                                        for v in splines.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();
                                            writeln!(s, "                    }},").unwrap();
                                        }

                                        writeln!(s, "                ];").unwrap();
                                    }
                                }
                            }

                        }
                        crate::tbc::MonsterMove_MonsterMoveType::FacingSpot {
                            duration,
                            position,
                            spline_flags,
                        } => {
                            writeln!(s, "                spline_flags = {};", SplineFlag::new(spline_flags.as_int()).as_test_case_value()).unwrap();
                            writeln!(s, "                duration = {};", duration).unwrap();
                            if let Some(if_statement) = &spline_flags.get_flying() {
                                match if_statement {
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Flying {
                                        points,
                                    } => {
                                        writeln!(s, "                amount_of_points = {};", points.len()).unwrap();
                                        writeln!(s, "                points = [").unwrap();
                                        for v in points.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            // Members
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();

                                            writeln!(s, "                    }},").unwrap();
                                        }
                                        writeln!(s, "                ];").unwrap();
                                    }
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Else {
                                        splines,
                                    } => {
                                        writeln!(s, "                splines = [").unwrap();
                                        for v in splines.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();
                                            writeln!(s, "                    }},").unwrap();
                                        }

                                        writeln!(s, "                ];").unwrap();
                                    }
                                }
                            }

                        }
                        crate::tbc::MonsterMove_MonsterMoveType::FacingTarget {
                            duration,
                            spline_flags,
                            target,
                        } => {
                            writeln!(s, "                spline_flags = {};", SplineFlag::new(spline_flags.as_int()).as_test_case_value()).unwrap();
                            writeln!(s, "                duration = {};", duration).unwrap();
                            if let Some(if_statement) = &spline_flags.get_flying() {
                                match if_statement {
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Flying {
                                        points,
                                    } => {
                                        writeln!(s, "                amount_of_points = {};", points.len()).unwrap();
                                        writeln!(s, "                points = [").unwrap();
                                        for v in points.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            // Members
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();

                                            writeln!(s, "                    }},").unwrap();
                                        }
                                        writeln!(s, "                ];").unwrap();
                                    }
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Else {
                                        splines,
                                    } => {
                                        writeln!(s, "                splines = [").unwrap();
                                        for v in splines.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();
                                            writeln!(s, "                    }},").unwrap();
                                        }

                                        writeln!(s, "                ];").unwrap();
                                    }
                                }
                            }

                        }
                        crate::tbc::MonsterMove_MonsterMoveType::FacingAngle {
                            angle,
                            duration,
                            spline_flags,
                        } => {
                            writeln!(s, "                spline_flags = {};", SplineFlag::new(spline_flags.as_int()).as_test_case_value()).unwrap();
                            writeln!(s, "                duration = {};", duration).unwrap();
                            if let Some(if_statement) = &spline_flags.get_flying() {
                                match if_statement {
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Flying {
                                        points,
                                    } => {
                                        writeln!(s, "                amount_of_points = {};", points.len()).unwrap();
                                        writeln!(s, "                points = [").unwrap();
                                        for v in points.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            // Members
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();

                                            writeln!(s, "                    }},").unwrap();
                                        }
                                        writeln!(s, "                ];").unwrap();
                                    }
                                    crate::tbc::MonsterMove_SplineFlag_Flying::Else {
                                        splines,
                                    } => {
                                        writeln!(s, "                splines = [").unwrap();
                                        for v in splines.as_slice() {
                                            writeln!(s, "                    {{").unwrap();
                                            writeln!(s, "                        x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                                            writeln!(s, "                        y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                                            writeln!(s, "                        z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();
                                            writeln!(s, "                    }},").unwrap();
                                        }

                                        writeln!(s, "                ];").unwrap();
                                    }
                                }
                            }

                        }
                        _ => {}
                    }


                    writeln!(s, "            }};").unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveFeatherFall {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveWaterWalk {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetRunSpeed {
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetRunBackSpeed {
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetSwimSpeed {
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetWalkSpeed {
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetSwimBackSpeed {
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetTurnRate {
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveTimeSkipped {
                    time_skipped,
                } => {
                    writeln!(s, "            time_skipped = {};", time_skipped).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartAscend {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStopAscend {
                    info,
                } => {
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetFlightSpeed {
                    info,
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveSetFlightBackSpeed {
                    info,
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetFlightSpeed {
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::SmsgSplineSetFlightBackSpeed {
                    speed,
                } => {
                    writeln!(s, "            speed = {};", if speed.to_string().contains('.') { speed.to_string() } else { format!("{}.0", speed) }).unwrap();
                }
                crate::tbc::CompressedMove_CompressedMoveOpcode::MsgMoveStartDescend {
                    info,
                } => {
                }
                _ => {}
            }


            writeln!(s, "        }},").unwrap();
        }
        writeln!(s, "    ];").unwrap();

        writeln!(s, "}} [").unwrap();

        let [a, b] = (u16::try_from(self.size() + 2).unwrap()).to_be_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* size */").unwrap();
        let [a, b] = 763_u16.to_le_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* opcode */").unwrap();
        let mut bytes: Vec<u8> = Vec::new();
        self.write_into_vec(&mut bytes).unwrap();
        let mut bytes = bytes.into_iter();

        crate::util::write_bytes(&mut s, &mut bytes, 4, "decompressed_size", "    ");
        /* Compressed bytes */
        while bytes.len() != 0 {
            crate::util::write_bytes(&mut s, &mut bytes, 8, "compressed_data", "    ");
        }



        writeln!(s, "] {{").unwrap();
        writeln!(s, "    versions = \"{}\";", std::env::var("WOWM_TEST_CASE_WORLD_VERSION").unwrap_or("2.4.3".to_string())).unwrap();
        writeln!(s, "}}\n").unwrap();

        Some(s)
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        w.write_all(&(self.size_uncompressed() as u32).to_le_bytes())?;

        let mut w = &mut flate2::write::ZlibEncoder::new(w, flate2::Compression::fast());

        // moves: CompressedMove[-]
        for i in self.moves.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(763, "SMSG_COMPRESSED_MOVES", body_size, a))
    }

}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_COMPRESSED_MOVES {
    #[cfg(feature = "sync")]
    fn write_unencrypted_server<W: Write>(&self, mut w: W) -> Result<(), std::io::Error> {
        let mut v = Vec::with_capacity(1024);
        let mut s = &mut v;
        crate::util::tbc_get_unencrypted_server(&mut s, Self::OPCODE as u16, 0)?;
        self.write_into_vec(&mut s)?;
        let size_len = 2;
        let size = v.len().saturating_sub(size_len);
        let s = size.to_le_bytes();
        v[0] = s[1];
        v[1] = s[0];
        w.write_all(&v)
    }

    #[cfg(all(feature = "sync", feature = "encryption"))]
    fn write_encrypted_server<W: Write>(
        &self,
        mut w: W,
        e: &mut wow_srp::tbc_header::EncrypterHalf,
    ) -> Result<(), std::io::Error> {
        let mut v = Vec::with_capacity(1024);
        let mut s = &mut v;
        crate::util::tbc_get_unencrypted_server(&mut s, Self::OPCODE as u16, 0)?;
        self.write_into_vec(&mut s)?;
        let size_len = 2;
        let size = v.len().saturating_sub(size_len) as u16;
        let header = e.encrypt_server_header(size, Self::OPCODE as u16);
        for (i, e) in header.iter().enumerate() {
            v[i] = *e;
        }
        w.write_all(&v)
    }

    #[cfg(feature = "tokio")]
    fn tokio_write_unencrypted_server<'s, 'async_trait, W>(
        &'s self,
        mut w: W,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), std::io::Error>> + Send + 'async_trait>>
    where
        W: 'async_trait + tokio::io::AsyncWriteExt + Unpin + Send,
        's: 'async_trait,
        Self: Sync + 'async_trait,
     {
        Box::pin(async move {
            let mut v = Vec::with_capacity(1024);
            let mut s = &mut v;
            crate::util::tbc_get_unencrypted_server(&mut s, Self::OPCODE as u16, 0)?;
            self.write_into_vec(&mut s)?;
            let size_len = 2;
            let size = v.len().saturating_sub(size_len);
            let s = size.to_le_bytes();
            v[0] = s[1];
            v[1] = s[0];
            w.write_all(&v).await
        })
    }

    #[cfg(all(feature = "tokio", feature = "encryption"))]
    fn tokio_write_encrypted_server<'s, 'e, 'async_trait, W>(
        &'s self,
        mut w: W,
        e: &'e mut wow_srp::tbc_header::EncrypterHalf,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), std::io::Error>> + Send + 'async_trait>>
    where
        W: 'async_trait + tokio::io::AsyncWriteExt + Unpin + Send,
        's: 'async_trait,
        'e: 'async_trait,
        Self: Sync + 'async_trait,
     {
        Box::pin(async move {
            let mut v = Vec::with_capacity(1024);
            let mut s = &mut v;
            crate::util::tbc_get_unencrypted_server(&mut s, Self::OPCODE as u16, 0)?;
            self.write_into_vec(&mut s)?;
            let size_len = 2;
            let size = v.len().saturating_sub(size_len) as u16;
            let header = e.encrypt_server_header(size, Self::OPCODE as u16);
            for (i, e) in header.iter().enumerate() {
                v[i] = *e;
            }
            w.write_all(&v).await
        })
    }

    #[cfg(feature = "async-std")]
    fn astd_write_unencrypted_server<'s, 'async_trait, W>(
        &'s self,
        mut w: W,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), std::io::Error>> + Send + 'async_trait>>
    where
        W: 'async_trait + async_std::io::WriteExt + Unpin + Send,
        's: 'async_trait,
        Self: Sync + 'async_trait,
     {
        Box::pin(async move {
            let mut v = Vec::with_capacity(1024);
            let mut s = &mut v;
            crate::util::tbc_get_unencrypted_server(&mut s, Self::OPCODE as u16, 0)?;
            self.write_into_vec(&mut s)?;
            let size_len = 2;
            let size = v.len().saturating_sub(size_len);
            let s = size.to_le_bytes();
            v[0] = s[1];
            v[1] = s[0];
            w.write_all(&v).await
        })
    }

    #[cfg(all(feature = "async-std", feature = "encryption"))]
    fn astd_write_encrypted_server<'s, 'e, 'async_trait, W>(
        &'s self,
        mut w: W,
        e: &'e mut wow_srp::tbc_header::EncrypterHalf,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), std::io::Error>> + Send + 'async_trait>>
    where
        W: 'async_trait + async_std::io::WriteExt + Unpin + Send,
        's: 'async_trait,
        'e: 'async_trait,
        Self: Sync + 'async_trait,
     {
        Box::pin(async move {
            let mut v = Vec::with_capacity(1024);
            let mut s = &mut v;
            crate::util::tbc_get_unencrypted_server(&mut s, Self::OPCODE as u16, 0)?;
            self.write_into_vec(&mut s)?;
            let size_len = 2;
            let size = v.len().saturating_sub(size_len) as u16;
            let header = e.encrypt_server_header(size, Self::OPCODE as u16);
            for (i, e) in header.iter().enumerate() {
                v[i] = *e;
            }
            w.write_all(&v).await
        })
    }

}

impl SMSG_COMPRESSED_MOVES {
    pub(crate) fn size(&self) -> usize {
        use crate::traits::Message;

        let mut v = Vec::new();
        self.write_into_vec(&mut v);
        v.len()
    }
}

impl SMSG_COMPRESSED_MOVES {
    pub(crate) fn size_uncompressed(&self) -> usize {
        self.moves.iter().fold(0, |acc, x| acc + x.size()) // moves: CompressedMove[-]
    }
}

