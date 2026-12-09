use std::io::{Read, Write};

use crate::vanilla::{
    Language, NpcTextUpdateEmote,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/gossip/smsg_npc_text_update.wowm:1`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/gossip/smsg_npc_text_update.wowm#L1):
/// ```text
/// struct NpcTextUpdate {
///     f32 probability;
///     CString male_text;
///     CString female_text;
///     Language language;
///     NpcTextUpdateEmote[3] emotes;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct NpcTextUpdate {
    pub probability: f32,
    pub male_text: String,
    pub female_text: String,
    pub language: Language,
    pub emotes: [NpcTextUpdateEmote; 3],
}

impl NpcTextUpdate {
    pub(crate) fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // probability: f32
        w.write_all(&self.probability.to_le_bytes())?;

        // male_text: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.male_text.as_bytes().iter().next_back(), Some(&0_u8), "String `male_text` must not be null-terminated.");
        w.write_all(self.male_text.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // female_text: CString
        // TODO: Guard against strings that are already null-terminated
        assert_ne!(self.female_text.as_bytes().iter().next_back(), Some(&0_u8), "String `female_text` must not be null-terminated.");
        w.write_all(self.female_text.as_bytes())?;
        // Null terminator
        w.write_all(&[0])?;

        // language: Language
        w.write_all(&(self.language.as_int().to_le_bytes()))?;

        // emotes: NpcTextUpdateEmote[3]
        for i in self.emotes.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }
}

impl NpcTextUpdate {
    pub(crate) fn read<R: std::io::Read>(mut r: R) -> Result<Self, crate::errors::ParseErrorKind> {
        // probability: f32
        let probability = crate::util::read_f32_le(&mut r)?;

        // male_text: CString
        let male_text = {
            let male_text = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(male_text)?
        };

        // female_text: CString
        let female_text = {
            let female_text = crate::util::read_c_string_to_vec(&mut r)?;
            String::from_utf8(female_text)?
        };

        // language: Language
        let language = crate::util::read_u32_le(&mut r)?.try_into()?;

        // emotes: NpcTextUpdateEmote[3]
        let emotes = {
            let mut emotes = [NpcTextUpdateEmote::default(); 3];
            for i in emotes.iter_mut() {
                *i = NpcTextUpdateEmote::read(&mut r)?;
            }
            emotes
        };

        Ok(Self {
            probability,
            male_text,
            female_text,
            language,
            emotes,
        })
    }

}

impl NpcTextUpdate {
    pub(crate) fn size(&self) -> usize {
        4 // probability: f32
        + self.male_text.len() + 1 // male_text: CString
        + self.female_text.len() + 1 // female_text: CString
        + 4 // language: Language
        + 3 * 8 // emotes: NpcTextUpdateEmote[3]
    }
}

