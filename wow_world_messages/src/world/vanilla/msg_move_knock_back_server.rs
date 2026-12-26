use std::io::{Read, Write};

use crate::Guid;
use crate::vanilla::{
    MovementFlags, MovementInfo, TransportInfo, Vector4d,
};

/// Sent to observers of a knocked back player after [`CMSG_MOVE_KNOCK_BACK_ACK`](crate::vanilla::CMSG_MOVE_KNOCK_BACK_ACK).
/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/movement/msg/msg_move_knock_back.wowm:2`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/movement/msg/msg_move_knock_back.wowm#L2):
/// ```text
/// smsg MSG_MOVE_KNOCK_BACK_Server = 0x00F1 {
///     PackedGuid player;
///     MovementInfo info;
///     f32 v_cos;
///     f32 v_sin;
///     f32 horizontal_speed;
///     f32 vertical_speed;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct MSG_MOVE_KNOCK_BACK_Server {
    pub player: Guid,
    pub info: MovementInfo,
    /// vmangos: x direction
    pub v_cos: f32,
    /// vmangos: y direction
    pub v_sin: f32,
    /// vmangos: horizontal speed
    pub horizontal_speed: f32,
    /// vmangos: vertical speed, negative is up
    pub vertical_speed: f32,
}

impl crate::private::Sealed for MSG_MOVE_KNOCK_BACK_Server {}
impl MSG_MOVE_KNOCK_BACK_Server {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(45..=101).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // player: PackedGuid
        let player = crate::util::read_packed_guid(&mut r)?;

        // info: MovementInfo
        let info = MovementInfo::read(&mut r)?;

        // v_cos: f32
        let v_cos = crate::util::read_f32_le(&mut r)?;

        // v_sin: f32
        let v_sin = crate::util::read_f32_le(&mut r)?;

        // horizontal_speed: f32
        let horizontal_speed = crate::util::read_f32_le(&mut r)?;

        // vertical_speed: f32
        let vertical_speed = crate::util::read_f32_le(&mut r)?;

        Ok(Self {
            player,
            info,
            v_cos,
            v_sin,
            horizontal_speed,
            vertical_speed,
        })
    }

}

