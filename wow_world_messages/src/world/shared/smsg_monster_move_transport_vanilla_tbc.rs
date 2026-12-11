use std::io::{Read, Write};

use crate::Guid;
use wow_world_base::shared::monster_move_type_vanilla_tbc_wrath::MonsterMoveType;
use wow_world_base::shared::spline_flag_vanilla_tbc::SplineFlag;
use wow_world_base::shared::vector3d_vanilla_tbc_wrath::Vector3d;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/smsg/smsg_monster_move_transport.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/smsg/smsg_monster_move_transport.wowm#L1):
/// ```text
/// smsg SMSG_MONSTER_MOVE_TRANSPORT = 0x02AE {
///     PackedGuid guid;
///     PackedGuid transport;
///     Vector3d spline_point;
///     u32 spline_id;
///     MonsterMoveType move_type;
///     if (move_type == FACING_TARGET) {
///         Guid target;
///     }
///     else if (move_type == FACING_ANGLE) {
///         f32 angle;
///     }
///     else if (move_type == FACING_SPOT) {
///         Vector3d position;
///     }
///     if (move_type != STOP) {
///         SplineFlag spline_flags;
///         u32 duration;
///         MonsterMoveSplines splines;
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct SMSG_MONSTER_MOVE_TRANSPORT {
    pub guid: Guid,
    pub transport: Guid,
    pub spline_point: Vector3d,
    pub spline_id: u32,
    pub move_type: SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType,
}

impl crate::private::Sealed for SMSG_MONSTER_MOVE_TRANSPORT {}
impl SMSG_MONSTER_MOVE_TRANSPORT {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(19..=65535).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        let mut move_type_if_target = Default::default();
        let mut move_type_if_angle = Default::default();
        let mut move_type_if_position = Default::default();
        let mut move_type_if_spline_flags = Default::default();
        let mut move_type_if_duration = Default::default();
        let mut move_type_if_splines = Default::default();

        // guid: PackedGuid
        let guid = crate::util::read_packed_guid(&mut r)?;

        // transport: PackedGuid
        let transport = crate::util::read_packed_guid(&mut r)?;

        // spline_point: Vector3d
        let spline_point = crate::util::vanilla_tbc_wrath_vector3d_read(&mut r)?;

        // spline_id: u32
        let spline_id = crate::util::read_u32_le(&mut r)?;

        // move_type: MonsterMoveType
        let move_type = crate::util::read_u8_le(&mut r)?.try_into()?;

        match move_type {
            MonsterMoveType::Normal => {
            }
            MonsterMoveType::Stop => {}
            MonsterMoveType::FacingSpot => {
                // position: Vector3d
                move_type_if_position = crate::util::vanilla_tbc_wrath_vector3d_read(&mut r)?;

            }
            MonsterMoveType::FacingTarget => {
                // target: Guid
                move_type_if_target = crate::util::read_guid(&mut r)?;

            }
            MonsterMoveType::FacingAngle => {
                // angle: f32
                move_type_if_angle = crate::util::read_f32_le(&mut r)?;

            }
        };

        match move_type {
            MonsterMoveType::Normal => {
                // spline_flags: SplineFlag
                move_type_if_spline_flags = SplineFlag::new(crate::util::read_u32_le(&mut r)?);

                // duration: u32
                move_type_if_duration = crate::util::read_u32_le(&mut r)?;

                // splines: MonsterMoveSplines
                move_type_if_splines = crate::util::read_monster_move_spline(&mut r)?;

            }
            MonsterMoveType::Stop => {}
            MonsterMoveType::FacingSpot => {
                // spline_flags: SplineFlag
                move_type_if_spline_flags = SplineFlag::new(crate::util::read_u32_le(&mut r)?);

                // duration: u32
                move_type_if_duration = crate::util::read_u32_le(&mut r)?;

                // splines: MonsterMoveSplines
                move_type_if_splines = crate::util::read_monster_move_spline(&mut r)?;

            }
            MonsterMoveType::FacingTarget => {
                // spline_flags: SplineFlag
                move_type_if_spline_flags = SplineFlag::new(crate::util::read_u32_le(&mut r)?);

                // duration: u32
                move_type_if_duration = crate::util::read_u32_le(&mut r)?;

                // splines: MonsterMoveSplines
                move_type_if_splines = crate::util::read_monster_move_spline(&mut r)?;

            }
            MonsterMoveType::FacingAngle => {
                // spline_flags: SplineFlag
                move_type_if_spline_flags = SplineFlag::new(crate::util::read_u32_le(&mut r)?);

                // duration: u32
                move_type_if_duration = crate::util::read_u32_le(&mut r)?;

                // splines: MonsterMoveSplines
                move_type_if_splines = crate::util::read_monster_move_spline(&mut r)?;

            }
        };

