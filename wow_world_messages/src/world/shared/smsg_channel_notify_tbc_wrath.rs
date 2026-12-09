use std::io::{Read, Write};

use crate::Guid;
use wow_world_base::shared::channel_flags_vanilla_tbc_wrath::ChannelFlags;
use wow_world_base::shared::channel_member_flags_vanilla_tbc_wrath::ChannelMemberFlags;
use wow_world_base::shared::chat_notify_tbc_wrath::ChatNotify;

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/chat/smsg_channel_notify.wowm:188`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/chat/smsg_channel_notify.wowm#L188):
/// ```text
/// smsg SMSG_CHANNEL_NOTIFY = 0x0099 {
///     ChatNotify notify_type;
///     CString channel_name;
///     if (notify_type == JOINED_NOTICE
///         || notify_type == LEFT_NOTICE
///         || notify_type == PASSWORD_CHANGED_NOTICE
///         || notify_type == OWNER_CHANGED_NOTICE
///         || notify_type == ANNOUNCEMENTS_ON_NOTICE
///         || notify_type == ANNOUNCEMENTS_OFF_NOTICE
///         || notify_type == MODERATION_ON_NOTICE
///         || notify_type == MODERATION_OFF_NOTICE
///         || notify_type == PLAYER_ALREADY_MEMBER_NOTICE
///         || notify_type == INVITE_NOTICE
///         || notify_type == VOICE_ON_NOTICE
///         || notify_type == VOICE_OFF_NOTICE) {
///         Guid player;
///     }
///     else if (notify_type == YOU_JOINED_NOTICE) {
///         ChannelFlags channel_flags;
///         u32 channel_id;
///         u32 channel_index;
///     }
///     else if (notify_type == YOU_LEFT_NOTICE) {
///         u32 left_channel_id;
///         Bool suspended;
///     }
///     else if (notify_type == PLAYER_NOT_FOUND_NOTICE
///         || notify_type == PLAYER_NOT_BANNED_NOTICE
///         || notify_type == PLAYER_INVITED_NOTICE
///         || notify_type == PLAYER_INVITE_BANNED_NOTICE) {
///         CString player_name;
///     }
///     else if (notify_type == CHANNEL_OWNER_NOTICE) {
///         CString owner_name;
///     }
///     else if (notify_type == MODE_CHANGE_NOTICE) {
///         Guid changed_player;
///         ChannelMemberFlags old_flags;
///         ChannelMemberFlags new_flags;
///     }
///     else if (notify_type == PLAYER_KICKED_NOTICE
///         || notify_type == PLAYER_BANNED_NOTICE
///         || notify_type == PLAYER_UNBANNED_NOTICE) {
///         Guid target;
///         Guid source;
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_CHANNEL_NOTIFY {
    pub notify_type: SMSG_CHANNEL_NOTIFY_ChatNotify,
    pub channel_name: String,
}

impl crate::private::Sealed for SMSG_CHANNEL_NOTIFY {}
impl SMSG_CHANNEL_NOTIFY {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(2..=8193).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // notify_type: ChatNotify
        let notify_type = crate::util::read_u8_le(&mut r)?.try_into()?;

        // channel_name: CString
        let channel_name = {
            let channel_name = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(channel_name)?
        };

