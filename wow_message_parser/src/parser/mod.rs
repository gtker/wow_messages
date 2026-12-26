use crate::error_printer;
use crate::file_info::FileInfo;
use crate::parser::types::definer::{DefinerField, DefinerValue};
use crate::parser::types::if_statement::Equation;
use crate::parser::types::parsed::parsed_array::ParsedArray;
use crate::parser::types::parsed::parsed_definer::ParsedDefiner;
use crate::parser::types::parsed::parsed_if_statement::{Condition, ParsedIfStatement};
use crate::parser::types::parsed::parsed_map::{ParsedMap, ParsedMapArm, ParsedMapPatterns};
use crate::parser::types::parsed::parsed_optional::ParsedOptionalStatement;
use crate::parser::types::parsed::parsed_struct_member::{
    ParsedStructMember, ParsedStructMemberDefinition,
};
use crate::parser::types::parsed::parsed_tags::ParsedTags;
use crate::parser::types::parsed::parsed_test_case::{
    ParsedTestCase, ParsedTestCaseMember, ParsedTestValue,
};
use crate::parser::types::parsed::parsed_ty::ParsedType;
use crate::parser::types::IntegerType;
use crate::parser::utility::parse_value;
use crate::rust_printer::DefinerType;
use crate::{ParsedObjects, UNIMPLEMENTED};
use std::fs::read_to_string;
use std::path::Path;
use std::path::PathBuf;
use types::container::ContainerType;
use types::parsed::parsed_container::ParsedContainer;

mod formatter;
pub mod stats;
pub mod types;
pub mod utility;

/// Parses a file, and with `format` set first rewrites it with consistent formatting.
pub(crate) fn parse_file(filename: &Path, format: bool) -> ParsedObjects {
    let mut contents = read_to_string(filename).expect("unable to read file");

    if format {
        let formatted = formatter::format_wowm(&contents, filename);
        if formatted != contents {
            std::fs::write(filename, &formatted).expect("unable to write formatted file");
            contents = formatted;
        }
    }

    parse_contents(&contents, filename)
}

pub(crate) fn apply_tags(
    identifier: &str,
    members: Vec<ParsedStructMember>,
    tags: ParsedTags,
    file_info: FileInfo,
    container_type: ContainerType,
    objects: &mut Vec<ParsedContainer>,
) {
    if tags.paste_versions().next().is_none() {
        objects.push(ParsedContainer::new(
            identifier,
            members,
            tags.into_tags(identifier, &file_info, false),
            container_type,
            file_info,
        ));
    } else {
        for v in tags.paste_versions() {
            let mut tags = tags.clone();
            tags.push_version(v);

            objects.push(ParsedContainer::new(
                identifier,
                members.clone(),
                tags.into_tags(identifier, &file_info, false),
                container_type,
                file_info.clone(),
            ));
        }
    }
}

pub(crate) fn unimplemented_member() -> ParsedStructMember {
    ParsedStructMember::Definition(Box::new(ParsedStructMemberDefinition::new(
        UNIMPLEMENTED,
        ParsedType::Array(ParsedArray::new_unimplemented()),
        None,
        ParsedTags::new().into_member_tags(),
    )))
}

