use std::io::{Read, Write};

use crate::Guid;
use crate::wrath::GroupListMemberStatus;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/social/smsg_group_list.wowm:90`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/social/smsg_group_list.wowm#L90):
/// ```text
/// struct GroupListMember {
///     CString name;
///     Guid guid;
///     GroupListMemberStatus status;
///     u8 group_id;
///     u8 flags;
///     u8 lfg_roles;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct GroupListMember {
    pub name: String,
    pub guid: Guid,
    pub status: GroupListMemberStatus,
    pub group_id: u8,
    /// mangosone: 0x2 main assist, 0x4 main tank
    pub flags: u8,
    pub lfg_roles: u8,
}

impl GroupListMember {
    pub(crate) fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // name: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.name.as_bytes().iter().next_back(), Some(&0_u8), "String `name` must not be null-terminated.");
        w.write_all(self.name.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // guid: Guid
        w.write_all(&self.guid.guid().to_le_bytes())?;

        // status: GroupListMemberStatus
        w.write_all(&(self.status.as_int().to_le_bytes()))?;

        // group_id: u8
        w.write_all(&self.group_id.to_le_bytes())?;

        // flags: u8
        w.write_all(&self.flags.to_le_bytes())?;

        // lfg_roles: u8
        w.write_all(&self.lfg_roles.to_le_bytes())?;

        Ok(())
    }
}

impl GroupListMember {
    pub(crate) fn read<R: std::io::Read>(mut r: R) -> Result<Self, crate::errors::ParseErrorKind> {
        // name: CString
        let name = {
            let name = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(name)?
        };

        // guid: Guid
        let guid = crate::util::read_guid(&mut r)?;

        // status: GroupListMemberStatus
        let status = GroupListMemberStatus::new(crate::util::read_u8_le(&mut r)?);

        // group_id: u8
        let group_id = crate::util::read_u8_le(&mut r)?;

        // flags: u8
        let flags = crate::util::read_u8_le(&mut r)?;

        // lfg_roles: u8
        let lfg_roles = crate::util::read_u8_le(&mut r)?;

        Ok(Self {
            name,
            guid,
            status,
            group_id,
            flags,
            lfg_roles,
        })
    }

}

impl GroupListMember {
    pub(crate) fn size(&self) -> usize {
        self.name.len() + 1 // name: CString
        + 8 // guid: Guid
        + 1 // status: GroupListMemberStatus
        + 1 // group_id: u8
        + 1 // flags: u8
        + 1 // lfg_roles: u8
    }
}