        let notify_type_if = match notify_type {
            ChatNotify::JoinedNotice => {
                // player: Guid
                let player = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::JoinedNotice {
                    player,
                }
            }
            ChatNotify::LeftNotice => {
                // player: Guid
                let player = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::LeftNotice {
                    player,
                }
            }
            ChatNotify::YouJoinedNotice => {
                // channel_flags: ChannelFlags
                let channel_flags = ChannelFlags::new(crate::util::read_u8_le(&mut r)?);

                // channel_id: u32
                let channel_id = crate::util::read_u32_le(&mut r)?;

                // channel_index: u32
                let channel_index = crate::util::read_u32_le(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::YouJoinedNotice {
                    channel_flags,
                    channel_id,
                    channel_index,
                }
            }
            ChatNotify::YouLeftNotice => {
                // left_channel_id: u32
                let left_channel_id = crate::util::read_u32_le(&mut r)?;

                // suspended: Bool
                let suspended = crate::util::read_bool_u8(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::YouLeftNotice {
                    left_channel_id,
                    suspended,
                }
            }
            ChatNotify::WrongPasswordNotice => SMSG_CHANNEL_NOTIFY_ChatNotify::WrongPasswordNotice,
            ChatNotify::NotMemberNotice => SMSG_CHANNEL_NOTIFY_ChatNotify::NotMemberNotice,
            ChatNotify::NotModeratorNotice => SMSG_CHANNEL_NOTIFY_ChatNotify::NotModeratorNotice,
            ChatNotify::PasswordChangedNotice => {
                // player: Guid
                let player = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::PasswordChangedNotice {
                    player,
                }
            }
            ChatNotify::OwnerChangedNotice => {
                // player: Guid
                let player = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::OwnerChangedNotice {
                    player,
                }
            }
            ChatNotify::PlayerNotFoundNotice => {
                // player_name: CString
                let player_name = {
                    let player_name = crate::util::read_c_string_to_vec(&mut r)?;
                    String::from_utf8(player_name)?
                };

                SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerNotFoundNotice {
                    player_name,
                }
            }
            ChatNotify::NotOwnerNotice => SMSG_CHANNEL_NOTIFY_ChatNotify::NotOwnerNotice,
            ChatNotify::ChannelOwnerNotice => {
                // owner_name: CString
                let owner_name = {
                    let owner_name = crate::util::read_c_string_to_vec(&mut r)?;
                    String::from_utf8(owner_name)?
                };

                SMSG_CHANNEL_NOTIFY_ChatNotify::ChannelOwnerNotice {
                    owner_name,
                }
            }
            ChatNotify::ModeChangeNotice => {
                // changed_player: Guid
                let changed_player = crate::util::read_guid(&mut r)?;

                // old_flags: ChannelMemberFlags
                let old_flags = ChannelMemberFlags::new(crate::util::read_u8_le(&mut r)?);

                // new_flags: ChannelMemberFlags
                let new_flags = ChannelMemberFlags::new(crate::util::read_u8_le(&mut r)?);

                SMSG_CHANNEL_NOTIFY_ChatNotify::ModeChangeNotice {
                    changed_player,
                    new_flags,
                    old_flags,
                }
            }
            ChatNotify::AnnouncementsOnNotice => {
                // player: Guid
                let player = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::AnnouncementsOnNotice {
                    player,
                }
            }
            ChatNotify::AnnouncementsOffNotice => {
                // player: Guid
                let player = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::AnnouncementsOffNotice {
                    player,
                }
            }
            ChatNotify::ModerationOnNotice => {
                // player: Guid
                let player = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::ModerationOnNotice {
                    player,
                }
            }
            ChatNotify::ModerationOffNotice => {
                // player: Guid
                let player = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::ModerationOffNotice {
                    player,
                }
            }
            ChatNotify::MutedNotice => SMSG_CHANNEL_NOTIFY_ChatNotify::MutedNotice,
            ChatNotify::PlayerKickedNotice => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                // source: Guid
                let source = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerKickedNotice {
                    source,
                    target,
                }
            }
            ChatNotify::BannedNotice => SMSG_CHANNEL_NOTIFY_ChatNotify::BannedNotice,
            ChatNotify::PlayerBannedNotice => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                // source: Guid
                let source = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerBannedNotice {
                    source,
                    target,
                }
            }
            ChatNotify::PlayerUnbannedNotice => {
                // target: Guid
                let target = crate::util::read_guid(&mut r)?;

                // source: Guid
                let source = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerUnbannedNotice {
                    source,
                    target,
                }
            }
            ChatNotify::PlayerNotBannedNotice => {
                // player_name: CString
                let player_name = {
                    let player_name = crate::util::read_c_string_to_vec(&mut r)?;
                    String::from_utf8(player_name)?
                };

                SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerNotBannedNotice {
                    player_name,
                }
            }
            ChatNotify::PlayerAlreadyMemberNotice => {
                // player: Guid
                let player = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerAlreadyMemberNotice {
                    player,
                }
            }
            ChatNotify::InviteNotice => {
                // player: Guid
                let player = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::InviteNotice {
                    player,
                }
            }
            ChatNotify::InviteWrongFactionNotice => SMSG_CHANNEL_NOTIFY_ChatNotify::InviteWrongFactionNotice,
            ChatNotify::WrongFactionNotice => SMSG_CHANNEL_NOTIFY_ChatNotify::WrongFactionNotice,
            ChatNotify::InvalidNameNotice => SMSG_CHANNEL_NOTIFY_ChatNotify::InvalidNameNotice,
            ChatNotify::NotModeratedNotice => SMSG_CHANNEL_NOTIFY_ChatNotify::NotModeratedNotice,
            ChatNotify::PlayerInvitedNotice => {
                // player_name: CString
                let player_name = {
                    let player_name = crate::util::read_c_string_to_vec(&mut r)?;
                    String::from_utf8(player_name)?
                };

                SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerInvitedNotice {
                    player_name,
                }
            }
            ChatNotify::PlayerInviteBannedNotice => {
                // player_name: CString
                let player_name = {
                    let player_name = crate::util::read_c_string_to_vec(&mut r)?;
                    String::from_utf8(player_name)?
                };

                SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerInviteBannedNotice {
                    player_name,
                }
            }
            ChatNotify::ThrottledNotice => SMSG_CHANNEL_NOTIFY_ChatNotify::ThrottledNotice,
            ChatNotify::NotInAreaNotice => SMSG_CHANNEL_NOTIFY_ChatNotify::NotInAreaNotice,
            ChatNotify::NotInLfgNotice => SMSG_CHANNEL_NOTIFY_ChatNotify::NotInLfgNotice,
            ChatNotify::VoiceOnNotice => {
                // player: Guid
                let player = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::VoiceOnNotice {
                    player,
                }
            }
            ChatNotify::VoiceOffNotice => {
                // player: Guid
                let player = crate::util::read_guid(&mut r)?;

                SMSG_CHANNEL_NOTIFY_ChatNotify::VoiceOffNotice {
                    player,
                }
            }
        };