        let move_type_if = match move_type {
            MonsterMoveType::Normal => {
                SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::Normal {
                    duration: move_type_if_duration,
                    spline_flags: move_type_if_spline_flags,
                    splines: move_type_if_splines,
                }
            }
            MonsterMoveType::Stop => {
                SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::Stop {
                }
            }
            MonsterMoveType::FacingSpot => {
                SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingSpot {
                    duration: move_type_if_duration,
                    position: move_type_if_position,
                    spline_flags: move_type_if_spline_flags,
                    splines: move_type_if_splines,
                }
            }
            MonsterMoveType::FacingTarget => {
                SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingTarget {
                    duration: move_type_if_duration,
                    spline_flags: move_type_if_spline_flags,
                    splines: move_type_if_splines,
                    target: move_type_if_target,
                }
            }
            MonsterMoveType::FacingAngle => {
                SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingAngle {
                    angle: move_type_if_angle,
                    duration: move_type_if_duration,
                    spline_flags: move_type_if_spline_flags,
                    splines: move_type_if_splines,
                }
            }
        };

        Ok(Self {
            guid,
            transport,
            spline_point,
            spline_id,
            move_type: move_type_if,
        })
    }

}

impl crate::Message for SMSG_MONSTER_MOVE_TRANSPORT {
    const OPCODE: u32 = 0x02ae;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_MONSTER_MOVE_TRANSPORT"
    }

    #[cfg(feature = "print-testcase")]
    fn to_test_case_string(&self) -> Option<String> {
        use std::fmt::Write;
        use crate::traits::Message;

        let mut s = String::new();

        writeln!(s, "test SMSG_MONSTER_MOVE_TRANSPORT {{").unwrap();
        // Members
        writeln!(s, "    guid = {};", self.guid.guid()).unwrap();
        writeln!(s, "    transport = {};", self.transport.guid()).unwrap();
        // spline_point: Vector3d
        writeln!(s, "    spline_point = {{").unwrap();
        // Members
        writeln!(s, "        x = {};", if self.spline_point.x.to_string().contains('.') { self.spline_point.x.to_string() } else { format!("{}.0", self.spline_point.x) }).unwrap();
        writeln!(s, "        y = {};", if self.spline_point.y.to_string().contains('.') { self.spline_point.y.to_string() } else { format!("{}.0", self.spline_point.y) }).unwrap();
        writeln!(s, "        z = {};", if self.spline_point.z.to_string().contains('.') { self.spline_point.z.to_string() } else { format!("{}.0", self.spline_point.z) }).unwrap();

        writeln!(s, "    }};").unwrap();
        writeln!(s, "    spline_id = {};", self.spline_id).unwrap();
        writeln!(s, "    move_type = {};", MonsterMoveType::try_from(self.move_type.as_int()).unwrap().as_test_case_value()).unwrap();
        match &self.move_type {
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::Normal {
                duration,
                spline_flags,
                splines,
            } => {
            }
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingSpot {
                duration,
                position,
                spline_flags,
                splines,
            } => {
                // position: Vector3d
                writeln!(s, "    position = {{").unwrap();
                // Members
                writeln!(s, "        x = {};", if position.x.to_string().contains('.') { position.x.to_string() } else { format!("{}.0", position.x) }).unwrap();
                writeln!(s, "        y = {};", if position.y.to_string().contains('.') { position.y.to_string() } else { format!("{}.0", position.y) }).unwrap();
                writeln!(s, "        z = {};", if position.z.to_string().contains('.') { position.z.to_string() } else { format!("{}.0", position.z) }).unwrap();

                writeln!(s, "    }};").unwrap();
            }
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingTarget {
                duration,
                spline_flags,
                splines,
                target,
            } => {
                writeln!(s, "    target = {};", target.guid()).unwrap();
            }
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingAngle {
                angle,
                duration,
                spline_flags,
                splines,
            } => {
                writeln!(s, "    angle = {};", if angle.to_string().contains('.') { angle.to_string() } else { format!("{}.0", angle) }).unwrap();
            }
            _ => {}
        }

        match &self.move_type {
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::Normal {
                duration,
                spline_flags,
                splines,
            } => {
                writeln!(s, "    spline_flags = {};", spline_flags.as_test_case_value()).unwrap();
                writeln!(s, "    duration = {};", duration).unwrap();
                writeln!(s, "    splines = [").unwrap();
                for v in splines.as_slice() {
                    writeln!(s, "        {{").unwrap();
                    writeln!(s, "            x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                    writeln!(s, "            y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                    writeln!(s, "            z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();
                    writeln!(s, "        }},").unwrap();
                }

                writeln!(s, "    ];").unwrap();
            }
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingSpot {
                duration,
                position,
                spline_flags,
                splines,
            } => {
                writeln!(s, "    spline_flags = {};", spline_flags.as_test_case_value()).unwrap();
                writeln!(s, "    duration = {};", duration).unwrap();
                writeln!(s, "    splines = [").unwrap();
                for v in splines.as_slice() {
                    writeln!(s, "        {{").unwrap();
                    writeln!(s, "            x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                    writeln!(s, "            y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                    writeln!(s, "            z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();
                    writeln!(s, "        }},").unwrap();
                }

                writeln!(s, "    ];").unwrap();
            }
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingTarget {
                duration,
                spline_flags,
                splines,
                target,
            } => {
                writeln!(s, "    spline_flags = {};", spline_flags.as_test_case_value()).unwrap();
                writeln!(s, "    duration = {};", duration).unwrap();
                writeln!(s, "    splines = [").unwrap();
                for v in splines.as_slice() {
                    writeln!(s, "        {{").unwrap();
                    writeln!(s, "            x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                    writeln!(s, "            y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                    writeln!(s, "            z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();
                    writeln!(s, "        }},").unwrap();
                }

                writeln!(s, "    ];").unwrap();
            }
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingAngle {
                angle,
                duration,
                spline_flags,
                splines,
            } => {
                writeln!(s, "    spline_flags = {};", spline_flags.as_test_case_value()).unwrap();
                writeln!(s, "    duration = {};", duration).unwrap();
                writeln!(s, "    splines = [").unwrap();
                for v in splines.as_slice() {
                    writeln!(s, "        {{").unwrap();
                    writeln!(s, "            x = {};", if v.x.to_string().contains('.') { v.x.to_string() } else { format!("{}.0", v.x) }).unwrap();
                    writeln!(s, "            y = {};", if v.y.to_string().contains('.') { v.y.to_string() } else { format!("{}.0", v.y) }).unwrap();
                    writeln!(s, "            z = {};", if v.z.to_string().contains('.') { v.z.to_string() } else { format!("{}.0", v.z) }).unwrap();
                    writeln!(s, "        }},").unwrap();
                }

                writeln!(s, "    ];").unwrap();
            }
            _ => {}
        }


        writeln!(s, "}} [").unwrap();

        let [a, b] = (u16::try_from(self.size() + 2).unwrap()).to_be_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* size */").unwrap();
        let [a, b] = 686_u16.to_le_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* opcode */").unwrap();
        let mut bytes: Vec<u8> = Vec::new();
        self.write_into_vec(&mut bytes).unwrap();
        let mut bytes = bytes.into_iter();

        crate::util::write_bytes(&mut s, &mut bytes, crate::util::packed_guid_size(&self.guid), "guid", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, crate::util::packed_guid_size(&self.transport), "transport", "    ");
        writeln!(s, "    /* spline_point: Vector3d start */").unwrap();
        crate::util::write_bytes(&mut s, &mut bytes, 4, "x", "        ");
        crate::util::write_bytes(&mut s, &mut bytes, 4, "y", "        ");
        crate::util::write_bytes(&mut s, &mut bytes, 4, "z", "        ");
        writeln!(s, "    /* spline_point: Vector3d end */").unwrap();
        crate::util::write_bytes(&mut s, &mut bytes, 4, "spline_id", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, 1, "move_type", "    ");
        match &self.move_type {
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::Normal {
                duration,
                spline_flags,
                splines,
            } => {
            }
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingSpot {
                duration,
                position,
                spline_flags,
                splines,
            } => {
                writeln!(s, "    /* position: Vector3d start */").unwrap();
                crate::util::write_bytes(&mut s, &mut bytes, 4, "x", "        ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "y", "        ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "z", "        ");
                writeln!(s, "    /* position: Vector3d end */").unwrap();
            }
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingTarget {
                duration,
                spline_flags,
                splines,
                target,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "target", "    ");
            }
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingAngle {
                angle,
                duration,
                spline_flags,
                splines,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 4, "angle", "    ");
            }
            _ => {}
        }

        match &self.move_type {
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::Normal {
                duration,
                spline_flags,
                splines,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 4, "spline_flags", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "duration", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_length", "    ");
                if !splines.is_empty() {
                    writeln!(s, "    /* splines: MonsterMoveSplines start */").unwrap();
                    let mut v = splines.iter();
                    let _ = v.next().unwrap();
                    crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_x", "    ");
                    crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_y", "    ");
                    crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_z", "    ");
                    for v in v {
                        crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_packed", "    ");
                    }

                    writeln!(s, "    /* splines: MonsterMoveSplines end */").unwrap();
                }
            }
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingSpot {
                duration,
                position,
                spline_flags,
                splines,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 4, "spline_flags", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "duration", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_length", "    ");
                if !splines.is_empty() {
                    writeln!(s, "    /* splines: MonsterMoveSplines start */").unwrap();
                    let mut v = splines.iter();
                    let _ = v.next().unwrap();
                    crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_x", "    ");
                    crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_y", "    ");
                    crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_z", "    ");
                    for v in v {
                        crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_packed", "    ");
                    }

                    writeln!(s, "    /* splines: MonsterMoveSplines end */").unwrap();
                }
            }
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingTarget {
                duration,
                spline_flags,
                splines,
                target,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 4, "spline_flags", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "duration", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_length", "    ");
                if !splines.is_empty() {
                    writeln!(s, "    /* splines: MonsterMoveSplines start */").unwrap();
                    let mut v = splines.iter();
                    let _ = v.next().unwrap();
                    crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_x", "    ");
                    crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_y", "    ");
                    crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_z", "    ");
                    for v in v {
                        crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_packed", "    ");
                    }

                    writeln!(s, "    /* splines: MonsterMoveSplines end */").unwrap();
                }
            }
            crate::shared::smsg_monster_move_transport_vanilla_tbc::SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingAngle {
                angle,
                duration,
                spline_flags,
                splines,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 4, "spline_flags", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "duration", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_length", "    ");
                if !splines.is_empty() {
                    writeln!(s, "    /* splines: MonsterMoveSplines start */").unwrap();
                    let mut v = splines.iter();
                    let _ = v.next().unwrap();
                    crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_x", "    ");
                    crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_y", "    ");
                    crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_z", "    ");
                    for v in v {
                        crate::util::write_bytes(&mut s, &mut bytes, 4, "splines_packed", "    ");
                    }

                    writeln!(s, "    /* splines: MonsterMoveSplines end */").unwrap();
                }
            }
            _ => {}
        }



        writeln!(s, "] {{").unwrap();
        writeln!(s, "    versions = \"{}\";", std::env::var("WOWM_TEST_CASE_WORLD_VERSION").unwrap_or("1.12 2".to_string())).unwrap();
        writeln!(s, "}}\n").unwrap();

        Some(s)
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // guid: PackedGuid
        crate::util::write_packed_guid(&self.guid, &mut w)?;

        // transport: PackedGuid
        crate::util::write_packed_guid(&self.transport, &mut w)?;

        // spline_point: Vector3d
        crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(&self.spline_point, &mut w)?;

        // spline_id: u32
        w.write_all(&self.spline_id.to_le_bytes())?;

        // move_type: MonsterMoveType
        w.write_all(&(self.move_type.as_int().to_le_bytes()))?;

        match &self.move_type {
            SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::Normal {
                duration,
                spline_flags,
                splines,
            } => {
            }
            SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingSpot {
                duration,
                position,
                spline_flags,
                splines,
            } => {
                // position: Vector3d
                crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(&position, &mut w)?;

            }
            SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingTarget {
                duration,
                spline_flags,
                splines,
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingAngle {
                angle,
                duration,
                spline_flags,
                splines,
            } => {
                // angle: f32
                w.write_all(&angle.to_le_bytes())?;

            }
            _ => {}
        }

        match &self.move_type {
            SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::Normal {
                duration,
                spline_flags,
                splines,
            } => {
                // spline_flags: SplineFlag
                w.write_all(&(spline_flags.as_int().to_le_bytes()))?;

                // duration: u32
                w.write_all(&duration.to_le_bytes())?;

                // splines: MonsterMoveSplines
                crate::util::write_monster_move_spline(splines.as_slice(), &mut w)?;

            }
            SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingSpot {
                duration,
                position,
                spline_flags,
                splines,
            } => {
                // spline_flags: SplineFlag
                w.write_all(&(spline_flags.as_int().to_le_bytes()))?;

                // duration: u32
                w.write_all(&duration.to_le_bytes())?;

                // splines: MonsterMoveSplines
                crate::util::write_monster_move_spline(splines.as_slice(), &mut w)?;

            }
            SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingTarget {
                duration,
                spline_flags,
                splines,
                target,
            } => {
                // spline_flags: SplineFlag
                w.write_all(&(spline_flags.as_int().to_le_bytes()))?;

                // duration: u32
                w.write_all(&duration.to_le_bytes())?;

                // splines: MonsterMoveSplines
                crate::util::write_monster_move_spline(splines.as_slice(), &mut w)?;

            }
            SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType::FacingAngle {
                angle,
                duration,
                spline_flags,
                splines,
            } => {
                // spline_flags: SplineFlag
                w.write_all(&(spline_flags.as_int().to_le_bytes()))?;

                // duration: u32
                w.write_all(&duration.to_le_bytes())?;

                // splines: MonsterMoveSplines
                crate::util::write_monster_move_spline(splines.as_slice(), &mut w)?;

            }
            _ => {}
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(686, "SMSG_MONSTER_MOVE_TRANSPORT", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_MONSTER_MOVE_TRANSPORT {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_MONSTER_MOVE_TRANSPORT {}

impl SMSG_MONSTER_MOVE_TRANSPORT {
    pub(crate) fn size(&self) -> usize {
        crate::util::packed_guid_size(&self.guid) // guid: PackedGuid
        + crate::util::packed_guid_size(&self.transport) // transport: PackedGuid
        + 12 // spline_point: Vector3d
        + 4 // spline_id: u32
        + self.move_type.size() // move_type: SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType {
    Normal {
        duration: u32,
        spline_flags: SplineFlag,
        splines: Vec<Vector3d>,
    },
    Stop,
    FacingSpot {
        duration: u32,
        position: Vector3d,
        spline_flags: SplineFlag,
        splines: Vec<Vector3d>,
    },
    FacingTarget {
        duration: u32,
        spline_flags: SplineFlag,
        splines: Vec<Vector3d>,
        target: Guid,
    },
    FacingAngle {
        angle: f32,
        duration: u32,
        spline_flags: SplineFlag,
        splines: Vec<Vector3d>,
    },
}

impl Default for SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType {
    fn default() -> Self {
        // First enumerator without any fields
        Self::Stop
    }
}

impl SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType {
    pub(crate) const fn as_int(&self) -> u8 {
        match self {
            Self::Normal { .. } => 0,
            Self::Stop => 1,
            Self::FacingSpot { .. } => 2,
            Self::FacingTarget { .. } => 3,
            Self::FacingAngle { .. } => 4,
        }
    }

}

impl std::fmt::Display for SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Normal{ .. } => f.write_str("Normal"),
            Self::Stop => f.write_str("Stop"),
            Self::FacingSpot{ .. } => f.write_str("FacingSpot"),
            Self::FacingTarget{ .. } => f.write_str("FacingTarget"),
            Self::FacingAngle{ .. } => f.write_str("FacingAngle"),
        }
    }
}

impl SMSG_MONSTER_MOVE_TRANSPORT_MonsterMoveType {
    pub(crate) fn size(&self) -> usize {
        match self {
            Self::Normal {
                splines,
                ..
            } => {
                1
                + 4 // duration: u32
                + 4 // spline_flags: SplineFlag
                + crate::util::monster_move_spline_size(splines.as_slice()) // splines: MonsterMoveSplines
            }
            Self::FacingSpot {
                splines,
                ..
            } => {
                1
                + 4 // duration: u32
                + 12 // position: Vector3d
                + 4 // spline_flags: SplineFlag
                + crate::util::monster_move_spline_size(splines.as_slice()) // splines: MonsterMoveSplines
            }
            Self::FacingTarget {
                splines,
                ..
            } => {
                1
                + 4 // duration: u32
                + 4 // spline_flags: SplineFlag
                + crate::util::monster_move_spline_size(splines.as_slice()) // splines: MonsterMoveSplines
                + 8 // target: Guid
            }
            Self::FacingAngle {
                splines,
                ..
            } => {
                1
                + 4 // angle: f32
                + 4 // duration: u32
                + 4 // spline_flags: SplineFlag
                + crate::util::monster_move_spline_size(splines.as_slice()) // splines: MonsterMoveSplines
            }
            _ => 1,
        }
    }
}