impl crate::Message for MSG_MOVE_KNOCK_BACK_Server {
    const OPCODE: u32 = 0x00f1;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "MSG_MOVE_KNOCK_BACK_Server"
    }

    #[cfg(feature = "print-testcase")]
    fn to_test_case_string(&self) -> Option<String> {
        use std::fmt::Write;
        use crate::traits::Message;

        let mut s = String::new();

        writeln!(s, "test MSG_MOVE_KNOCK_BACK_Server {{").unwrap();
        // Members
        writeln!(s, "    player = {};", self.player.guid()).unwrap();
        // info: MovementInfo
        writeln!(s, "    info = {{").unwrap();
        // Members
        writeln!(s, "        flags = {};", MovementFlags::new(self.info.flags.as_int()).as_test_case_value()).unwrap();
        writeln!(s, "        timestamp = {};", self.info.timestamp).unwrap();
        // position: Vector4d
        writeln!(s, "        position = {{").unwrap();
        // Members
        writeln!(s, "            x = {};", if self.info.position.x.to_string().contains('.') { self.info.position.x.to_string() } else { format!("{}.0", self.info.position.x) }).unwrap();
        writeln!(s, "            y = {};", if self.info.position.y.to_string().contains('.') { self.info.position.y.to_string() } else { format!("{}.0", self.info.position.y) }).unwrap();
        writeln!(s, "            z = {};", if self.info.position.z.to_string().contains('.') { self.info.position.z.to_string() } else { format!("{}.0", self.info.position.z) }).unwrap();
        writeln!(s, "            orientation = {};", if self.info.position.orientation.to_string().contains('.') { self.info.position.orientation.to_string() } else { format!("{}.0", self.info.position.orientation) }).unwrap();

        writeln!(s, "        }};").unwrap();
        if let Some(if_statement) = &self.info.flags.get_on_transport() {
            // transport: TransportInfo
            writeln!(s, "        transport = {{").unwrap();
            // Members
            writeln!(s, "            guid = {};", if_statement.transport.guid.guid()).unwrap();
            // position: Vector4d
            writeln!(s, "            position = {{").unwrap();
            // Members
            writeln!(s, "                x = {};", if if_statement.transport.position.x.to_string().contains('.') { if_statement.transport.position.x.to_string() } else { format!("{}.0", if_statement.transport.position.x) }).unwrap();
            writeln!(s, "                y = {};", if if_statement.transport.position.y.to_string().contains('.') { if_statement.transport.position.y.to_string() } else { format!("{}.0", if_statement.transport.position.y) }).unwrap();
            writeln!(s, "                z = {};", if if_statement.transport.position.z.to_string().contains('.') { if_statement.transport.position.z.to_string() } else { format!("{}.0", if_statement.transport.position.z) }).unwrap();
            writeln!(s, "                orientation = {};", if if_statement.transport.position.orientation.to_string().contains('.') { if_statement.transport.position.orientation.to_string() } else { format!("{}.0", if_statement.transport.position.orientation) }).unwrap();

            writeln!(s, "            }};").unwrap();

            writeln!(s, "        }};").unwrap();
        }

        if let Some(if_statement) = &self.info.flags.get_swimming() {
            writeln!(s, "        pitch = {};", if if_statement.pitch.to_string().contains('.') { if_statement.pitch.to_string() } else { format!("{}.0", if_statement.pitch) }).unwrap();
        }

        writeln!(s, "        fall_time = {};", if self.info.fall_time.to_string().contains('.') { self.info.fall_time.to_string() } else { format!("{}.0", self.info.fall_time) }).unwrap();
        if let Some(if_statement) = &self.info.flags.get_jumping() {
            writeln!(s, "        z_speed = {};", if if_statement.z_speed.to_string().contains('.') { if_statement.z_speed.to_string() } else { format!("{}.0", if_statement.z_speed) }).unwrap();
            writeln!(s, "        cos_angle = {};", if if_statement.cos_angle.to_string().contains('.') { if_statement.cos_angle.to_string() } else { format!("{}.0", if_statement.cos_angle) }).unwrap();
            writeln!(s, "        sin_angle = {};", if if_statement.sin_angle.to_string().contains('.') { if_statement.sin_angle.to_string() } else { format!("{}.0", if_statement.sin_angle) }).unwrap();
            writeln!(s, "        xy_speed = {};", if if_statement.xy_speed.to_string().contains('.') { if_statement.xy_speed.to_string() } else { format!("{}.0", if_statement.xy_speed) }).unwrap();
        }

        if let Some(if_statement) = &self.info.flags.get_spline_elevation() {
            writeln!(s, "        spline_elevation = {};", if if_statement.spline_elevation.to_string().contains('.') { if_statement.spline_elevation.to_string() } else { format!("{}.0", if_statement.spline_elevation) }).unwrap();
        }


        writeln!(s, "    }};").unwrap();
        writeln!(s, "    v_cos = {};", if self.v_cos.to_string().contains('.') { self.v_cos.to_string() } else { format!("{}.0", self.v_cos) }).unwrap();
        writeln!(s, "    v_sin = {};", if self.v_sin.to_string().contains('.') { self.v_sin.to_string() } else { format!("{}.0", self.v_sin) }).unwrap();
        writeln!(s, "    horizontal_speed = {};", if self.horizontal_speed.to_string().contains('.') { self.horizontal_speed.to_string() } else { format!("{}.0", self.horizontal_speed) }).unwrap();
        writeln!(s, "    vertical_speed = {};", if self.vertical_speed.to_string().contains('.') { self.vertical_speed.to_string() } else { format!("{}.0", self.vertical_speed) }).unwrap();

        writeln!(s, "}} [").unwrap();

        let [a, b] = (u16::try_from(self.size() + 2).unwrap()).to_be_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* size */").unwrap();
        let [a, b] = 241_u16.to_le_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* opcode */").unwrap();
        let mut bytes: Vec<u8> = Vec::new();
        self.write_into_vec(&mut bytes).unwrap();
        let mut bytes = bytes.into_iter();

        crate::util::write_bytes(&mut s, &mut bytes, crate::util::packed_guid_size(&self.player), "player", "    ");
        writeln!(s, "    /* info: MovementInfo start */").unwrap();
        crate::util::write_bytes(&mut s, &mut bytes, 4, "flags", "        ");
        crate::util::write_bytes(&mut s, &mut bytes, 4, "timestamp", "        ");
        writeln!(s, "    /* position: Vector4d start */").unwrap();
        crate::util::write_bytes(&mut s, &mut bytes, 4, "x", "            ");
        crate::util::write_bytes(&mut s, &mut bytes, 4, "y", "            ");
        crate::util::write_bytes(&mut s, &mut bytes, 4, "z", "            ");
        crate::util::write_bytes(&mut s, &mut bytes, 4, "orientation", "            ");
        writeln!(s, "    /* position: Vector4d end */").unwrap();
        if let Some(if_statement) = &self.info.flags.get_on_transport() {
            writeln!(s, "    /* transport: TransportInfo start */").unwrap();
            crate::util::write_bytes(&mut s, &mut bytes, 8, "guid", "            ");
            writeln!(s, "    /* position: Vector4d start */").unwrap();
            crate::util::write_bytes(&mut s, &mut bytes, 4, "x", "                ");
            crate::util::write_bytes(&mut s, &mut bytes, 4, "y", "                ");
            crate::util::write_bytes(&mut s, &mut bytes, 4, "z", "                ");
            crate::util::write_bytes(&mut s, &mut bytes, 4, "orientation", "                ");
            writeln!(s, "    /* position: Vector4d end */").unwrap();
            writeln!(s, "    /* transport: TransportInfo end */").unwrap();
        }

        if let Some(if_statement) = &self.info.flags.get_swimming() {
            crate::util::write_bytes(&mut s, &mut bytes, 4, "pitch", "        ");
        }

        crate::util::write_bytes(&mut s, &mut bytes, 4, "fall_time", "        ");
        if let Some(if_statement) = &self.info.flags.get_jumping() {
            crate::util::write_bytes(&mut s, &mut bytes, 4, "z_speed", "        ");
            crate::util::write_bytes(&mut s, &mut bytes, 4, "cos_angle", "        ");
            crate::util::write_bytes(&mut s, &mut bytes, 4, "sin_angle", "        ");
            crate::util::write_bytes(&mut s, &mut bytes, 4, "xy_speed", "        ");
        }

        if let Some(if_statement) = &self.info.flags.get_spline_elevation() {
            crate::util::write_bytes(&mut s, &mut bytes, 4, "spline_elevation", "        ");
        }

        writeln!(s, "    /* info: MovementInfo end */").unwrap();
        crate::util::write_bytes(&mut s, &mut bytes, 4, "v_cos", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, 4, "v_sin", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, 4, "horizontal_speed", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, 4, "vertical_speed", "    ");


        writeln!(s, "] {{").unwrap();
        writeln!(s, "    versions = \"{}\";", std::env::var("WOWM_TEST_CASE_WORLD_VERSION").unwrap_or("1.12".to_string())).unwrap();
        writeln!(s, "}}\n").unwrap();

        Some(s)
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // player: PackedGuid
        crate::util::write_packed_guid(&self.player, &mut w)?;

        // info: MovementInfo
        self.info.write_into_vec(&mut w)?;

        // v_cos: f32
        w.write_all(&self.v_cos.to_le_bytes())?;

        // v_sin: f32
        w.write_all(&self.v_sin.to_le_bytes())?;

        // horizontal_speed: f32
        w.write_all(&self.horizontal_speed.to_le_bytes())?;

        // vertical_speed: f32
        w.write_all(&self.vertical_speed.to_le_bytes())?;

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(241, "MSG_MOVE_KNOCK_BACK_Server", body_size, a))
    }

}

#[cfg(feature = "vanilla")]
impl crate::vanilla::ServerMessage for MSG_MOVE_KNOCK_BACK_Server {}

impl MSG_MOVE_KNOCK_BACK_Server {
    pub(crate) const fn size(&self) -> usize {
        crate::util::packed_guid_size(&self.player) // player: PackedGuid
        + self.info.size() // info: MovementInfo
        + 4 // v_cos: f32
        + 4 // v_sin: f32
        + 4 // horizontal_speed: f32
        + 4 // vertical_speed: f32
    }
}