        Ok(Self {
            notify_type: notify_type_if,
            channel_name,
        })
    }

}

impl crate::Message for SMSG_CHANNEL_NOTIFY {
    const OPCODE: u32 = 0x0099;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_CHANNEL_NOTIFY"
    }

    #[cfg(feature = "print-testcase")]
    fn to_test_case_string(&self) -> Option<String> {
        use std::fmt::Write;
        use crate::traits::Message;

        let mut s = String::new();

        writeln!(s, "test SMSG_CHANNEL_NOTIFY {{").unwrap();
        // Members
        writeln!(s, "    notify_type = {};", ChatNotify::try_from(self.notify_type.as_int()).unwrap().as_test_case_value()).unwrap();
        writeln!(s, "    channel_name = \"{}\";", self.channel_name).unwrap();
        match &self.notify_type {
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::JoinedNotice {
                player,
            } => {
                writeln!(s, "    player = {};", player.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::LeftNotice {
                player,
            } => {
                writeln!(s, "    player = {};", player.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::YouJoinedNotice {
                channel_flags,
                channel_id,
                channel_index,
            } => {
                writeln!(s, "    channel_flags = {};", channel_flags.as_test_case_value()).unwrap();
                writeln!(s, "    channel_id = {};", channel_id).unwrap();
                writeln!(s, "    channel_index = {};", channel_index).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::YouLeftNotice {
                left_channel_id,
                suspended,
            } => {
                writeln!(s, "    left_channel_id = {};", left_channel_id).unwrap();
                writeln!(s, "    suspended = {};", if *suspended { "TRUE" } else { "FALSE" }).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PasswordChangedNotice {
                player,
            } => {
                writeln!(s, "    player = {};", player.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::OwnerChangedNotice {
                player,
            } => {
                writeln!(s, "    player = {};", player.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerNotFoundNotice {
                player_name,
            } => {
                writeln!(s, "    player_name = \"{}\";", player_name).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::ChannelOwnerNotice {
                owner_name,
            } => {
                writeln!(s, "    owner_name = \"{}\";", owner_name).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::ModeChangeNotice {
                changed_player,
                new_flags,
                old_flags,
            } => {
                writeln!(s, "    changed_player = {};", changed_player.guid()).unwrap();
                writeln!(s, "    old_flags = {};", old_flags.as_test_case_value()).unwrap();
                writeln!(s, "    new_flags = {};", new_flags.as_test_case_value()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::AnnouncementsOnNotice {
                player,
            } => {
                writeln!(s, "    player = {};", player.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::AnnouncementsOffNotice {
                player,
            } => {
                writeln!(s, "    player = {};", player.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::ModerationOnNotice {
                player,
            } => {
                writeln!(s, "    player = {};", player.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::ModerationOffNotice {
                player,
            } => {
                writeln!(s, "    player = {};", player.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerKickedNotice {
                source,
                target,
            } => {
                writeln!(s, "    target = {};", target.guid()).unwrap();
                writeln!(s, "    source = {};", source.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerBannedNotice {
                source,
                target,
            } => {
                writeln!(s, "    target = {};", target.guid()).unwrap();
                writeln!(s, "    source = {};", source.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerUnbannedNotice {
                source,
                target,
            } => {
                writeln!(s, "    target = {};", target.guid()).unwrap();
                writeln!(s, "    source = {};", source.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerNotBannedNotice {
                player_name,
            } => {
                writeln!(s, "    player_name = \"{}\";", player_name).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerAlreadyMemberNotice {
                player,
            } => {
                writeln!(s, "    player = {};", player.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::InviteNotice {
                player,
            } => {
                writeln!(s, "    player = {};", player.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerInvitedNotice {
                player_name,
            } => {
                writeln!(s, "    player_name = \"{}\";", player_name).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerInviteBannedNotice {
                player_name,
            } => {
                writeln!(s, "    player_name = \"{}\";", player_name).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::VoiceOnNotice {
                player,
            } => {
                writeln!(s, "    player = {};", player.guid()).unwrap();
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::VoiceOffNotice {
                player,
            } => {
                writeln!(s, "    player = {};", player.guid()).unwrap();
            }
            _ => {}
        }


        writeln!(s, "}} [").unwrap();

        let [a, b] = (u16::try_from(self.size() + 2).unwrap()).to_be_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* size */").unwrap();
        let [a, b] = 153_u16.to_le_bytes();
        writeln!(s, "    {a:#04X}, {b:#04X}, /* opcode */").unwrap();
        let mut bytes: Vec<u8> = Vec::new();
        self.write_into_vec(&mut bytes).unwrap();
        let mut bytes = bytes.into_iter();

        crate::util::write_bytes(&mut s, &mut bytes, 1, "notify_type", "    ");
        crate::util::write_bytes(&mut s, &mut bytes, self.channel_name.len() + 1, "channel_name", "    ");
        match &self.notify_type {
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::JoinedNotice {
                player,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "player", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::LeftNotice {
                player,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "player", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::YouJoinedNotice {
                channel_flags,
                channel_id,
                channel_index,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 1, "channel_flags", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "channel_id", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 4, "channel_index", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::YouLeftNotice {
                left_channel_id,
                suspended,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 4, "left_channel_id", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 1, "suspended", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PasswordChangedNotice {
                player,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "player", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::OwnerChangedNotice {
                player,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "player", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerNotFoundNotice {
                player_name,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, player_name.len() + 1, "player_name", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::ChannelOwnerNotice {
                owner_name,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, owner_name.len() + 1, "owner_name", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::ModeChangeNotice {
                changed_player,
                new_flags,
                old_flags,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "changed_player", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 1, "old_flags", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 1, "new_flags", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::AnnouncementsOnNotice {
                player,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "player", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::AnnouncementsOffNotice {
                player,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "player", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::ModerationOnNotice {
                player,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "player", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::ModerationOffNotice {
                player,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "player", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerKickedNotice {
                source,
                target,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "target", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 8, "source", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerBannedNotice {
                source,
                target,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "target", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 8, "source", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerUnbannedNotice {
                source,
                target,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "target", "    ");
                crate::util::write_bytes(&mut s, &mut bytes, 8, "source", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerNotBannedNotice {
                player_name,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, player_name.len() + 1, "player_name", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerAlreadyMemberNotice {
                player,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "player", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::InviteNotice {
                player,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "player", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerInvitedNotice {
                player_name,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, player_name.len() + 1, "player_name", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerInviteBannedNotice {
                player_name,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, player_name.len() + 1, "player_name", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::VoiceOnNotice {
                player,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "player", "    ");
            }
            crate::shared::smsg_channel_notify_tbc_wrath::SMSG_CHANNEL_NOTIFY_ChatNotify::VoiceOffNotice {
                player,
            } => {
                crate::util::write_bytes(&mut s, &mut bytes, 8, "player", "    ");
            }
            _ => {}
        }



        writeln!(s, "] {{").unwrap();
        writeln!(s, "    versions = \"{}\";", std::env::var("WOWM_TEST_CASE_WORLD_VERSION").unwrap_or("2.4.3 3".to_string())).unwrap();
        writeln!(s, "}}\n").unwrap();

        Some(s)
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // notify_type: ChatNotify
        w.write_all(&(self.notify_type.as_int().to_le_bytes()))?;

        // channel_name: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.channel_name.as_bytes().iter().next_back(), Some(&0_u8), "String `channel_name` must not be null-terminated.");
        w.write_all(self.channel_name.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        match &self.notify_type {
            SMSG_CHANNEL_NOTIFY_ChatNotify::JoinedNotice {
                player,
            } => {
                // player: Guid
                w.write_all(&player.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::LeftNotice {
                player,
            } => {
                // player: Guid
                w.write_all(&player.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::YouJoinedNotice {
                channel_flags,
                channel_id,
                channel_index,
            } => {
                // channel_flags: ChannelFlags
                w.write_all(&(channel_flags.as_int().to_le_bytes()))?;

                // channel_id: u32
                w.write_all(&channel_id.to_le_bytes())?;

                // channel_index: u32
                w.write_all(&channel_index.to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::YouLeftNotice {
                left_channel_id,
                suspended,
            } => {
                // left_channel_id: u32
                w.write_all(&left_channel_id.to_le_bytes())?;

                // suspended: Bool
                w.write_all(u8::from(*suspended).to_le_bytes().as_slice())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::PasswordChangedNotice {
                player,
            } => {
                // player: Guid
                w.write_all(&player.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::OwnerChangedNotice {
                player,
            } => {
                // player: Guid
                w.write_all(&player.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerNotFoundNotice {
                player_name,
            } => {
                // player_name: CString
                // TODO: Guard against strings that are already null-terminated
                assert_ne!(player_name.as_bytes().iter().next_back(), Some(&0_u8), "String `player_name` must not be null-terminated.");
                w.write_all(player_name.as_bytes())?;
                // Null terminator
                w.write_all(&[0])?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::ChannelOwnerNotice {
                owner_name,
            } => {
                // owner_name: CString
                // TODO: Guard against strings that are already null-terminated
                assert_ne!(owner_name.as_bytes().iter().next_back(), Some(&0_u8), "String `owner_name` must not be null-terminated.");
                w.write_all(owner_name.as_bytes())?;
                // Null terminator
                w.write_all(&[0])?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::ModeChangeNotice {
                changed_player,
                new_flags,
                old_flags,
            } => {
                // changed_player: Guid
                w.write_all(&changed_player.guid().to_le_bytes())?;

                // old_flags: ChannelMemberFlags
                w.write_all(&(old_flags.as_int().to_le_bytes()))?;

                // new_flags: ChannelMemberFlags
                w.write_all(&(new_flags.as_int().to_le_bytes()))?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::AnnouncementsOnNotice {
                player,
            } => {
                // player: Guid
                w.write_all(&player.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::AnnouncementsOffNotice {
                player,
            } => {
                // player: Guid
                w.write_all(&player.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::ModerationOnNotice {
                player,
            } => {
                // player: Guid
                w.write_all(&player.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::ModerationOffNotice {
                player,
            } => {
                // player: Guid
                w.write_all(&player.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerKickedNotice {
                source,
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

                // source: Guid
                w.write_all(&source.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerBannedNotice {
                source,
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

                // source: Guid
                w.write_all(&source.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerUnbannedNotice {
                source,
                target,
            } => {
                // target: Guid
                w.write_all(&target.guid().to_le_bytes())?;

                // source: Guid
                w.write_all(&source.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerNotBannedNotice {
                player_name,
            } => {
                // player_name: CString
                // TODO: Guard against strings that are already null-terminated
                assert_ne!(player_name.as_bytes().iter().next_back(), Some(&0_u8), "String `player_name` must not be null-terminated.");
                w.write_all(player_name.as_bytes())?;
                // Null terminator
                w.write_all(&[0])?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerAlreadyMemberNotice {
                player,
            } => {
                // player: Guid
                w.write_all(&player.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::InviteNotice {
                player,
            } => {
                // player: Guid
                w.write_all(&player.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerInvitedNotice {
                player_name,
            } => {
                // player_name: CString
                // TODO: Guard against strings that are already null-terminated
                assert_ne!(player_name.as_bytes().iter().next_back(), Some(&0_u8), "String `player_name` must not be null-terminated.");
                w.write_all(player_name.as_bytes())?;
                // Null terminator
                w.write_all(&[0])?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::PlayerInviteBannedNotice {
                player_name,
            } => {
                // player_name: CString
                // TODO: Guard against strings that are already null-terminated
                assert_ne!(player_name.as_bytes().iter().next_back(), Some(&0_u8), "String `player_name` must not be null-terminated.");
                w.write_all(player_name.as_bytes())?;
                // Null terminator
                w.write_all(&[0])?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::VoiceOnNotice {
                player,
            } => {
                // player: Guid
                w.write_all(&player.guid().to_le_bytes())?;

            }
            SMSG_CHANNEL_NOTIFY_ChatNotify::VoiceOffNotice {
                player,
            } => {
                // player: Guid
                w.write_all(&player.guid().to_le_bytes())?;

            }
            _ => {}
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(153, "SMSG_CHANNEL_NOTIFY", body_size, a))
    }

}

#[cfg(feature = "tbc")]
impl crate::tbc::ServerMessage for SMSG_CHANNEL_NOTIFY {}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_CHANNEL_NOTIFY {}

impl SMSG_CHANNEL_NOTIFY {
    pub(crate) fn size(&self) -> usize {
        self.notify_type.size() // notify_type: SMSG_CHANNEL_NOTIFY_ChatNotify
        + self.channel_name.len() + 1 // channel_name: CString
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SMSG_CHANNEL_NOTIFY_ChatNotify {
    JoinedNotice {
        player: Guid,
    },
    LeftNotice {
        player: Guid,
    },
    YouJoinedNotice {
        channel_flags: ChannelFlags,
        channel_id: u32,
        channel_index: u32,
    },
    YouLeftNotice {
        left_channel_id: u32,
        suspended: bool,
    },
    WrongPasswordNotice,
    NotMemberNotice,
    NotModeratorNotice,
    PasswordChangedNotice {
        player: Guid,
    },
    OwnerChangedNotice {
        player: Guid,
    },
    PlayerNotFoundNotice {
        player_name: String,
    },
    NotOwnerNotice,
    ChannelOwnerNotice {
        owner_name: String,
    },
    ModeChangeNotice {
        changed_player: Guid,
        new_flags: ChannelMemberFlags,
        old_flags: ChannelMemberFlags,
    },
    AnnouncementsOnNotice {
        player: Guid,
    },
    AnnouncementsOffNotice {
        player: Guid,
    },
    ModerationOnNotice {
        player: Guid,
    },
    ModerationOffNotice {
        player: Guid,
    },
    MutedNotice,
    PlayerKickedNotice {
        source: Guid,
        target: Guid,
    },
    BannedNotice,
    PlayerBannedNotice {
        source: Guid,
        target: Guid,
    },
    PlayerUnbannedNotice {
        source: Guid,
        target: Guid,
    },
    PlayerNotBannedNotice {
        player_name: String,
    },
    PlayerAlreadyMemberNotice {
        player: Guid,
    },
    InviteNotice {
        player: Guid,
    },
    InviteWrongFactionNotice,
    WrongFactionNotice,
    InvalidNameNotice,
    NotModeratedNotice,
    PlayerInvitedNotice {
        player_name: String,
    },
    PlayerInviteBannedNotice {
        player_name: String,
    },
    ThrottledNotice,
    NotInAreaNotice,
    NotInLfgNotice,
    VoiceOnNotice {
        player: Guid,
    },
    VoiceOffNotice {
        player: Guid,
    },
}

impl Default for SMSG_CHANNEL_NOTIFY_ChatNotify {
    fn default() -> Self {
        // First enumerator without any fields
        Self::WrongPasswordNotice
    }
}

impl SMSG_CHANNEL_NOTIFY_ChatNotify {
    pub(crate) const fn as_int(&self) -> u8 {
        match self {
            Self::JoinedNotice { .. } => 0,
            Self::LeftNotice { .. } => 1,
            Self::YouJoinedNotice { .. } => 2,
            Self::YouLeftNotice { .. } => 3,
            Self::WrongPasswordNotice => 4,
            Self::NotMemberNotice => 5,
            Self::NotModeratorNotice => 6,
            Self::PasswordChangedNotice { .. } => 7,
            Self::OwnerChangedNotice { .. } => 8,
            Self::PlayerNotFoundNotice { .. } => 9,
            Self::NotOwnerNotice => 10,
            Self::ChannelOwnerNotice { .. } => 11,
            Self::ModeChangeNotice { .. } => 12,
            Self::AnnouncementsOnNotice { .. } => 13,
            Self::AnnouncementsOffNotice { .. } => 14,
            Self::ModerationOnNotice { .. } => 15,
            Self::ModerationOffNotice { .. } => 16,
            Self::MutedNotice => 17,
            Self::PlayerKickedNotice { .. } => 18,
            Self::BannedNotice => 19,
            Self::PlayerBannedNotice { .. } => 20,
            Self::PlayerUnbannedNotice { .. } => 21,
            Self::PlayerNotBannedNotice { .. } => 22,
            Self::PlayerAlreadyMemberNotice { .. } => 23,
            Self::InviteNotice { .. } => 24,
            Self::InviteWrongFactionNotice => 25,
            Self::WrongFactionNotice => 26,
            Self::InvalidNameNotice => 27,
            Self::NotModeratedNotice => 28,
            Self::PlayerInvitedNotice { .. } => 29,
            Self::PlayerInviteBannedNotice { .. } => 30,
            Self::ThrottledNotice => 31,
            Self::NotInAreaNotice => 32,
            Self::NotInLfgNotice => 33,
            Self::VoiceOnNotice { .. } => 34,
            Self::VoiceOffNotice { .. } => 35,
        }
    }

}

impl std::fmt::Display for SMSG_CHANNEL_NOTIFY_ChatNotify {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::JoinedNotice{ .. } => f.write_str("JoinedNotice"),
            Self::LeftNotice{ .. } => f.write_str("LeftNotice"),
            Self::YouJoinedNotice{ .. } => f.write_str("YouJoinedNotice"),
            Self::YouLeftNotice{ .. } => f.write_str("YouLeftNotice"),
            Self::WrongPasswordNotice => f.write_str("WrongPasswordNotice"),
            Self::NotMemberNotice => f.write_str("NotMemberNotice"),
            Self::NotModeratorNotice => f.write_str("NotModeratorNotice"),
            Self::PasswordChangedNotice{ .. } => f.write_str("PasswordChangedNotice"),
            Self::OwnerChangedNotice{ .. } => f.write_str("OwnerChangedNotice"),
            Self::PlayerNotFoundNotice{ .. } => f.write_str("PlayerNotFoundNotice"),
            Self::NotOwnerNotice => f.write_str("NotOwnerNotice"),
            Self::ChannelOwnerNotice{ .. } => f.write_str("ChannelOwnerNotice"),
            Self::ModeChangeNotice{ .. } => f.write_str("ModeChangeNotice"),
            Self::AnnouncementsOnNotice{ .. } => f.write_str("AnnouncementsOnNotice"),
            Self::AnnouncementsOffNotice{ .. } => f.write_str("AnnouncementsOffNotice"),
            Self::ModerationOnNotice{ .. } => f.write_str("ModerationOnNotice"),
            Self::ModerationOffNotice{ .. } => f.write_str("ModerationOffNotice"),
            Self::MutedNotice => f.write_str("MutedNotice"),
            Self::PlayerKickedNotice{ .. } => f.write_str("PlayerKickedNotice"),
            Self::BannedNotice => f.write_str("BannedNotice"),
            Self::PlayerBannedNotice{ .. } => f.write_str("PlayerBannedNotice"),
            Self::PlayerUnbannedNotice{ .. } => f.write_str("PlayerUnbannedNotice"),
            Self::PlayerNotBannedNotice{ .. } => f.write_str("PlayerNotBannedNotice"),
            Self::PlayerAlreadyMemberNotice{ .. } => f.write_str("PlayerAlreadyMemberNotice"),
            Self::InviteNotice{ .. } => f.write_str("InviteNotice"),
            Self::InviteWrongFactionNotice => f.write_str("InviteWrongFactionNotice"),
            Self::WrongFactionNotice => f.write_str("WrongFactionNotice"),
            Self::InvalidNameNotice => f.write_str("InvalidNameNotice"),
            Self::NotModeratedNotice => f.write_str("NotModeratedNotice"),
            Self::PlayerInvitedNotice{ .. } => f.write_str("PlayerInvitedNotice"),
            Self::PlayerInviteBannedNotice{ .. } => f.write_str("PlayerInviteBannedNotice"),
            Self::ThrottledNotice => f.write_str("ThrottledNotice"),
            Self::NotInAreaNotice => f.write_str("NotInAreaNotice"),
            Self::NotInLfgNotice => f.write_str("NotInLfgNotice"),
            Self::VoiceOnNotice{ .. } => f.write_str("VoiceOnNotice"),
            Self::VoiceOffNotice{ .. } => f.write_str("VoiceOffNotice"),
        }
    }
}

impl SMSG_CHANNEL_NOTIFY_ChatNotify {
    pub(crate) fn size(&self) -> usize {
        match self {
            Self::JoinedNotice {
                ..
            } => {
                1
                + 8 // player: Guid
            }
            Self::LeftNotice {
                ..
            } => {
                1
                + 8 // player: Guid
            }
            Self::YouJoinedNotice {
                ..
            } => {
                1
                + 1 // channel_flags: ChannelFlags
                + 4 // channel_id: u32
                + 4 // channel_index: u32
            }
            Self::YouLeftNotice {
                ..
            } => {
                1
                + 4 // left_channel_id: u32
                + 1 // suspended: Bool
            }
            Self::PasswordChangedNotice {
                ..
            } => {
                1
                + 8 // player: Guid
            }
            Self::OwnerChangedNotice {
                ..
            } => {
                1
                + 8 // player: Guid
            }
            Self::PlayerNotFoundNotice {
                player_name,
            } => {
                1
                + player_name.len() + 1 // player_name: CString
            }
            Self::ChannelOwnerNotice {
                owner_name,
            } => {
                1
                + owner_name.len() + 1 // owner_name: CString
            }
            Self::ModeChangeNotice {
                ..
            } => {
                1
                + 8 // changed_player: Guid
                + 1 // new_flags: ChannelMemberFlags
                + 1 // old_flags: ChannelMemberFlags
            }
            Self::AnnouncementsOnNotice {
                ..
            } => {
                1
                + 8 // player: Guid
            }
            Self::AnnouncementsOffNotice {
                ..
            } => {
                1
                + 8 // player: Guid
            }
            Self::ModerationOnNotice {
                ..
            } => {
                1
                + 8 // player: Guid
            }
            Self::ModerationOffNotice {
                ..
            } => {
                1
                + 8 // player: Guid
            }
            Self::PlayerKickedNotice {
                ..
            } => {
                1
                + 8 // source: Guid
                + 8 // target: Guid
            }
            Self::PlayerBannedNotice {
                ..
            } => {
                1
                + 8 // source: Guid
                + 8 // target: Guid
            }
            Self::PlayerUnbannedNotice {
                ..
            } => {
                1
                + 8 // source: Guid
                + 8 // target: Guid
            }
            Self::PlayerNotBannedNotice {
                player_name,
            } => {
                1
                + player_name.len() + 1 // player_name: CString
            }
            Self::PlayerAlreadyMemberNotice {
                ..
            } => {
                1
                + 8 // player: Guid
            }
            Self::InviteNotice {
                ..
            } => {
                1
                + 8 // player: Guid
            }
            Self::PlayerInvitedNotice {
                player_name,
            } => {
                1
                + player_name.len() + 1 // player_name: CString
            }
            Self::PlayerInviteBannedNotice {
                player_name,
            } => {
                1
                + player_name.len() + 1 // player_name: CString
            }
            Self::VoiceOnNotice {
                ..
            } => {
                1
                + 8 // player: Guid
            }
            Self::VoiceOffNotice {
                ..
            } => {
                1
                + 8 // player: Guid
            }
            _ => 1,
        }
    }
}

