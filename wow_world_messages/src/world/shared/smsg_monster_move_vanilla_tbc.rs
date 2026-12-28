use std::io::{Read, Write};

use crate::Guid;
use wow_world_base::shared::monster_move_type_vanilla_tbc_wrath::MonsterMoveType;
use wow_world_base::shared::spline_flag_vanilla_tbc::SplineFlag;
use wow_world_base::shared::vector3d_vanilla_tbc_wrath::Vector3d;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm:11`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm#L11):
/// ```text
/// smsg SMSG_MONSTER_MOVE = 0x00DD {
///     PackedGuid guid;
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
///         if (spline_flags & FLYING) {
///             u32 amount_of_points;
///             Vector3d[amount_of_points] points;
///         }
///         else {
///             MonsterMoveSplines splines;
///         }
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct SMSG_MONSTER_MOVE {
    pub guid: Guid,
    pub spline_point: Vector3d,
    pub spline_id: u32,
    pub move_type: SMSG_MONSTER_MOVE_MonsterMoveType,
}

impl crate::private::Sealed for SMSG_MONSTER_MOVE {}
impl SMSG_MONSTER_MOVE {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(18..=65535).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        let mut move_type_if_target = Default::default();
        let mut move_type_if_angle = Default::default();
        let mut move_type_if_position = Default::default();
        let mut move_type_if_spline_flags = Default::default();
        let mut move_type_if_duration = Default::default();

        // guid: PackedGuid
        let guid = crate::util::read_packed_guid(&mut r)?;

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
                let spline_flags = SplineFlag::new(crate::util::read_u32_le(&mut r)?);

                // duration: u32
                move_type_if_duration = crate::util::read_u32_le(&mut r)?;

                let spline_flags_flying = if spline_flags.is_flying() {
                    // amount_of_points: u32
                    let amount_of_points = crate::util::read_u32_le(&mut r)?;

                    // points: Vector3d[amount_of_points]
                    let points = {
                        let mut points = Vec::with_capacity(amount_of_points as usize);

                        let allocation_size = u64::from(amount_of_points) * 12;
                        if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                            return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
                        }

                        for _ in 0..amount_of_points {
                            points.push(crate::util::vanilla_tbc_wrath_vector3d_read(&mut r)?);
                        }
                        points
                    };

                    Some(SMSG_MONSTER_MOVE_SplineFlag_Flying::Flying {
                        points,
                    })
                }
                else {
                    // splines: MonsterMoveSplines
                    let splines = crate::util::read_monster_move_spline(&mut r)?;

                    Some(SMSG_MONSTER_MOVE_SplineFlag_Flying::Else {
                        splines,
                    })
                };

                let spline_flags = SMSG_MONSTER_MOVE_SplineFlag {
                    inner: spline_flags.as_int(),
                    flying: spline_flags_flying,
                };

                move_type_if_spline_flags = spline_flags;
            }
            MonsterMoveType::Stop => {}
            MonsterMoveType::FacingSpot => {
                // spline_flags: SplineFlag
                let spline_flags = SplineFlag::new(crate::util::read_u32_le(&mut r)?);

                // duration: u32
                move_type_if_duration = crate::util::read_u32_le(&mut r)?;

                let spline_flags_flying = if spline_flags.is_flying() {
                    // amount_of_points: u32
                    let amount_of_points = crate::util::read_u32_le(&mut r)?;

                    // points: Vector3d[amount_of_points]
                    let points = {
                        let mut points = Vec::with_capacity(amount_of_points as usize);

                        let allocation_size = u64::from(amount_of_points) * 12;
                        if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                            return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
                        }

                        for _ in 0..amount_of_points {
                            points.push(crate::util::vanilla_tbc_wrath_vector3d_read(&mut r)?);
                        }
                        points
                    };

                    Some(SMSG_MONSTER_MOVE_SplineFlag_Flying::Flying {
                        points,
                    })
                }
                else {
                    // splines: MonsterMoveSplines
                    let splines = crate::util::read_monster_move_spline(&mut r)?;

                    Some(SMSG_MONSTER_MOVE_SplineFlag_Flying::Else {
                        splines,
                    })
                };

                let spline_flags = SMSG_MONSTER_MOVE_SplineFlag {
                    inner: spline_flags.as_int(),
                    flying: spline_flags_flying,
                };

                move_type_if_spline_flags = spline_flags;
            }
            MonsterMoveType::FacingTarget => {
                // spline_flags: SplineFlag
                let spline_flags = SplineFlag::new(crate::util::read_u32_le(&mut r)?);

                // duration: u32
                move_type_if_duration = crate::util::read_u32_le(&mut r)?;

                let spline_flags_flying = if spline_flags.is_flying() {
                    // amount_of_points: u32
                    let amount_of_points = crate::util::read_u32_le(&mut r)?;

                    // points: Vector3d[amount_of_points]
                    let points = {
                        let mut points = Vec::with_capacity(amount_of_points as usize);

                        let allocation_size = u64::from(amount_of_points) * 12;
                        if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                            return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
                        }

                        for _ in 0..amount_of_points {
                            points.push(crate::util::vanilla_tbc_wrath_vector3d_read(&mut r)?);
                        }
                        points
                    };

                    Some(SMSG_MONSTER_MOVE_SplineFlag_Flying::Flying {
                        points,
                    })
                }
                else {
                    // splines: MonsterMoveSplines
                    let splines = crate::util::read_monster_move_spline(&mut r)?;

                    Some(SMSG_MONSTER_MOVE_SplineFlag_Flying::Else {
                        splines,
                    })
                };

                let spline_flags = SMSG_MONSTER_MOVE_SplineFlag {
                    inner: spline_flags.as_int(),
                    flying: spline_flags_flying,
                };

                move_type_if_spline_flags = spline_flags;
            }
            MonsterMoveType::FacingAngle => {
                // spline_flags: SplineFlag
                let spline_flags = SplineFlag::new(crate::util::read_u32_le(&mut r)?);

                // duration: u32
                move_type_if_duration = crate::util::read_u32_le(&mut r)?;

                let spline_flags_flying = if spline_flags.is_flying() {
                    // amount_of_points: u32
                    let amount_of_points = crate::util::read_u32_le(&mut r)?;

                    // points: Vector3d[amount_of_points]
                    let points = {
                        let mut points = Vec::with_capacity(amount_of_points as usize);

                        let allocation_size = u64::from(amount_of_points) * 12;
                        if allocation_size > crate::errors::MAX_ALLOCATION_SIZE {
                            return Err(crate::errors::ParseErrorKind::AllocationTooLargeError(allocation_size));
                        }

                        for _ in 0..amount_of_points {
                            points.push(crate::util::vanilla_tbc_wrath_vector3d_read(&mut r)?);
                        }
                        points
                    };

                    Some(SMSG_MONSTER_MOVE_SplineFlag_Flying::Flying {
                        points,
                    })
                }
                else {
                    // splines: MonsterMoveSplines
                    let splines = crate::util::read_monster_move_spline(&mut r)?;

                    Some(SMSG_MONSTER_MOVE_SplineFlag_Flying::Else {
                        splines,
                    })
                };

                let spline_flags = SMSG_MONSTER_MOVE_SplineFlag {
                    inner: spline_flags.as_int(),
                    flying: spline_flags_flying,
                };

                move_type_if_spline_flags = spline_flags;
            }
        };

        let move_type_if = match move_type {
            MonsterMoveType::Normal => {
                SMSG_MONSTER_MOVE_MonsterMoveType::Normal {
                    duration: move_type_if_duration,
                    spline_flags: move_type_if_spline_flags,
                }
            }
            MonsterMoveType::Stop => {
                SMSG_MONSTER_MOVE_MonsterMoveType::Stop {
                }
            }
            MonsterMoveType::FacingSpot => {
                SMSG_MONSTER_MOVE_MonsterMoveType::FacingSpot {
                    duration: move_type_if_duration,
                    position: move_type_if_position,
                    spline_flags: move_type_if_spline_flags,
                }
            }
            MonsterMoveType::FacingTarget => {
                SMSG_MONSTER_MOVE_MonsterMoveType::FacingTarget {
                    duration: move_type_if_duration,
                    spline_flags: move_type_if_spline_flags,
                    target: move_type_if_target,
                }
            }
            MonsterMoveType::FacingAngle => {
                SMSG_MONSTER_MOVE_MonsterMoveType::FacingAngle {
                    angle: move_type_if_angle,
                    duration: move_type_if_duration,
                    spline_flags: move_type_if_spline_flags,
                }
            }
        };

        Ok(Self {
            guid,
            spline_point,
            spline_id,
            move_type: move_type_if,
        })
    }

}

