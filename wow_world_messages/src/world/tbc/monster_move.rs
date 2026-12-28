use std::io::{Read, Write};

use crate::Guid;
use crate::tbc::{
    MonsterMoveType, SplineFlag, Vector3d,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/smsg/smsg_compressed_moves_2_4_3.wowm:69`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/smsg/smsg_compressed_moves_2_4_3.wowm#L69):
/// ```text
/// struct MonsterMove {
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
pub struct MonsterMove {
    pub spline_point: Vector3d,
    pub spline_id: u32,
    pub move_type: MonsterMove_MonsterMoveType,
}

impl MonsterMove {
    pub(crate) fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // spline_point: Vector3d
        crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(&self.spline_point, &mut w)?;

        // spline_id: u32
        w.write_all(&self.spline_id.to_le_bytes())?;

        // move_type: MonsterMoveType
        w.write_all(&(self.move_type.as_int().to_le_bytes()))?;

        match &self.move_type {
            MonsterMove_MonsterMoveType::Normal {
                duration,
                spline_flags,
            } => {
            }
            MonsterMove_MonsterMoveType::FacingSpot {
                duration,
                position,
                spline_flags,
            } => {
                // position: Vector3d
                crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(&position, &mut w)?;

            }
            MonsterMove_MonsterMoveType::FacingTarget {
                duration,
                spline_flags,
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

            }
            MonsterMove_MonsterMoveType::FacingAngle {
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
            MonsterMove_MonsterMoveType::Normal {
                duration,
                spline_flags,
            } => {
                // spline_flags: SplineFlag
                w.write_all(&(spline_flags.as_int().to_le_bytes()))?;

                // duration: u32
                w.write_all(&duration.to_le_bytes())?;

                if let Some(if_statement) = &spline_flags.flying {
                    match if_statement {
                        MonsterMove_SplineFlag_Flying::Flying {
                            points,
                        } => {
                            // amount_of_points: u32
                            w.write_all(&(points.len() as u32).to_le_bytes())?;

                            // points: Vector3d[amount_of_points]
                            for i in points.iter() {
                                crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(i, &mut w)?;
                            }

                        }
                        MonsterMove_SplineFlag_Flying::Else {
                            splines,
                        } => {
                            // splines: MonsterMoveSplines
                            crate::util::write_monster_move_spline(splines.as_slice(), &mut w)?;

                        }
                    }
                }

            }
            MonsterMove_MonsterMoveType::FacingSpot {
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
                        MonsterMove_SplineFlag_Flying::Flying {
                            points,
                        } => {
                            // amount_of_points: u32
                            w.write_all(&(points.len() as u32).to_le_bytes())?;

                            // points: Vector3d[amount_of_points]
                            for i in points.iter() {
                                crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(i, &mut w)?;
                            }

                        }
                        MonsterMove_SplineFlag_Flying::Else {
                            splines,
                        } => {
                            // splines: MonsterMoveSplines
                            crate::util::write_monster_move_spline(splines.as_slice(), &mut w)?;

                        }
                    }
                }

            }
            MonsterMove_MonsterMoveType::FacingTarget {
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
                        MonsterMove_SplineFlag_Flying::Flying {
                            points,
                        } => {
                            // amount_of_points: u32
                            w.write_all(&(points.len() as u32).to_le_bytes())?;

                            // points: Vector3d[amount_of_points]
                            for i in points.iter() {
                                crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(i, &mut w)?;
                            }

                        }
                        MonsterMove_SplineFlag_Flying::Else {
                            splines,
                        } => {
                            // splines: MonsterMoveSplines
                            crate::util::write_monster_move_spline(splines.as_slice(), &mut w)?;

                        }
                    }
                }

            }
            MonsterMove_MonsterMoveType::FacingAngle {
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
                        MonsterMove_SplineFlag_Flying::Flying {
                            points,
                        } => {
                            // amount_of_points: u32
                            w.write_all(&(points.len() as u32).to_le_bytes())?;

                            // points: Vector3d[amount_of_points]
                            for i in points.iter() {
                                crate::util::vanilla_tbc_wrath_vector3d_write_into_vec(i, &mut w)?;
                            }

                        }
                        MonsterMove_SplineFlag_Flying::Else {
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
}

impl MonsterMove {
    pub(crate) fn read<R: std::io::Read>(mut r: R) -> Result<Self, crate::errors::ParseErrorKind> {
        let mut move_type_if_target = Default::default();
        let mut move_type_if_angle = Default::default();
        let mut move_type_if_position = Default::default();
        let mut move_type_if_spline_flags = Default::default();
        let mut move_type_if_duration = Default::default();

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

                    Some(MonsterMove_SplineFlag_Flying::Flying {
                        points,
                    })
                }
                else {
                    // splines: MonsterMoveSplines
                    let splines = crate::util::read_monster_move_spline(&mut r)?;

                    Some(MonsterMove_SplineFlag_Flying::Else {
                        splines,
                    })
                };

                let spline_flags = MonsterMove_SplineFlag {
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

                    Some(MonsterMove_SplineFlag_Flying::Flying {
                        points,
                    })
                }
                else {
                    // splines: MonsterMoveSplines
                    let splines = crate::util::read_monster_move_spline(&mut r)?;

                    Some(MonsterMove_SplineFlag_Flying::Else {
                        splines,
                    })
                };

                let spline_flags = MonsterMove_SplineFlag {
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

                    Some(MonsterMove_SplineFlag_Flying::Flying {
                        points,
                    })
                }
                else {
                    // splines: MonsterMoveSplines
                    let splines = crate::util::read_monster_move_spline(&mut r)?;

                    Some(MonsterMove_SplineFlag_Flying::Else {
                        splines,
                    })
                };

                let spline_flags = MonsterMove_SplineFlag {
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

                    Some(MonsterMove_SplineFlag_Flying::Flying {
                        points,
                    })
                }
                else {
                    // splines: MonsterMoveSplines
                    let splines = crate::util::read_monster_move_spline(&mut r)?;

                    Some(MonsterMove_SplineFlag_Flying::Else {
                        splines,
                    })
                };

                let spline_flags = MonsterMove_SplineFlag {
                    inner: spline_flags.as_int(),
                    flying: spline_flags_flying,
                };

                move_type_if_spline_flags = spline_flags;
            }
        };

        let move_type_if = match move_type {
            MonsterMoveType::Normal => {
                MonsterMove_MonsterMoveType::Normal {
                    duration: move_type_if_duration,
                    spline_flags: move_type_if_spline_flags,
                }
            }
            MonsterMoveType::Stop => {
                MonsterMove_MonsterMoveType::Stop {
                }
            }
            MonsterMoveType::FacingSpot => {
                MonsterMove_MonsterMoveType::FacingSpot {
                    duration: move_type_if_duration,
                    position: move_type_if_position,
                    spline_flags: move_type_if_spline_flags,
                }
            }
            MonsterMoveType::FacingTarget => {
                MonsterMove_MonsterMoveType::FacingTarget {
                    duration: move_type_if_duration,
                    spline_flags: move_type_if_spline_flags,
                    target: move_type_if_target,
                }
            }
            MonsterMoveType::FacingAngle => {
                MonsterMove_MonsterMoveType::FacingAngle {
                    angle: move_type_if_angle,
                    duration: move_type_if_duration,
                    spline_flags: move_type_if_spline_flags,
                }
            }
        };

        Ok(Self {
            spline_point,
            spline_id,
            move_type: move_type_if,
        })
    }

}

