use crate::file_info::FileInfo;
use crate::parser::types::tags::ObjectTags;

#[allow(dead_code)]
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ParsedMap {
    pub(crate) name: String,
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) arms: Vec<ParsedMapArm>,
    pub(crate) tags: ObjectTags,
    pub(crate) file_info: FileInfo,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ParsedMapArm {
    patterns: ParsedMapPatterns,
    value: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum ParsedMapPatterns {
    Wildcard,
    Patterns(Vec<String>),
}

impl ParsedMapArm {
    pub(crate) fn new(patterns: ParsedMapPatterns, value: String) -> Self {
        Self { patterns, value }
    }
}

impl ParsedMap {
    pub(crate) fn new(
        name: String,
        from: String,
        to: String,
        arms: Vec<ParsedMapArm>,
        tags: ObjectTags,
        file_info: FileInfo,
    ) -> Self {
        Self {
            name,
            from,
            to,
            arms,
            tags,
            file_info,
        }
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn tags(&self) -> &ObjectTags {
        &self.tags
    }

    pub(crate) fn file_info(&self) -> &FileInfo {
        &self.file_info
    }
}