impl crate::Message for SMSG_MONSTER_MOVE {
    const OPCODE: u32 = 0x00dd;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_MONSTER_MOVE"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // guid: PackedGuid
        crate::util::write_packed_guid(&self.guid, &mut w)?;

        // spline_point: Vector3d
        crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(&self.spline_point, &mut w)?;

        // spline_id: u32
        w.write_all(&self.spline_id.to_le_bytes())?;

        // move_type: MonsterMoveType
        w.write_all(&(self.move_type.as_int().to_le_bytes()))?;

        match &self.move_type {
            SMSG_MONSTER_MOVE_MonsterMoveType::Normal {
                duration,
                spline_flags,
            } => {
            }
            SMSG_MONSTER_MOVE_MonsterMoveType::FacingSpot {
                duration,
                position,
                spline_flags,
            } => {
                // position: Vector3d
                crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(&position, &mut w)?;

            }
            SMSG_MONSTER_MOVE_MonsterMoveType::FacingTarget {
                duration,
                spline_flags,
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            SMSG_MONSTER_MOVE_MonsterMoveType::FacingAngle {
                angle,
                duration,
                spline_flags,
            } => {
                // angle: f32
                w.write_all(&angle.to_le_bytes())?;

            }
            _ => {}
        }

        match &self.move_type {
            SMSG_MONSTER_MOVE_MonsterMoveType::Normal {
                duration,
                spline_flags,
            } => {
                // spline_flags: SplineFlag
                w.write_all(&(spline_flags.as_int().to_le_bytes()))?;

                // duration: u32
                w.write_all(&duration.to_le_bytes())?;

                if let Some(if_statement) = &spline_flags.flying {
                    match if_statement {
                        SMSG_MONSTER_MOVE_SplineFlag_Flying::Flying {
                            points,
                        } => {
                            // amount_of_points: u32
                            w.write_all(&(points.len() as u32).to_le_bytes())?;

                            // points: Vector3d[amount_of_points]
                            for i in points.iter() {
                                crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(i, &mut w)?;
                            }

                        }
                        SMSG_MONSTER_MOVE_SplineFlag_Flying::Else {
                            splines,
                        } => {
                            // splines: MonsterMoveSplines
                            crate::util::write_monster_move_spline(splines.as_slice(), &mut w)?;

                        }
                    }
                }

            }
            SMSG_MONSTER_MOVE_MonsterMoveType::FacingSpot {
                duration,
                position,
                spline_flags,
            } => {
                // spline_flags: SplineFlag
                w.write_all(&(spline_flags.as_int().to_le_bytes()))?;

                // duration: u32
                w.write_all(&duration.to_le_bytes())?;

                if let Some(if_statement) = &spline_flags.flying {
                    match if_statement {
                        SMSG_MONSTER_MOVE_SplineFlag_Flying::Flying {
                            points,
                        } => {
                            // amount_of_points: u32
                            w.write_all(&(points.len() as u32).to_le_bytes())?;

                            // points: Vector3d[amount_of_points]
                            for i in points.iter() {
                                crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(i, &mut w)?;
                            }

                        }
                        SMSG_MONSTER_MOVE_SplineFlag_Flying::Else {
                            splines,
                        } => {
                            // splines: MonsterMoveSplines
                            crate::util::write_monster_move_spline(splines.as_slice(), &mut w)?;

                        }
                    }
                }

            }
            SMSG_MONSTER_MOVE_MonsterMoveType::FacingTarget {
                duration,
                spline_flags,
                target,
            } => {
                // spline_flags: SplineFlag
                w.write_all(&(spline_flags.as_int().to_le_bytes()))?;

                // duration: u32
                w.write_all(&duration.to_le_bytes())?;

                if let Some(if_statement) = &spline_flags.flying {
                    match if_statement {
                        SMSG_MONSTER_MOVE_SplineFlag_Flying::Flying {
                            points,
                        } => {
                            // amount_of_points: u32
                            w.write_all(&(points.len() as u32).to_le_bytes())?;

                            // points: Vector3d[amount_of_points]
                            for i in points.iter() {
                                crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(i, &mut w)?;
                            }

                        }
                        SMSG_MONSTER_MOVE_SplineFlag_Flying::Else {
                            splines,
                        } => {
                            // splines: MonsterMoveSplines
                            crate::util::write_monster_move_spline(splines.as_slice(), &mut w)?;

                        }
                    }
                }

            }
            SMSG_MONSTER_MOVE_MonsterMoveType::FacingAngle {
                angle,
                duration,
                spline_flags,
            } => {
                // spline_flags: SplineFlag
                w.write_all(&(spline_flags.as_int().to_le_bytes()))?;

                // duration: u32
                w.write_all(&duration.to_le_bytes())?;

                if let Some(if_statement) = &spline_flags.flying {
                    match if_statement {
                        SMSG_MONSTER_MOVE_SplineFlag_Flying::Flying {
                            points,
                        } => {
                            // amount_of_points: u32
                            w.write_all(&(points.len() as u32).to_le_bytes())?;

                            // points: Vector3d[amount_of_points]
                            for i in points.iter() {
                                crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(i, &mut w)?;
                            }

                        }
                        SMSG_MONSTER_MOVE_SplineFlag_Flying::Else {
                            splines,
                        } => {
                            // splines: MonsterMoveSplines
                            crate::util::write_monster_move_spline(splines.as_slice(), &mut w)?;

                        }
                    }
                }

            }
            _ => {}
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(221, "SMSG_MONSTER_MOVE", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for SMSG_MONSTER_MOVE {}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_MONSTER_MOVE {}

impl SMSG_MONSTER_MOVE {
    pub(crate) fn size(&self) -> usize {
        crate::util::packed_guid_size(&self.guid) // guid: PackedGuid
        + 12 // spline_point: Vector3d
        + 4 // spline_id: u32
        + self.move_type.size() // move_type: SMSG_MONSTER_MOVE_MonsterMoveType
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum SMSG_MONSTER_MOVE_SplineFlag_Flying {
    Flying {
        points: Vec<Vector3d>,
    },
    Else {
        splines: Vec<Vector3d>,
    },
}

impl SMSG_MONSTER_MOVE_SplineFlag_Flying {
    pub(crate) const fn as_int(&self) -> u32 {
        match self {
            Self::Flying { .. } => 512,
            Self::Else { .. } => 0,
        }
    }

}

impl std::fmt::Display for SMSG_MONSTER_MOVE_SplineFlag_Flying {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Flying{ .. } => f.write_str("Flying"),
            Self::Else{ .. } => f.write_str("Else"),
        }
    }
}

impl SMSG_MONSTER_MOVE_SplineFlag_Flying {
    pub(crate) fn size(&self) -> usize {
        match self {
            Self::Flying {
                points,
            } => {
                // Not an actual enum sent over the wire
                4 // amount_of_points: u32
                + points.len() * 12 // points: Vector3d[amount_of_points]
            }
            Self::Else {
                splines,
            } => {
                // Not an actual enum sent over the wire
                crate::util::monster_move_spline_size(splines.as_slice()) // splines: MonsterMoveSplines
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct SMSG_MONSTER_MOVE_SplineFlag {
    inner: u32,
    flying: Option<SMSG_MONSTER_MOVE_SplineFlag_Flying>,
}

impl SMSG_MONSTER_MOVE_SplineFlag {
    pub const fn new(inner: u32, flying: Option<SMSG_MONSTER_MOVE_SplineFlag_Flying>,) -> Self {
        Self {
            inner,
            flying, 
        }
    }

    pub const fn empty() -> Self {
        Self {
            inner: 0,
            flying: None,
        }
    }

    pub const fn is_empty(&self) -> bool {
        self.inner == 0
        && self.flying.is_none()
    }

    pub const fn new_done() -> Self {
        Self {
            inner: SplineFlag::DONE,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_done(mut self) -> Self {
        self.inner |= SplineFlag::DONE;
        self
    }

    pub const fn get_done(&self) -> bool {
        (self.inner & SplineFlag::DONE) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_done(mut self) -> Self {
        self.inner &= SplineFlag::DONE.reverse_bits();
        self
    }

    pub const fn new_falling() -> Self {
        Self {
            inner: SplineFlag::FALLING,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_falling(mut self) -> Self {
        self.inner |= SplineFlag::FALLING;
        self
    }

    pub const fn get_falling(&self) -> bool {
        (self.inner & SplineFlag::FALLING) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_falling(mut self) -> Self {
        self.inner &= SplineFlag::FALLING.reverse_bits();
        self
    }

    pub const fn new_unknown3() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN3,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown3(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN3;
        self
    }

    pub const fn get_unknown3(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN3) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown3(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN3.reverse_bits();
        self
    }

    pub const fn new_unknown4() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN4,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown4(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN4;
        self
    }

    pub const fn get_unknown4(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN4) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown4(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN4.reverse_bits();
        self
    }

    pub const fn new_unknown5() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN5,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown5(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN5;
        self
    }

    pub const fn get_unknown5(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN5) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown5(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN5.reverse_bits();
        self
    }

    pub const fn new_unknown6() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN6,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown6(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN6;
        self
    }

    pub const fn get_unknown6(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN6) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown6(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN6.reverse_bits();
        self
    }

    pub const fn new_unknown7() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN7,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown7(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN7;
        self
    }

    pub const fn get_unknown7(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN7) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown7(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN7.reverse_bits();
        self
    }

    pub const fn new_unknown8() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN8,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown8(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN8;
        self
    }

    pub const fn get_unknown8(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN8) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown8(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN8.reverse_bits();
        self
    }

    pub const fn new_run_mode() -> Self {
        Self {
            inner: SplineFlag::RUN_MODE,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_run_mode(mut self) -> Self {
        self.inner |= SplineFlag::RUN_MODE;
        self
    }

    pub const fn get_run_mode(&self) -> bool {
        (self.inner & SplineFlag::RUN_MODE) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_run_mode(mut self) -> Self {
        self.inner &= SplineFlag::RUN_MODE.reverse_bits();
        self
    }

    pub const fn new_flying(flying: SMSG_MONSTER_MOVE_SplineFlag_Flying) -> Self {
        Self {
            inner: flying.as_int(),
            flying: Some(flying),
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_flying(mut self, flying: SMSG_MONSTER_MOVE_SplineFlag_Flying) -> Self {
        self.inner |= flying.as_int();
        self.flying = Some(flying);
        self
    }

    pub const fn get_flying(&self) -> Option<&SMSG_MONSTER_MOVE_SplineFlag_Flying> {
        self.flying.as_ref()
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_flying(mut self) -> Self {
        self.inner &= SplineFlag::FLYING.reverse_bits();
        self.flying = None;
        self
    }

    pub const fn new_no_spline() -> Self {
        Self {
            inner: SplineFlag::NO_SPLINE,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_no_spline(mut self) -> Self {
        self.inner |= SplineFlag::NO_SPLINE;
        self
    }

    pub const fn get_no_spline(&self) -> bool {
        (self.inner & SplineFlag::NO_SPLINE) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_no_spline(mut self) -> Self {
        self.inner &= SplineFlag::NO_SPLINE.reverse_bits();
        self
    }

    pub const fn new_unknown12() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN12,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown12(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN12;
        self
    }

    pub const fn get_unknown12(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN12) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown12(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN12.reverse_bits();
        self
    }

    pub const fn new_unknown13() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN13,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown13(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN13;
        self
    }

    pub const fn get_unknown13(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN13) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown13(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN13.reverse_bits();
        self
    }

    pub const fn new_unknown14() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN14,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown14(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN14;
        self
    }

    pub const fn get_unknown14(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN14) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown14(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN14.reverse_bits();
        self
    }

    pub const fn new_unknown15() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN15,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown15(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN15;
        self
    }

    pub const fn get_unknown15(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN15) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown15(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN15.reverse_bits();
        self
    }

    pub const fn new_unknown16() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN16,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown16(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN16;
        self
    }

    pub const fn get_unknown16(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN16) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown16(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN16.reverse_bits();
        self
    }

    pub const fn new_final_point() -> Self {
        Self {
            inner: SplineFlag::FINAL_POINT,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_final_point(mut self) -> Self {
        self.inner |= SplineFlag::FINAL_POINT;
        self
    }

    pub const fn get_final_point(&self) -> bool {
        (self.inner & SplineFlag::FINAL_POINT) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_final_point(mut self) -> Self {
        self.inner &= SplineFlag::FINAL_POINT.reverse_bits();
        self
    }

    pub const fn new_final_target() -> Self {
        Self {
            inner: SplineFlag::FINAL_TARGET,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_final_target(mut self) -> Self {
        self.inner |= SplineFlag::FINAL_TARGET;
        self
    }

    pub const fn get_final_target(&self) -> bool {
        (self.inner & SplineFlag::FINAL_TARGET) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_final_target(mut self) -> Self {
        self.inner &= SplineFlag::FINAL_TARGET.reverse_bits();
        self
    }

    pub const fn new_final_angle() -> Self {
        Self {
            inner: SplineFlag::FINAL_ANGLE,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_final_angle(mut self) -> Self {
        self.inner |= SplineFlag::FINAL_ANGLE;
        self
    }

    pub const fn get_final_angle(&self) -> bool {
        (self.inner & SplineFlag::FINAL_ANGLE) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_final_angle(mut self) -> Self {
        self.inner &= SplineFlag::FINAL_ANGLE.reverse_bits();
        self
    }

    pub const fn new_unknown19() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN19,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown19(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN19;
        self
    }

    pub const fn get_unknown19(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN19) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown19(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN19.reverse_bits();
        self
    }

    pub const fn new_cyclic() -> Self {
        Self {
            inner: SplineFlag::CYCLIC,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_cyclic(mut self) -> Self {
        self.inner |= SplineFlag::CYCLIC;
        self
    }

    pub const fn get_cyclic(&self) -> bool {
        (self.inner & SplineFlag::CYCLIC) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_cyclic(mut self) -> Self {
        self.inner &= SplineFlag::CYCLIC.reverse_bits();
        self
    }

    pub const fn new_enter_cycle() -> Self {
        Self {
            inner: SplineFlag::ENTER_CYCLE,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_enter_cycle(mut self) -> Self {
        self.inner |= SplineFlag::ENTER_CYCLE;
        self
    }

    pub const fn get_enter_cycle(&self) -> bool {
        (self.inner & SplineFlag::ENTER_CYCLE) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_enter_cycle(mut self) -> Self {
        self.inner &= SplineFlag::ENTER_CYCLE.reverse_bits();
        self
    }

    pub const fn new_frozen() -> Self {
        Self {
            inner: SplineFlag::FROZEN,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_frozen(mut self) -> Self {
        self.inner |= SplineFlag::FROZEN;
        self
    }

    pub const fn get_frozen(&self) -> bool {
        (self.inner & SplineFlag::FROZEN) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_frozen(mut self) -> Self {
        self.inner &= SplineFlag::FROZEN.reverse_bits();
        self
    }

    pub const fn new_unknown23() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN23,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown23(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN23;
        self
    }

    pub const fn get_unknown23(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN23) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown23(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN23.reverse_bits();
        self
    }

    pub const fn new_unknown24() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN24,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown24(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN24;
        self
    }

    pub const fn get_unknown24(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN24) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown24(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN24.reverse_bits();
        self
    }

    pub const fn new_unknown25() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN25,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown25(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN25;
        self
    }

    pub const fn get_unknown25(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN25) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown25(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN25.reverse_bits();
        self
    }

    pub const fn new_unknown26() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN26,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown26(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN26;
        self
    }

    pub const fn get_unknown26(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN26) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown26(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN26.reverse_bits();
        self
    }

    pub const fn new_unknown27() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN27,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown27(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN27;
        self
    }

    pub const fn get_unknown27(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN27) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown27(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN27.reverse_bits();
        self
    }

    pub const fn new_unknown28() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN28,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown28(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN28;
        self
    }

    pub const fn get_unknown28(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN28) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown28(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN28.reverse_bits();
        self
    }

    pub const fn new_unknown29() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN29,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown29(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN29;
        self
    }

    pub const fn get_unknown29(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN29) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown29(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN29.reverse_bits();
        self
    }

    pub const fn new_unknown30() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN30,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown30(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN30;
        self
    }

    pub const fn get_unknown30(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN30) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown30(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN30.reverse_bits();
        self
    }

    pub const fn new_unknown31() -> Self {
        Self {
            inner: SplineFlag::UNKNOWN31,
            flying: None,
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_unknown31(mut self) -> Self {
        self.inner |= SplineFlag::UNKNOWN31;
        self
    }

    pub const fn get_unknown31(&self) -> bool {
        (self.inner & SplineFlag::UNKNOWN31) != 0
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn clear_unknown31(mut self) -> Self {
        self.inner &= SplineFlag::UNKNOWN31.reverse_bits();
        self
    }

    pub(crate) const fn as_int(&self) -> u32 {
        self.inner
    }

}
impl SMSG_MONSTER_MOVE_SplineFlag {
    pub(crate) fn size(&self) -> usize {
        4 // inner
        + {
            if let Some(s) = &self.flying {
                s.size()
            } else {
                0
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum SMSG_MONSTER_MOVE_MonsterMoveType {
    Normal {
        duration: u32,
        spline_flags: SMSG_MONSTER_MOVE_SplineFlag,
    },
    Stop,
    FacingSpot {
        duration: u32,
        position: Vector3d,
        spline_flags: SMSG_MONSTER_MOVE_SplineFlag,
    },
    FacingTarget {
        duration: u32,
        spline_flags: SMSG_MONSTER_MOVE_SplineFlag,
        target: Guid,
    },
    FacingAngle {
        angle: f32,
        duration: u32,
        spline_flags: SMSG_MONSTER_MOVE_SplineFlag,
    },
}

impl Default for SMSG_MONSTER_MOVE_MonsterMoveType {
    fn default() -> Self {
        // First enumerator without any fields
        Self::Stop
    }
}

impl SMSG_MONSTER_MOVE_MonsterMoveType {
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

impl std::fmt::Display for SMSG_MONSTER_MOVE_MonsterMoveType {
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

impl SMSG_MONSTER_MOVE_MonsterMoveType {
    pub(crate) fn size(&self) -> usize {
        match self {
            Self::Normal {
                spline_flags,
                ..
            } => {
                1
                + 4 // duration: u32
                + spline_flags.size() // spline_flags: SMSG_MONSTER_MOVE_SplineFlag
            }
            Self::FacingSpot {
                spline_flags,
                ..
            } => {
                1
                + 4 // duration: u32
                + 12 // position: Vector3d
                + spline_flags.size() // spline_flags: SMSG_MONSTER_MOVE_SplineFlag
            }
            Self::FacingTarget {
                spline_flags,
                ..
            } => {
                1
                + 4 // duration: u32
                + spline_flags.size() // spline_flags: SMSG_MONSTER_MOVE_SplineFlag
                + 8 // target: Guid
            }
            Self::FacingAngle {
                spline_flags,
                ..
            } => {
                1
                + 4 // angle: f32
                + 4 // duration: u32
                + spline_flags.size() // spline_flags: SMSG_MONSTER_MOVE_SplineFlag
            }
            _ => 1,
        }
    }
}

#[cfg(all(feature = "vanilla", test))]
mod test_vanilla {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::vanilla::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::vanilla::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 69] = [ 0x00, 0x43, 0xDD, 0x00, 0xDF, 0x86, 0x39, 0x01, 0xFC,
         0x2B, 0x30, 0xF1, 0x48, 0x1A, 0x0C, 0xC6, 0x71, 0x3D, 0x4B, 0xC3, 0x9D,
         0xF8, 0x96, 0x42, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0xB1, 0x34, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0xD7, 0xD0, 0x0B, 0xC6,
         0x66, 0xA6, 0x57, 0xC3, 0x04, 0x52, 0x9E, 0x42, 0x2F, 0x00, 0x3F, 0x02,
         0x14, 0x90, 0xFF, 0x00, 0x0E, 0xB8, 0x7F, 0x00, 0x07, 0xD8, 0x3F, 0x00, ];

    pub(crate) fn expected0() -> SMSG_MONSTER_MOVE {
        SMSG_MONSTER_MOVE {
            guid: Guid::new(0xF130002BFC013986),
            spline_point: Vector3d {
                x: -8966.57_f32,
                y: -203.24_f32,
                z: 75.48557_f32,
            },
            spline_id: 0x1,
            move_type: SMSG_MONSTER_MOVE_MonsterMoveType::Normal {
                duration: 0x34B1,
                spline_flags: SMSG_MONSTER_MOVE_SplineFlag::empty()
                    .set_flying(SMSG_MONSTER_MOVE_SplineFlag_Flying::Else {
                        splines: vec![
                            Vector3d {
                                x: -8948.21,
                                y: -215.65,
                                z: 79.16019,
                            },
                            Vector3d {
                                x: 11.75,
                                y: -8.0,
                                z: 2.0,
                            },
                            Vector3d {
                                x: 5.0,
                                y: -3.5,
                                z: 0.75,
                            },
                            Vector3d {
                                x: 3.5,
                                y: -2.25,
                                z: 0.25,
                            },
                            Vector3d {
                                x: 1.75,
                                y: -1.25,
                                z: 0.0,
                            },
                        ],
                    })
                    ,
            },
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm` line 67.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_monster_move0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MONSTER_MOVE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MONSTER_MOVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm` line 67.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_monster_move0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MONSTER_MOVE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MONSTER_MOVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm` line 67.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_monster_move0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MONSTER_MOVE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MONSTER_MOVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    const RAW1: [u8; 419] = [ 0x01, 0xA1, 0xDD, 0x00, 0x01, 0x02, 0xAA, 0x17, 0x0A,
         0xC6, 0x12, 0xB6, 0xF5, 0x43, 0x82, 0x39, 0xDB, 0x42, 0xD4, 0x53, 0x75,
         0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0xC6, 0x8D, 0x03, 0x00, 0x20, 0x00,
         0x00, 0x00, 0x2A, 0x52, 0x0A, 0xC6, 0x45, 0x41, 0xF8, 0x43, 0xE2, 0xF8,
         0xE0, 0x42, 0x43, 0xD7, 0x0B, 0xC6, 0xF5, 0x40, 0xE2, 0x43, 0xA2, 0xE7,
         0x02, 0x43, 0x34, 0x24, 0x0D, 0xC6, 0x5B, 0x76, 0xF5, 0x43, 0x8C, 0x20,
         0x0D, 0x43, 0xDC, 0x5B, 0x0E, 0xC6, 0xF2, 0x22, 0xEC, 0x43, 0xE9, 0x75,
         0x11, 0x43, 0x9E, 0xC2, 0x0F, 0xC6, 0xF5, 0x90, 0xC8, 0x43, 0x83, 0x59,
         0x25, 0x43, 0x00, 0x43, 0x0E, 0xC6, 0x79, 0x61, 0x05, 0x43, 0x77, 0x20,
         0x39, 0x43, 0xA8, 0x66, 0x0C, 0xC6, 0x55, 0xF8, 0x09, 0xC2, 0xF7, 0x83,
         0x47, 0x43, 0xBF, 0x84, 0x0A, 0xC6, 0x64, 0x72, 0xFF, 0xC2, 0xC1, 0x75,
         0x36, 0x43, 0xED, 0xFE, 0x08, 0xC6, 0x79, 0x32, 0xB1, 0xC3, 0xB3, 0xF5,
         0x31, 0x43, 0x01, 0x4A, 0x08, 0xC6, 0x44, 0xB2, 0xD7, 0xC3, 0x0D, 0x85,
         0x34, 0x43, 0xC2, 0x5B, 0x06, 0xC6, 0x1B, 0x25, 0x04, 0xC4, 0x00, 0x96,
         0x18, 0x43, 0x8E, 0x6E, 0x04, 0xC6, 0x59, 0x34, 0xD6, 0xC3, 0x4B, 0xAB,
         0x2B, 0x43, 0xBD, 0x80, 0x02, 0xC6, 0x59, 0x3E, 0xBD, 0xC3, 0xA1, 0xC0,
         0x1B, 0x43, 0xAF, 0x1E, 0x01, 0xC6, 0xEB, 0xC1, 0xCE, 0xC3, 0x61, 0x39,
         0x4B, 0x43, 0x5B, 0x9D, 0x00, 0xC6, 0xE0, 0x46, 0xF6, 0xC3, 0xFD, 0x63,
         0x62, 0x43, 0xB0, 0xDF, 0xFE, 0xC5, 0x0B, 0x82, 0x20, 0xC4, 0x8D, 0x47,
         0x52, 0x43, 0x92, 0x80, 0xFB, 0xC5, 0xD2, 0x15, 0x59, 0xC4, 0xCB, 0x15,
         0x4A, 0x43, 0x4B, 0xB7, 0xFB, 0xC5, 0x02, 0x11, 0x9B, 0xC4, 0xAA, 0x01,
         0x26, 0x43, 0xC8, 0x33, 0x00, 0xC6, 0xD9, 0x0A, 0xC0, 0xC4, 0x0F, 0x6B,
         0x4F, 0x43, 0x21, 0x52, 0x00, 0xC6, 0x47, 0x6D, 0xE5, 0xC4, 0x0F, 0x6B,
         0x4F, 0x43, 0x2E, 0x43, 0xFE, 0xC5, 0xB2, 0x0C, 0x01, 0xC5, 0x9E, 0x4E,
         0x26, 0x43, 0x55, 0xE4, 0x00, 0xC6, 0xD2, 0xC6, 0x1A, 0xC5, 0x65, 0x80,
         0x4B, 0x43, 0x09, 0x15, 0xFE, 0xC5, 0xA2, 0x18, 0x23, 0xC5, 0x59, 0xB3,
         0x43, 0x43, 0xFE, 0x1F, 0xFD, 0xC5, 0x93, 0xC3, 0x32, 0xC5, 0x6E, 0x00,
         0x5A, 0x43, 0xD9, 0x64, 0xF5, 0xC5, 0xA6, 0xFE, 0x32, 0xC5, 0x6E, 0x00,
         0x5A, 0x43, 0x6D, 0x4D, 0xF1, 0xC5, 0xA5, 0x71, 0x1E, 0xC5, 0x17, 0x66,
         0x46, 0x43, 0xEE, 0x22, 0xF3, 0xC5, 0x09, 0x9C, 0xE9, 0xC4, 0xE4, 0x9C,
         0x56, 0x43, 0xD7, 0x8E, 0xE6, 0xC5, 0xE6, 0x50, 0xCA, 0xC4, 0x0A, 0xC2,
         0xA9, 0x43, 0x4E, 0x64, 0xDB, 0xC5, 0x25, 0x11, 0xAB, 0xC4, 0xD1, 0xA4,
         0x8B, 0x43, 0x2F, 0x0A, 0xD5, 0xC5, 0x83, 0x6B, 0x8C, 0xC4, 0x37, 0xEB,
         0x88, 0x43, 0xCF, 0x9E, 0xCE, 0xC5, 0x0F, 0xF1, 0x91, 0xC4, 0xD4, 0x8C,
         0x9D, 0x43, 0x8E, 0xC7, 0xCC, 0xC5, 0xD5, 0x31, 0x92, 0xC4, 0x7E, 0x1E,
         0x9C, 0x43, ];

    pub(crate) fn expected1() -> SMSG_MONSTER_MOVE {
        SMSG_MONSTER_MOVE {
            guid: Guid::new(0x2),
            spline_point: Vector3d {
                x: -8837.916_f32,
                y: 491.42242_f32,
                z: 109.61232_f32,
            },
            spline_id: 0x7553D4,
            move_type: SMSG_MONSTER_MOVE_MonsterMoveType::Normal {
                duration: 0x38DC6,
                spline_flags: SMSG_MONSTER_MOVE_SplineFlag::empty()
                    .set_run_mode()
                    .set_flying(SMSG_MONSTER_MOVE_SplineFlag_Flying::Flying {
                        points: vec![
                            Vector3d {
                                x: -8852.541_f32,
                                y: 496.50992_f32,
                                z: 112.4861_f32,
                            },
                            Vector3d {
                                x: -8949.815_f32,
                                y: 452.50748_f32,
                                z: 130.90482_f32,
                            },
                            Vector3d {
                                x: -9033.051_f32,
                                y: 490.92465_f32,
                                z: 141.12714_f32,
                            },
                            Vector3d {
                                x: -9110.965_f32,
                                y: 472.273_f32,
                                z: 145.46059_f32,
                            },
                            Vector3d {
                                x: -9200.654_f32,
                                y: 401.13248_f32,
                                z: 165.34966_f32,
                            },
                            Vector3d {
                                x: -9104.75_f32,
                                y: 133.38075_f32,
                                z: 185.12682_f32,
                            },
                            Vector3d {
                                x: -8985.664_f32,
                                y: -34.49251_f32,
                                z: 199.51549_f32,
                            },
                            Vector3d {
                                x: -8865.187_f32,
                                y: -127.72342_f32,
                                z: 182.45998_f32,
                            },
                            Vector3d {
                                x: -8767.731_f32,
                                y: -354.39432_f32,
                                z: 177.95976_f32,
                            },
                            Vector3d {
                                x: -8722.501_f32,
                                y: -431.3927_f32,
                                z: 180.51973_f32,
                            },
                            Vector3d {
                                x: -8598.939_f32,
                                y: -528.5798_f32,
                                z: 152.58594_f32,
                            },
                            Vector3d {
                                x: -8475.639_f32,
                                y: -428.40897_f32,
                                z: 171.66911_f32,
                            },
                            Vector3d {
                                x: -8352.185_f32,
                                y: -378.4871_f32,
                                z: 155.75246_f32,
                            },
                            Vector3d {
                                x: -8263.671_f32,
                                y: -413.51498_f32,
                                z: 203.22414_f32,
                            },
                            Vector3d {
                                x: -8231.339_f32,
                                y: -492.5537_f32,
                                z: 226.39058_f32,
                            },
                            Vector3d {
                                x: -8155.961_f32,
                                y: -642.0319_f32,
                                z: 210.2795_f32,
                            },
                            Vector3d {
                                x: -8048.0713_f32,
                                y: -868.34094_f32,
                                z: 202.08513_f32,
                            },
                            Vector3d {
                                x: -8054.9116_f32,
                                y: -1240.5315_f32,
                                z: 166.0065_f32,
                            },
                            Vector3d {
                                x: -8204.945_f32,
                                y: -1536.339_f32,
                                z: 207.4182_f32,
                            },
                            Vector3d {
                                x: -8212.532_f32,
                                y: -1835.4149_f32,
                                z: 207.4182_f32,
                            },
                            Vector3d {
                                x: -8136.3975_f32,
                                y: -2064.7935_f32,
                                z: 166.3071_f32,
                            },
                            Vector3d {
                                x: -8249.083_f32,
                                y: -2476.4263_f32,
                                z: 203.50154_f32,
                            },
                            Vector3d {
                                x: -8130.6294_f32,
                                y: -2609.5396_f32,
                                z: 195.70058_f32,
                            },
                            Vector3d {
                                x: -8099.999_f32,
                                y: -2860.2234_f32,
                                z: 218.00168_f32,
                            },
                            Vector3d {
                                x: -7852.606_f32,
                                y: -2863.9155_f32,
                                z: 218.00168_f32,
                            },
                            Vector3d {
                                x: -7721.678_f32,
                                y: -2535.1028_f32,
                                z: 198.39879_f32,
                            },
                            Vector3d {
                                x: -7780.366_f32,
                                y: -1868.8761_f32,
                                z: 214.61285_f32,
                            },
                            Vector3d {
                                x: -7377.855_f32,
                                y: -1618.5281_f32,
                                z: 339.51593_f32,
                            },
                            Vector3d {
                                x: -7020.538_f32,
                                y: -1368.5358_f32,
                                z: 279.28763_f32,
                            },
                            Vector3d {
                                x: -6817.273_f32,
                                y: -1123.3597_f32,
                                z: 273.83762_f32,
                            },
                            Vector3d {
                                x: -6611.851_f32,
                                y: -1167.5331_f32,
                                z: 315.10022_f32,
                            },
                            Vector3d {
                                x: -6552.9443_f32,
                                y: -1169.5573_f32,
                                z: 312.23822_f32,
                            },
                        ],
                    })
                    ,
            },
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm` line 132.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_monster_move1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW1)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MONSTER_MOVE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MONSTER_MOVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW1);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm` line 132.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_monster_move1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW1)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MONSTER_MOVE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MONSTER_MOVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW1);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm` line 132.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_monster_move1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW1)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MONSTER_MOVE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MONSTER_MOVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW1);
    }

}

#[cfg(all(feature = "tbc", test))]
mod test_tbc {
    #![allow(clippy::missing_const_for_fn)]
    use super::*;
    use super::super::*;
    use crate::tbc::opcodes::ServerOpcodeMessage;
    use crate::Guid;
    use crate::tbc::*;

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 69] = [ 0x00, 0x43, 0xDD, 0x00, 0xDF, 0x86, 0x39, 0x01, 0xFC,
         0x2B, 0x30, 0xF1, 0x48, 0x1A, 0x0C, 0xC6, 0x71, 0x3D, 0x4B, 0xC3, 0x9D,
         0xF8, 0x96, 0x42, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
         0xB1, 0x34, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0xD7, 0xD0, 0x0B, 0xC6,
         0x66, 0xA6, 0x57, 0xC3, 0x04, 0x52, 0x9E, 0x42, 0x2F, 0x00, 0x3F, 0x02,
         0x14, 0x90, 0xFF, 0x00, 0x0E, 0xB8, 0x7F, 0x00, 0x07, 0xD8, 0x3F, 0x00, ];

    pub(crate) fn expected0() -> SMSG_MONSTER_MOVE {
        SMSG_MONSTER_MOVE {
            guid: Guid::new(0xF130002BFC013986),
            spline_point: Vector3d {
                x: -8966.57_f32,
                y: -203.24_f32,
                z: 75.48557_f32,
            },
            spline_id: 0x1,
            move_type: SMSG_MONSTER_MOVE_MonsterMoveType::Normal {
                duration: 0x34B1,
                spline_flags: SMSG_MONSTER_MOVE_SplineFlag::empty()
                    .set_flying(SMSG_MONSTER_MOVE_SplineFlag_Flying::Else {
                        splines: vec![
                            Vector3d {
                                x: -8948.21,
                                y: -215.65,
                                z: 79.16019,
                            },
                            Vector3d {
                                x: 11.75,
                                y: -8.0,
                                z: 2.0,
                            },
                            Vector3d {
                                x: 5.0,
                                y: -3.5,
                                z: 0.75,
                            },
                            Vector3d {
                                x: 3.5,
                                y: -2.25,
                                z: 0.25,
                            },
                            Vector3d {
                                x: 1.75,
                                y: -1.25,
                                z: 0.0,
                            },
                        ],
                    })
                    ,
            },
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm` line 67.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_monster_move0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MONSTER_MOVE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MONSTER_MOVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm` line 67.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_monster_move0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MONSTER_MOVE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MONSTER_MOVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm` line 67.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_monster_move0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MONSTER_MOVE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MONSTER_MOVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    const RAW1: [u8; 419] = [ 0x01, 0xA1, 0xDD, 0x00, 0x01, 0x02, 0xAA, 0x17, 0x0A,
         0xC6, 0x12, 0xB6, 0xF5, 0x43, 0x82, 0x39, 0xDB, 0x42, 0xD4, 0x53, 0x75,
         0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0xC6, 0x8D, 0x03, 0x00, 0x20, 0x00,
         0x00, 0x00, 0x2A, 0x52, 0x0A, 0xC6, 0x45, 0x41, 0xF8, 0x43, 0xE2, 0xF8,
         0xE0, 0x42, 0x43, 0xD7, 0x0B, 0xC6, 0xF5, 0x40, 0xE2, 0x43, 0xA2, 0xE7,
         0x02, 0x43, 0x34, 0x24, 0x0D, 0xC6, 0x5B, 0x76, 0xF5, 0x43, 0x8C, 0x20,
         0x0D, 0x43, 0xDC, 0x5B, 0x0E, 0xC6, 0xF2, 0x22, 0xEC, 0x43, 0xE9, 0x75,
         0x11, 0x43, 0x9E, 0xC2, 0x0F, 0xC6, 0xF5, 0x90, 0xC8, 0x43, 0x83, 0x59,
         0x25, 0x43, 0x00, 0x43, 0x0E, 0xC6, 0x79, 0x61, 0x05, 0x43, 0x77, 0x20,
         0x39, 0x43, 0xA8, 0x66, 0x0C, 0xC6, 0x55, 0xF8, 0x09, 0xC2, 0xF7, 0x83,
         0x47, 0x43, 0xBF, 0x84, 0x0A, 0xC6, 0x64, 0x72, 0xFF, 0xC2, 0xC1, 0x75,
         0x36, 0x43, 0xED, 0xFE, 0x08, 0xC6, 0x79, 0x32, 0xB1, 0xC3, 0xB3, 0xF5,
         0x31, 0x43, 0x01, 0x4A, 0x08, 0xC6, 0x44, 0xB2, 0xD7, 0xC3, 0x0D, 0x85,
         0x34, 0x43, 0xC2, 0x5B, 0x06, 0xC6, 0x1B, 0x25, 0x04, 0xC4, 0x00, 0x96,
         0x18, 0x43, 0x8E, 0x6E, 0x04, 0xC6, 0x59, 0x34, 0xD6, 0xC3, 0x4B, 0xAB,
         0x2B, 0x43, 0xBD, 0x80, 0x02, 0xC6, 0x59, 0x3E, 0xBD, 0xC3, 0xA1, 0xC0,
         0x1B, 0x43, 0xAF, 0x1E, 0x01, 0xC6, 0xEB, 0xC1, 0xCE, 0xC3, 0x61, 0x39,
         0x4B, 0x43, 0x5B, 0x9D, 0x00, 0xC6, 0xE0, 0x46, 0xF6, 0xC3, 0xFD, 0x63,
         0x62, 0x43, 0xB0, 0xDF, 0xFE, 0xC5, 0x0B, 0x82, 0x20, 0xC4, 0x8D, 0x47,
         0x52, 0x43, 0x92, 0x80, 0xFB, 0xC5, 0xD2, 0x15, 0x59, 0xC4, 0xCB, 0x15,
         0x4A, 0x43, 0x4B, 0xB7, 0xFB, 0xC5, 0x02, 0x11, 0x9B, 0xC4, 0xAA, 0x01,
         0x26, 0x43, 0xC8, 0x33, 0x00, 0xC6, 0xD9, 0x0A, 0xC0, 0xC4, 0x0F, 0x6B,
         0x4F, 0x43, 0x21, 0x52, 0x00, 0xC6, 0x47, 0x6D, 0xE5, 0xC4, 0x0F, 0x6B,
         0x4F, 0x43, 0x2E, 0x43, 0xFE, 0xC5, 0xB2, 0x0C, 0x01, 0xC5, 0x9E, 0x4E,
         0x26, 0x43, 0x55, 0xE4, 0x00, 0xC6, 0xD2, 0xC6, 0x1A, 0xC5, 0x65, 0x80,
         0x4B, 0x43, 0x09, 0x15, 0xFE, 0xC5, 0xA2, 0x18, 0x23, 0xC5, 0x59, 0xB3,
         0x43, 0x43, 0xFE, 0x1F, 0xFD, 0xC5, 0x93, 0xC3, 0x32, 0xC5, 0x6E, 0x00,
         0x5A, 0x43, 0xD9, 0x64, 0xF5, 0xC5, 0xA6, 0xFE, 0x32, 0xC5, 0x6E, 0x00,
         0x5A, 0x43, 0x6D, 0x4D, 0xF1, 0xC5, 0xA5, 0x71, 0x1E, 0xC5, 0x17, 0x66,
         0x46, 0x43, 0xEE, 0x22, 0xF3, 0xC5, 0x09, 0x9C, 0xE9, 0xC4, 0xE4, 0x9C,
         0x56, 0x43, 0xD7, 0x8E, 0xE6, 0xC5, 0xE6, 0x50, 0xCA, 0xC4, 0x0A, 0xC2,
         0xA9, 0x43, 0x4E, 0x64, 0xDB, 0xC5, 0x25, 0x11, 0xAB, 0xC4, 0xD1, 0xA4,
         0x8B, 0x43, 0x2F, 0x0A, 0xD5, 0xC5, 0x83, 0x6B, 0x8C, 0xC4, 0x37, 0xEB,
         0x88, 0x43, 0xCF, 0x9E, 0xCE, 0xC5, 0x0F, 0xF1, 0x91, 0xC4, 0xD4, 0x8C,
         0x9D, 0x43, 0x8E, 0xC7, 0xCC, 0xC5, 0xD5, 0x31, 0x92, 0xC4, 0x7E, 0x1E,
         0x9C, 0x43, ];

    pub(crate) fn expected1() -> SMSG_MONSTER_MOVE {
        SMSG_MONSTER_MOVE {
            guid: Guid::new(0x2),
            spline_point: Vector3d {
                x: -8837.916_f32,
                y: 491.42242_f32,
                z: 109.61232_f32,
            },
            spline_id: 0x7553D4,
            move_type: SMSG_MONSTER_MOVE_MonsterMoveType::Normal {
                duration: 0x38DC6,
                spline_flags: SMSG_MONSTER_MOVE_SplineFlag::empty()
                    .set_run_mode()
                    .set_flying(SMSG_MONSTER_MOVE_SplineFlag_Flying::Flying {
                        points: vec![
                            Vector3d {
                                x: -8852.541_f32,
                                y: 496.50992_f32,
                                z: 112.4861_f32,
                            },
                            Vector3d {
                                x: -8949.815_f32,
                                y: 452.50748_f32,
                                z: 130.90482_f32,
                            },
                            Vector3d {
                                x: -9033.051_f32,
                                y: 490.92465_f32,
                                z: 141.12714_f32,
                            },
                            Vector3d {
                                x: -9110.965_f32,
                                y: 472.273_f32,
                                z: 145.46059_f32,
                            },
                            Vector3d {
                                x: -9200.654_f32,
                                y: 401.13248_f32,
                                z: 165.34966_f32,
                            },
                            Vector3d {
                                x: -9104.75_f32,
                                y: 133.38075_f32,
                                z: 185.12682_f32,
                            },
                            Vector3d {
                                x: -8985.664_f32,
                                y: -34.49251_f32,
                                z: 199.51549_f32,
                            },
                            Vector3d {
                                x: -8865.187_f32,
                                y: -127.72342_f32,
                                z: 182.45998_f32,
                            },
                            Vector3d {
                                x: -8767.731_f32,
                                y: -354.39432_f32,
                                z: 177.95976_f32,
                            },
                            Vector3d {
                                x: -8722.501_f32,
                                y: -431.3927_f32,
                                z: 180.51973_f32,
                            },
                            Vector3d {
                                x: -8598.939_f32,
                                y: -528.5798_f32,
                                z: 152.58594_f32,
                            },
                            Vector3d {
                                x: -8475.639_f32,
                                y: -428.40897_f32,
                                z: 171.66911_f32,
                            },
                            Vector3d {
                                x: -8352.185_f32,
                                y: -378.4871_f32,
                                z: 155.75246_f32,
                            },
                            Vector3d {
                                x: -8263.671_f32,
                                y: -413.51498_f32,
                                z: 203.22414_f32,
                            },
                            Vector3d {
                                x: -8231.339_f32,
                                y: -492.5537_f32,
                                z: 226.39058_f32,
                            },
                            Vector3d {
                                x: -8155.961_f32,
                                y: -642.0319_f32,
                                z: 210.2795_f32,
                            },
                            Vector3d {
                                x: -8048.0713_f32,
                                y: -868.34094_f32,
                                z: 202.08513_f32,
                            },
                            Vector3d {
                                x: -8054.9116_f32,
                                y: -1240.5315_f32,
                                z: 166.0065_f32,
                            },
                            Vector3d {
                                x: -8204.945_f32,
                                y: -1536.339_f32,
                                z: 207.4182_f32,
                            },
                            Vector3d {
                                x: -8212.532_f32,
                                y: -1835.4149_f32,
                                z: 207.4182_f32,
                            },
                            Vector3d {
                                x: -8136.3975_f32,
                                y: -2064.7935_f32,
                                z: 166.3071_f32,
                            },
                            Vector3d {
                                x: -8249.083_f32,
                                y: -2476.4263_f32,
                                z: 203.50154_f32,
                            },
                            Vector3d {
                                x: -8130.6294_f32,
                                y: -2609.5396_f32,
                                z: 195.70058_f32,
                            },
                            Vector3d {
                                x: -8099.999_f32,
                                y: -2860.2234_f32,
                                z: 218.00168_f32,
                            },
                            Vector3d {
                                x: -7852.606_f32,
                                y: -2863.9155_f32,
                                z: 218.00168_f32,
                            },
                            Vector3d {
                                x: -7721.678_f32,
                                y: -2535.1028_f32,
                                z: 198.39879_f32,
                            },
                            Vector3d {
                                x: -7780.366_f32,
                                y: -1868.8761_f32,
                                z: 214.61285_f32,
                            },
                            Vector3d {
                                x: -7377.855_f32,
                                y: -1618.5281_f32,
                                z: 339.51593_f32,
                            },
                            Vector3d {
                                x: -7020.538_f32,
                                y: -1368.5358_f32,
                                z: 279.28763_f32,
                            },
                            Vector3d {
                                x: -6817.273_f32,
                                y: -1123.3597_f32,
                                z: 273.83762_f32,
                            },
                            Vector3d {
                                x: -6611.851_f32,
                                y: -1167.5331_f32,
                                z: 315.10022_f32,
                            },
                            Vector3d {
                                x: -6552.9443_f32,
                                y: -1169.5573_f32,
                                z: 312.23822_f32,
                            },
                        ],
                    })
                    ,
            },
        }

    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm` line 132.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_monster_move1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW1)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MONSTER_MOVE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MONSTER_MOVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW1);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm` line 132.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_monster_move1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW1)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MONSTER_MOVE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MONSTER_MOVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW1);
    }

    // Generated from `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm` line 132.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_monster_move1() {
        let expected = expected1();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW1)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_MONSTER_MOVE(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_MONSTER_MOVE, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW1.len());

        let mut dest = Vec::with_capacity(RAW1.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW1);
    }

}