impl MonsterMove {
    pub(crate) fn size(&self) -> usize {
        12 // spline_point: Vector3d
        + 4 // spline_id: u32
        + self.move_type.size() // move_type: MonsterMove_MonsterMoveType
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum MonsterMove_SplineFlag_Flying {
    Flying {
        points: Vec<Vector3d>,
    },
    Else {
        splines: Vec<Vector3d>,
    },
}

impl MonsterMove_SplineFlag_Flying {
    pub(crate) const fn as_int(&self) -> u32 {
        match self {
            Self::Flying { .. } => 512,
            Self::Else { .. } => 0,
        }
    }

}

impl std::fmt::Display for MonsterMove_SplineFlag_Flying {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Flying{ .. } => f.write_str("Flying"),
            Self::Else{ .. } => f.write_str("Else"),
        }
    }
}

impl MonsterMove_SplineFlag_Flying {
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
pub struct MonsterMove_SplineFlag {
    inner: u32,
    flying: Option<MonsterMove_SplineFlag_Flying>,
}

impl MonsterMove_SplineFlag {
    pub const fn new(inner: u32, flying: Option<MonsterMove_SplineFlag_Flying>,) -> Self {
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

    pub const fn new_flying(flying: MonsterMove_SplineFlag_Flying) -> Self {
        Self {
            inner: flying.as_int(),
            flying: Some(flying),
        }
    }

    #[allow(clippy::missing_const_for_fn)] // false positive
    pub fn set_flying(mut self, flying: MonsterMove_SplineFlag_Flying) -> Self {
        self.inner |= flying.as_int();
        self.flying = Some(flying);
        self
    }

    pub const fn get_flying(&self) -> Option<&MonsterMove_SplineFlag_Flying> {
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
impl MonsterMove_SplineFlag {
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
pub enum MonsterMove_MonsterMoveType {
    Normal {
        duration: u32,
        spline_flags: MonsterMove_SplineFlag,
    },
    Stop,
    FacingSpot {
        duration: u32,
        position: Vector3d,
        spline_flags: MonsterMove_SplineFlag,
    },
    FacingTarget {
        duration: u32,
        spline_flags: MonsterMove_SplineFlag,
        target: Guid,
    },
    FacingAngle {
        angle: f32,
        duration: u32,
        spline_flags: MonsterMove_SplineFlag,
    },
}

impl Default for MonsterMove_MonsterMoveType {
    fn default() -> Self {
        // First enumerator without any fields
        Self::Stop
    }
}

impl MonsterMove_MonsterMoveType {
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

impl std::fmt::Display for MonsterMove_MonsterMoveType {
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

impl MonsterMove_MonsterMoveType {
    pub(crate) fn size(&self) -> usize {
        match self {
            Self::Normal {
                spline_flags,
                ..
            } => {
                1
                + 4 // duration: u32
                + spline_flags.size() // spline_flags: MonsterMove_SplineFlag
            }
            Self::FacingSpot {
                spline_flags,
                ..
            } => {
                1
                + 4 // duration: u32
                + 12 // position: Vector3d
                + spline_flags.size() // spline_flags: MonsterMove_SplineFlag
            }
            Self::FacingTarget {
                spline_flags,
                ..
            } => {
                1
                + 4 // duration: u32
                + spline_flags.size() // spline_flags: MonsterMove_SplineFlag
                + 8 // target: Guid
            }
            Self::FacingAngle {
                spline_flags,
                ..
            } => {
                1
                + 4 // angle: f32
                + 4 // duration: u32
                + spline_flags.size() // spline_flags: MonsterMove_SplineFlag
            }
            _ => 1,
        }
    }
}