pub(crate) fn parse_contents(contents: &str, filename: &Path) -> ParsedObjects {
    let tokens = tokenize(contents, filename);
    let mut parser = Parser {
        src: contents,
        tokens,
        pos: 0,
        path: filename.to_path_buf(),
        line_starts: line_starts(contents),
        commands: ParsedTags::new(),
    };

    parser.parse_commands();
    parser.parse_statements()
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum TokenTy {
    HashMark,
    Dash,
    SemiColon,
    Comma,
    Colon,
    OpenParens,
    ClosingParens,
    OpenCurly,
    ClosingCurly,
    OpenSquareBracket,
    ClosingSquareBracket,
    Equals,
    DoubleEquals,
    NotEquals,
    BitwiseAnd,
    BitwiseOr,
    Or,
    RArrow,
    Struct,
    CLogin,
    SLogin,
    SMsg,
    CMsg,
    Msg,
    Enum,
    Flag,
    Test,
    Map,
    To,
    If,
    Else,
    Optional,
    Unimplemented,
    /// `self.size`
    SelfSize,
    /// Identifiers and numbers.
    Identifier,
    /// `"text"`
    String,
    /// `/// text`
    DescriptiveComment,
    /// `/* text */`. Only produced by [`tokenize_with_comments`].
    BlockComment,
}

impl TokenTy {
    fn keyword(s: &str) -> Option<Self> {
        Some(match s {
            "struct" => Self::Struct,
            "clogin" => Self::CLogin,
            "slogin" => Self::SLogin,
            "smsg" => Self::SMsg,
            "cmsg" => Self::CMsg,
            "msg" => Self::Msg,
            "enum" => Self::Enum,
            "flag" => Self::Flag,
            "test" => Self::Test,
            "map" => Self::Map,
            "to" => Self::To,
            "if" => Self::If,
            "else" => Self::Else,
            "optional" => Self::Optional,
            "unimplemented" => Self::Unimplemented,
            "self.size" => Self::SelfSize,
            _ => return None,
        })
    }

    fn is_keyword(self) -> bool {
        matches!(
            self,
            Self::Struct
                | Self::CLogin
                | Self::SLogin
                | Self::SMsg
                | Self::CMsg
                | Self::Msg
                | Self::Enum
                | Self::Flag
                | Self::Test
                | Self::Map
                | Self::To
                | Self::If
                | Self::Else
                | Self::Optional
                | Self::Unimplemented
        )
    }

    /// Keywords are only reserved at the start of a statement, so they are also valid
    /// wherever an identifier is expected, like a member named `flag`.
    fn matches(self, wanted: Self) -> bool {
        self == wanted || (wanted == Self::Identifier && self.is_keyword())
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct Token {
    ty: TokenTy,
    /// Byte offset of first character.
    start: usize,
    /// Byte offset after the last character.
    end: usize,
}

fn is_word_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn tokenize(src: &str, filename: &Path) -> Vec<Token> {
    let mut tokens = tokenize_with_comments(src, filename);
    tokens.retain(|t| t.ty != TokenTy::BlockComment);
    tokens
}

fn tokenize_with_comments(src: &str, filename: &Path) -> Vec<Token> {
    let bytes = src.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;

    let line = |offset: usize| src[..offset].matches('\n').count() + 1;
    let fail = |offset: usize, msg: &str| -> ! {
        panic!("{msg} at {}:{}", filename.display(), line(offset));
    };

    while i < bytes.len() {
        let b = bytes[i];
        let start = i;

        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }

        let next = bytes.get(i + 1).copied();

        let (ty, len) = match (b, next) {
            (b'/', Some(b'*')) => match src[i + 2..].find("*/") {
                Some(e) => (TokenTy::BlockComment, e + 4),
                None => fail(start, "unterminated comment"),
            },
            (b'/', Some(b'/')) if bytes.get(i + 2) == Some(&b'/') => {
                let end = src[i..].find('\n').map_or(src.len(), |e| i + e);
                (TokenTy::DescriptiveComment, end - i)
            }
            (b'"', _) => match src[i + 1..].find('"') {
                Some(e) => (TokenTy::String, e + 2),
                None => fail(start, "unterminated string"),
            },
            (b'=', Some(b'=')) => (TokenTy::DoubleEquals, 2),
            (b'=', Some(b'>')) => (TokenTy::RArrow, 2),
            (b'!', Some(b'=')) => (TokenTy::NotEquals, 2),
            (b'|', Some(b'|')) => (TokenTy::Or, 2),
            (b'#', _) => (TokenTy::HashMark, 1),
            (b':', _) => (TokenTy::Colon, 1),
            (b';', _) => (TokenTy::SemiColon, 1),
            (b',', _) => (TokenTy::Comma, 1),
            (b'{', _) => (TokenTy::OpenCurly, 1),
            (b'}', _) => (TokenTy::ClosingCurly, 1),
            (b'[', _) => (TokenTy::OpenSquareBracket, 1),
            (b']', _) => (TokenTy::ClosingSquareBracket, 1),
            (b'(', _) => (TokenTy::OpenParens, 1),
            (b')', _) => (TokenTy::ClosingParens, 1),
            (b'=', _) => (TokenTy::Equals, 1),
            (b'&', _) => (TokenTy::BitwiseAnd, 1),
            (b'|', _) => (TokenTy::BitwiseOr, 1),
            (b'-', Some(n)) if !n.is_ascii_digit() => (TokenTy::Dash, 1),
            (b'-', None) => (TokenTy::Dash, 1),
            _ if b == b'-' || is_word_char(b) => {
                let mut end = i + 1;
                while end < bytes.len() {
                    let c = bytes[end];
                    let dot_inside = c == b'.'
                        && is_word_char(bytes[end - 1])
                        && bytes.get(end + 1).is_some_and(|n| is_word_char(*n));
                    if is_word_char(c) || dot_inside {
                        end += 1;
                    } else {
                        break;
                    }
                }
                let ty = TokenTy::keyword(&src[i..end]).unwrap_or(TokenTy::Identifier);
                (ty, end - i)
            }
            _ => fail(
                start,
                &format!("unknown token '{}'", &src[i..].chars().next().unwrap()),
            ),
        };

        tokens.push(Token {
            ty,
            start,
            end: start + len,
        });
        i += len;
    }

    tokens
}

fn line_starts(src: &str) -> Vec<usize> {
    let mut v = vec![0];
    v.extend(src.match_indices('\n').map(|(i, _)| i + 1));
    v
}

type Tags<'a> = Vec<(&'a str, &'a str)>;

enum Member {
    Normal(ParsedStructMember),
    Unimplemented,
}

struct Parser<'a> {
    src: &'a str,
    tokens: Vec<Token>,
    pos: usize,
    path: PathBuf,
    line_starts: Vec<usize>,
    commands: ParsedTags,
}

impl<'a> Parser<'a> {
    fn line_of(&self, offset: usize) -> usize {
        self.line_starts.partition_point(|&s| s <= offset)
    }

    fn fail(&self, msg: &str) -> ! {
        match self.tokens.get(self.pos) {
            Some(t) => panic!(
                "{msg}, found '{}' at {}:{}",
                &self.src[t.start..t.end],
                self.path.display(),
                self.line_of(t.start)
            ),
            None => panic!("{msg}, found end of file in {}", self.path.display()),
        }
    }

    fn text(&self, t: Token) -> &'a str {
        &self.src[t.start..t.end]
    }

    /// Contents of a string token without quotes. Surrounding whitespace is not significant.
    fn string_text(&self, t: Token) -> &'a str {
        self.src[t.start + 1..t.end - 1].trim()
    }

    fn comment_text(&self, t: Token) -> &'a str {
        self.src[t.start + 3..t.end].trim()
    }

    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).copied()
    }

    fn peek_at(&self, n: usize) -> Option<Token> {
        self.tokens.get(self.pos + n).copied()
    }

    fn peek_is(&self, ty: TokenTy) -> bool {
        self.peek().is_some_and(|t| t.ty.matches(ty))
    }

    fn next(&mut self, reason: &str) -> Token {
        match self.peek() {
            Some(t) => {
                self.pos += 1;
                t
            }
            None => self.fail(&format!("unexpected end of file during {reason}")),
        }
    }

    fn expect(&mut self, ty: TokenTy, reason: &str) -> Token {
        if !self.peek_is(ty) {
            self.fail(&format!("expected {ty:?} during {reason}"));
        }
        self.next(reason)
    }

    fn identifier(&mut self, reason: &str) -> &'a str {
        let t = self.expect(TokenTy::Identifier, reason);
        self.text(t)
    }

    /// Identifier, number or string, with quotes preserved.
    fn value(&mut self, reason: &str) -> Token {
        if !self.peek_is(TokenTy::Identifier)
            && !self.peek_is(TokenTy::String)
            && !self.peek_is(TokenTy::SelfSize)
        {
            self.fail(&format!("expected value during {reason}"));
        }
        self.next(reason)
    }

    fn file_info(&self, start: usize, end: usize) -> FileInfo {
        FileInfo::new(self.path.clone(), self.line_of(start), self.line_of(end))
    }

    fn parse_commands(&mut self) {
        let mut tags = ParsedTags::new();

        while self.peek_is(TokenTy::HashMark) {
            self.next("command");
            let command = self.identifier("command");
            if command != "tag_all" {
                self.pos -= 1;
                self.fail("invalid command");
            }

            let key = self.identifier("tag_all");
            let value = self.expect(TokenTy::String, "tag_all");
            let value = self.string_text(value);
            self.expect(TokenTy::SemiColon, "tag_all");

            tags.insert(
                key,
                value,
                "tag_all",
                &FileInfo::new(self.path.clone(), 0, 0),
            );
        }

        self.commands = tags;
    }

    /// End offset of the statement starting at the current token, matching the span of the pest grammar.
    fn statement_end(&self, is_test: bool) -> usize {
        let skip_group = |mut i: usize, open: TokenTy, close: TokenTy| {
            let mut depth = 0;
            while let Some(t) = self.tokens.get(i) {
                i += 1;
                if t.ty == open {
                    depth += 1;
                } else if t.ty == close {
                    depth -= 1;
                    if depth == 0 {
                        return i;
                    }
                }
            }
            panic!("unterminated statement in {}", self.path.display());
        };

        let mut i = self.pos;
        while self
            .tokens
            .get(i)
            .is_some_and(|t| t.ty != TokenTy::OpenCurly)
        {
            i += 1;
        }
        i = skip_group(i, TokenTy::OpenCurly, TokenTy::ClosingCurly);

        if is_test {
            i = skip_group(i, TokenTy::OpenSquareBracket, TokenTy::ClosingSquareBracket);
        }

        let mut has_trailing_tags = false;
        while self
            .tokens
            .get(i)
            .is_some_and(|t| t.ty == TokenTy::OpenCurly)
        {
            i = skip_group(i, TokenTy::OpenCurly, TokenTy::ClosingCurly);
            has_trailing_tags = true;
        }

        let end = self.tokens[i - 1].end;
        if has_trailing_tags {
            return end;
        }

        // The pest grammar has an optional trailing tag block, so the statement
        // also includes the whitespace and comments after it.
        let mut rest = &self.src[end..];
        loop {
            let trimmed = rest.trim_start();
            match trimmed.strip_prefix("/*").and_then(|c| c.split_once("*/")) {
                Some((_, after)) => rest = after,
                None => {
                    rest = trimmed;
                    break;
                }
            }
        }
        self.src.len() - rest.len()
    }

    fn parse_statements(&mut self) -> ParsedObjects {
        let mut enums = Vec::new();
        let mut flags = Vec::new();
        let mut structs = Vec::new();
        let mut messages = Vec::new();
        let mut tests = Vec::new();
        let mut maps = Vec::new();

        let mut comments: Vec<&str> = Vec::new();

        while let Some(t) = self.peek() {
            if t.ty == TokenTy::DescriptiveComment {
                self.pos += 1;
                comments.push(self.comment_text(t));
                continue;
            }

            match t.ty {
                TokenTy::Enum => enums.push(self.parse_definer(&comments, DefinerType::Enum)),
                TokenTy::Flag => flags.push(self.parse_definer(&comments, DefinerType::Flag)),
                TokenTy::Struct => {
                    self.parse_container(&comments, ContainerType::Struct, &mut structs)
                }
                TokenTy::CLogin => {
                    self.parse_container(&comments, ContainerType::CLogin(0), &mut messages)
                }
                TokenTy::SLogin => {
                    self.parse_container(&comments, ContainerType::SLogin(0), &mut messages)
                }
                TokenTy::CMsg => {
                    self.parse_container(&comments, ContainerType::CMsg(0), &mut messages)
                }
                TokenTy::SMsg => {
                    self.parse_container(&comments, ContainerType::SMsg(0), &mut messages)
                }
                TokenTy::Msg => {
                    self.parse_container(&comments, ContainerType::Msg(0), &mut messages)
                }
                TokenTy::Test => tests.push(self.parse_test(&comments)),
                TokenTy::Map => maps.push(self.parse_map()),
                _ => self.fail("invalid start of statement"),
            }
            comments.clear();
        }

        ParsedObjects::new(enums, flags, structs, messages, tests, maps)
    }

    fn parse_map(&mut self) -> ParsedMap {
        let start = self.next("map").start;

        let name = self.identifier("map name").to_string();
        let from = self.identifier("map from type").to_string();
        self.expect(TokenTy::To, "map");
        let to = self.identifier("map to type").to_string();
        self.expect(TokenTy::OpenCurly, "map");

        let mut arms = Vec::new();
        while !self.peek_is(TokenTy::ClosingCurly) {
            let mut names = Vec::new();
            loop {
                let pattern = self.identifier("map pattern");
                if pattern == "_" {
                    if !names.is_empty() || self.peek_is(TokenTy::BitwiseOr) {
                        self.pos -= 1;
                        self.fail("wildcard can not be combined with other patterns");
                    }
                    break;
                }
                names.push(pattern.to_string());

                if self.peek_is(TokenTy::BitwiseOr) {
                    self.next("map pattern");
                } else {
                    break;
                }
            }
            let patterns = if names.is_empty() {
                ParsedMapPatterns::Wildcard
            } else {
                ParsedMapPatterns::Patterns(names)
            };

            self.expect(TokenTy::RArrow, "map arm");
            let value = self.value("map arm");
            let value = self.text(value).to_string();
            arms.push(ParsedMapArm::new(patterns, value));

            if self.peek_is(TokenTy::Comma) {
                self.next("map arm");
            } else if !self.peek_is(TokenTy::ClosingCurly) {
                self.fail("expected Comma or ClosingCurly during map arm");
            }
        }
        let mut end = self.next("map").end;

        let kvs = self.parse_optional_tags_block();
        if kvs.is_some() {
            end = self.tokens[self.pos - 1].end;
        }
        let file_info = self.file_info(start, end);
        let tags = self.parse_object_tags(kvs, &name, &file_info);

        ParsedMap::new(
            name.clone(),
            from,
            to,
            arms,
            tags.into_tags(&name, &file_info, false),
            file_info,
        )
    }

    /// Optional `{ key = "value"; ... }` block. Must be called at a `{`.
    fn parse_tags_block(&mut self) -> Tags<'a> {
        self.expect(TokenTy::OpenCurly, "tags");
        let mut tags = Vec::new();

        loop {
            let key = self.identifier("tags");
            self.expect(TokenTy::Equals, "tags");
            let value = self.expect(TokenTy::String, "tags");
            self.expect(TokenTy::SemiColon, "tags");
            tags.push((key, self.string_text(value)));

            if self.peek_is(TokenTy::ClosingCurly) {
                self.next("tags");
                return tags;
            }
        }
    }

    fn parse_object_tags(
        &self,
        kvs: Option<Tags<'a>>,
        ty_name: &str,
        file_info: &FileInfo,
    ) -> ParsedTags {
        match kvs {
            None => self.commands.clone(),
            Some(kvs) => {
                let mut v = ParsedTags::new();
                for (key, value) in kvs {
                    v.insert(key, value, ty_name, file_info);
                }
                v.append(self.commands.clone(), ty_name, file_info);
                v
            }
        }
    }

    fn parse_optional_tags_block(&mut self) -> Option<Tags<'a>> {
        if self.peek_is(TokenTy::OpenCurly) {
            Some(self.parse_tags_block())
        } else {
            None
        }
    }

    fn parse_definer(&mut self, comments: &[&str], definer_ty: DefinerType) -> ParsedDefiner {
        let file_info = {
            let start = self.peek().unwrap().start;
            self.file_info(start, self.statement_end(false))
        };
        self.next("definer");

        let name = self.identifier("definer name");
        self.expect(TokenTy::Colon, "definer");
        let basic_type = self.identifier("definer type");
        self.expect(TokenTy::OpenCurly, "definer");

        let mut fields = Vec::new();
        while !self.peek_is(TokenTy::ClosingCurly) {
            let mut member_comments = Vec::new();
            while let Some(t) = self.peek() {
                if t.ty != TokenTy::DescriptiveComment {
                    break;
                }
                self.pos += 1;
                member_comments.push(self.comment_text(t));
            }

            let field_name = self.identifier("definer member");
            self.expect(TokenTy::Equals, "definer member");
            let value = self.value("definer member");
            let value = self.text(value);

            let mut kvs = ParsedTags::new();
            if self.peek_is(TokenTy::OpenCurly) {
                for (key, text) in self.parse_tags_block() {
                    kvs.insert(key, text, name, &file_info);
                }
            } else {
                self.expect(TokenTy::SemiColon, "definer member");
            }
            kvs.add_descriptive_comments(&member_comments);

            fields.push(DefinerField::new(
                field_name,
                DefinerValue::from_str(value, name, field_name, &file_info),
                kvs.into_member_tags(),
            ));
        }
        self.expect(TokenTy::ClosingCurly, "definer");

        let extra = self.parse_optional_tags_block();
        while self.peek_is(TokenTy::OpenCurly) {
            self.parse_tags_block();
        }
        let mut extras = self.parse_object_tags(extra, name, &file_info);
        extras.add_descriptive_comments(comments);

        let basic_type = IntegerType::from_str(basic_type, name, &file_info);

        if definer_ty == DefinerType::Flag && basic_type.is_signed() {
            error_printer::flag_with_signed_type(name, &file_info, basic_type);
        }

        ParsedDefiner::new(
            name,
            definer_ty,
            fields,
            basic_type,
            extras.into_tags(name, &file_info, true),
            file_info,
        )
    }

    fn parse_container(
        &mut self,
        comments: &[&str],
        container_type: ContainerType,
        objects: &mut Vec<ParsedContainer>,
    ) {
        let file_info = {
            let start = self.peek().unwrap().start;
            self.file_info(start, self.statement_end(false))
        };
        self.next("container");

        let name = self.identifier("container name");

        let container_type = if container_type == ContainerType::Struct {
            container_type
        } else {
            self.expect(TokenTy::Equals, "container opcode");
            let opcode = self.value("container opcode");
            let Some(v) = parse_value(self.text(opcode)) else {
                self.pos -= 1;
                self.fail("invalid opcode");
            };
            let v = v as u16;
            match container_type {
                ContainerType::Struct => unreachable!(),
                ContainerType::CLogin(_) => ContainerType::CLogin(v),
                ContainerType::SLogin(_) => ContainerType::SLogin(v),
                ContainerType::Msg(_) => ContainerType::Msg(v),
                ContainerType::CMsg(_) => ContainerType::CMsg(v),
                ContainerType::SMsg(_) => ContainerType::SMsg(v),
            }
        };

        self.expect(TokenTy::OpenCurly, "container");
        let members = self.parse_members(name, &file_info);
        self.expect(TokenTy::ClosingCurly, "container");

        let extra = self.parse_optional_tags_block();
        let mut kvs = self.parse_object_tags(extra, name, &file_info);

        if members.iter().any(|m| matches!(m, Member::Unimplemented)) {
            kvs.insert(UNIMPLEMENTED, "true", name, &file_info);
            apply_tags(
                name,
                vec![unimplemented_member()],
                kvs,
                file_info,
                container_type,
                objects,
            );
            return;
        }

        kvs.add_descriptive_comments(comments);

        let members = members
            .into_iter()
            .map(|m| match m {
                Member::Normal(m) => m,
                Member::Unimplemented => unreachable!(),
            })
            .collect();

        apply_tags(name, members, kvs, file_info, container_type, objects);
    }

    /// Parses members up until, but not including, the closing curly bracket.
    fn parse_members(&mut self, ty_name: &str, file_info: &FileInfo) -> Vec<Member> {
        let mut members = Vec::new();
        while !self.peek_is(TokenTy::ClosingCurly) {
            members.push(self.parse_member(ty_name, file_info));
        }
        members
    }

    fn parse_block(&mut self, ty_name: &str, file_info: &FileInfo) -> Vec<ParsedStructMember> {
        self.expect(TokenTy::OpenCurly, "block");
        let members = self.parse_members(ty_name, file_info);
        self.expect(TokenTy::ClosingCurly, "block");

        members
            .into_iter()
            .map(|m| match m {
                Member::Normal(m) => m,
                Member::Unimplemented => panic!(
                    "unimplemented is only valid directly in a container, in {}",
                    self.path.display()
                ),
            })
            .collect()
    }

    fn parse_member(&mut self, ty_name: &str, file_info: &FileInfo) -> Member {
        let mut comments = Vec::new();
        while let Some(t) = self.peek() {
            if t.ty != TokenTy::DescriptiveComment {
                break;
            }
            self.pos += 1;
            comments.push(self.comment_text(t));
        }

        let is_next =
            |p: &Self, n: usize, ty: TokenTy| p.peek_at(n).is_some_and(|t| t.ty.matches(ty));

        if self.peek_is(TokenTy::If) && is_next(self, 1, TokenTy::OpenParens) {
            return Member::Normal(self.parse_if_statement(ty_name, file_info));
        }

        if self.peek_is(TokenTy::Optional)
            && is_next(self, 1, TokenTy::Identifier)
            && is_next(self, 2, TokenTy::OpenCurly)
        {
            self.next("optional");
            let name = self.identifier("optional");
            let members = self.parse_block(ty_name, file_info);
            self.parse_optional_tags_block();

            return Member::Normal(ParsedStructMember::OptionalStatement(
                ParsedOptionalStatement::new(name, members),
            ));
        }

        if self.peek_is(TokenTy::Unimplemented)
            && !is_next(self, 1, TokenTy::Identifier)
            && !is_next(self, 1, TokenTy::OpenSquareBracket)
        {
            self.next("unimplemented");
            return Member::Unimplemented;
        }

        Member::Normal(self.parse_definition(&comments, ty_name, file_info))
    }

    fn parse_definition(
        &mut self,
        comments: &[&str],
        ty_name: &str,
        file_info: &FileInfo,
    ) -> ParsedStructMember {
        let upcast = if self.peek_is(TokenTy::OpenParens) {
            self.next("upcast");
            let ty = self.identifier("upcast type");
            self.expect(TokenTy::ClosingParens, "upcast");
            Some(ty)
        } else {
            None
        };

        let ty_token = self.expect(TokenTy::Identifier, "member type");
        let mut ty_end = ty_token.end;
        if upcast.is_none() && self.peek_is(TokenTy::OpenSquareBracket) {
            self.next("array");
            if !self.peek_is(TokenTy::Identifier)
                && !self.peek_is(TokenTy::String)
                && !self.peek_is(TokenTy::Dash)
            {
                self.fail("invalid array size");
            }
            self.next("array");
            ty_end = self.expect(TokenTy::ClosingSquareBracket, "array").end;
        }
        let ty_str = &self.src[ty_token.start..ty_end];

        let name = self.identifier("member name");

        let mut value = None;
        while self.peek_is(TokenTy::Equals) {
            self.next("member value");
            let v = self.value("member value");
            if value.is_none() {
                value = Some(self.text(v));
            }
        }

        let mut kvs = ParsedTags::new();
        if self.peek_is(TokenTy::OpenCurly) {
            for (key, text) in self.parse_tags_block() {
                kvs.insert(key, text, ty_name, file_info);
            }
        } else {
            self.expect(TokenTy::SemiColon, "member");
        }
        kvs.add_descriptive_comments(comments);

        let container_type = if let Some(upcast) = upcast {
            ParsedType::with_upcast(self.text(ty_token), upcast, ty_name, name, file_info)
        } else {
            ParsedType::from_str(ty_str, kvs.compressed())
        };

        ParsedStructMember::Definition(Box::new(ParsedStructMemberDefinition::new(
            name,
            container_type,
            value.map(|v| v.into()),
            kvs.into_member_tags(),
        )))
    }

    fn parse_if_statement(&mut self, ty_name: &str, file_info: &FileInfo) -> ParsedStructMember {
        self.next("if");
        let (conditions, members) = self.parse_if_body(ty_name, file_info);

        let mut else_ifs = Vec::new();
        let mut else_members = Vec::new();

        while self.peek_is(TokenTy::Else) {
            self.next("else");
            if self.peek_is(TokenTy::If) {
                self.next("else if");
                let (conditions, members) = self.parse_if_body(ty_name, file_info);
                else_ifs.push(ParsedIfStatement::new(
                    conditions[0].value.clone(),
                    Equation::new(&conditions, ty_name, file_info),
                    members,
                    vec![],
                    vec![],
                ));
            } else {
                else_members = self.parse_block(ty_name, file_info);
                break;
            }
        }

        let equation = Equation::new(&conditions, ty_name, file_info);
        ParsedStructMember::IfStatement(ParsedIfStatement::new(
            conditions[0].value.clone(),
            equation,
            members,
            else_ifs,
            else_members,
        ))
    }

    /// Everything after `if` or `else if`.
    fn parse_if_body(
        &mut self,
        ty_name: &str,
        file_info: &FileInfo,
    ) -> (Vec<Condition>, Vec<ParsedStructMember>) {
        self.expect(TokenTy::OpenParens, "if");

        let mut conditions = Vec::new();
        loop {
            let identifier = self.identifier("if condition");

            if !matches!(
                self.peek().map(|t| t.ty),
                Some(TokenTy::DoubleEquals | TokenTy::BitwiseAnd | TokenTy::NotEquals)
            ) {
                self.fail("invalid if operator");
            }
            let operator = self.next("if operator");
            let operator = self.text(operator);

            let value = self.value("if condition");
            conditions.push(Condition::new(
                identifier,
                self.text(value),
                operator.into(),
            ));

            if self.peek_is(TokenTy::Or) {
                self.next("if");
            } else {
                break;
            }
        }
        self.expect(TokenTy::ClosingParens, "if");

        let members = self.parse_block(ty_name, file_info);
        (conditions, members)
    }

    fn parse_test(&mut self, comments: &[&str]) -> ParsedTestCase {
        let file_info = {
            let start = self.peek().unwrap().start;
            self.file_info(start, self.statement_end(true))
        };
        self.next("test");

        let name = self.identifier("test name");
        self.expect(TokenTy::OpenCurly, "test");
        let members = self.parse_test_items(name, &file_info);
        self.expect(TokenTy::ClosingCurly, "test");

        self.expect(TokenTy::OpenSquareBracket, "test bytes");
        let mut raw_bytes = Vec::new();
        while !self.peek_is(TokenTy::ClosingSquareBracket) {
            let v = self.value("test bytes");
            raw_bytes.push(parse_value(self.text(v)).unwrap() as u8);
            if self.peek_is(TokenTy::Comma) {
                self.next("test bytes");
            }
        }
        self.expect(TokenTy::ClosingSquareBracket, "test bytes");

        let extra = self.parse_optional_tags_block();
        let mut kvs = self.parse_object_tags(extra, name, &file_info);
        kvs.add_descriptive_comments(comments);

        ParsedTestCase::new(
            name,
            members,
            raw_bytes,
            kvs.into_tags(name, &file_info, false),
            file_info,
        )
    }

    fn parse_test_items(
        &mut self,
        ty_name: &str,
        file_info: &FileInfo,
    ) -> Vec<ParsedTestCaseMember> {
        let mut items = Vec::new();
        while !self.peek_is(TokenTy::ClosingCurly) {
            items.push(self.parse_test_item(ty_name, file_info));
        }
        items
    }

    fn parse_test_sub_object(
        &mut self,
        ty_name: &str,
        file_info: &FileInfo,
    ) -> Vec<ParsedTestCaseMember> {
        self.expect(TokenTy::OpenCurly, "test sub object");
        let items = self.parse_test_items(ty_name, file_info);
        self.expect(TokenTy::ClosingCurly, "test sub object");
        items
    }

    fn parse_test_item(&mut self, ty_name: &str, file_info: &FileInfo) -> ParsedTestCaseMember {
        let name = self.identifier("test member");
        self.expect(TokenTy::Equals, "test member");

        let value = if self.peek_is(TokenTy::OpenCurly) {
            ParsedTestValue::Multiple(self.parse_test_sub_object(ty_name, file_info))
        } else if self.peek_is(TokenTy::OpenSquareBracket)
            && self.peek_at(1).is_some_and(|t| t.ty == TokenTy::OpenCurly)
        {
            self.next("test array");
            let mut objects = Vec::new();
            while !self.peek_is(TokenTy::ClosingSquareBracket) {
                objects.push(self.parse_test_sub_object(ty_name, file_info));
                if self.peek_is(TokenTy::Comma) {
                    self.next("test array");
                }
            }
            self.expect(TokenTy::ClosingSquareBracket, "test array");
            ParsedTestValue::ArrayOfMultiple(objects)
        } else if self.peek_is(TokenTy::OpenSquareBracket) {
            let start = self.next("test array").start;
            while !self.peek_is(TokenTy::ClosingSquareBracket) {
                self.value("test array");
                if self.peek_is(TokenTy::Comma) {
                    self.next("test array");
                }
            }
            let end = self.next("test array").end;
            ParsedTestValue::Single(self.src[start..end].to_owned())
        } else {
            let start = self.value("test value").start;
            let mut end = self.tokens[self.pos - 1].end;
            while self.peek_is(TokenTy::BitwiseOr) {
                self.next("test value");
                end = self.value("test value").end;
            }
            ParsedTestValue::Single(self.src[start..end].to_owned())
        };

        let kvs = if self.peek_is(TokenTy::OpenCurly) {
            let mut kvs = ParsedTags::new();
            for (key, text) in self.parse_tags_block() {
                kvs.insert(key, text, ty_name, file_info);
            }
            kvs
        } else {
            self.expect(TokenTy::SemiColon, "test member");
            ParsedTags::new()
        };

        ParsedTestCaseMember::new(name, value, kvs.into_member_tags())
    }
}
