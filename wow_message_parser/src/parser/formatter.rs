//! Formatter for `.wowm` files.
//!
//! Works on the token stream so that comments are preserved. The formatter never changes the
//! tokens, only the whitespace between them, which is verified before returning.

use super::{tokenize_with_comments, Token, TokenTy};
use std::path::Path;

const INDENT: &str = "    ";

pub(crate) fn format_wowm(src: &str, filename: &Path) -> String {
    let tokens = tokenize_with_comments(src, filename);
    let formatted = Formatter::new(src, &tokens).format();

    let new_tokens = tokenize_with_comments(&formatted, filename);
    let old = normalized(src, &tokens);
    let new = normalized(&formatted, &new_tokens);
    assert_eq!(
        old,
        new,
        "formatting {} changed the contents of the file, this is a bug in the formatter",
        filename.display()
    );

    formatted
}

/// Token types and text with all insignificant whitespace in comments removed.
fn normalized(src: &str, tokens: &[Token]) -> Vec<(TokenTy, String)> {
    tokens
        .iter()
        .map(|t| {
            let text = &src[t.start..t.end];
            let text = match t.ty {
                TokenTy::DescriptiveComment => text[3..].trim().to_string(),
                TokenTy::BlockComment => text
                    .lines()
                    .map(|l| l.trim())
                    .collect::<Vec<_>>()
                    .join("\n"),
                _ => text.to_string(),
            };
            (t.ty, text)
        })
        .collect()
}

#[derive(Debug, Clone, Copy)]
struct Open {
    ty: TokenTy,
    /// Whether the contents are on their own lines.
    multiline: bool,
    /// The body of a `map` statement, where every pattern and arm gets its own line.
    is_map: bool,
}

struct Formatter<'a> {
    src: &'a str,
    tokens: &'a [Token],
    out: String,
    line_is_empty: bool,
    stack: Vec<Open>,
    /// A line break is required before the next token.
    pending_break: bool,
    prev: Option<Token>,
    /// Last token that was not a comment.
    last_significant: Option<Token>,
    last_was_standalone_comment: bool,
}

impl<'a> Formatter<'a> {
    fn new(src: &'a str, tokens: &'a [Token]) -> Self {
        Self {
            src,
            tokens,
            out: String::new(),
            line_is_empty: true,
            stack: Vec::new(),
            pending_break: false,
            prev: None,
            last_significant: None,
            last_was_standalone_comment: false,
        }
    }

    fn indent(&self) -> usize {
        self.stack.iter().filter(|o| o.multiline).count()
    }

    fn newlines_before(&self, i: usize) -> usize {
        let start = if i == 0 { 0 } else { self.tokens[i - 1].end };
        self.src[start..self.tokens[i].start].matches('\n').count()
    }

    /// Whether the brackets opened by token `open` have any line breaks in them.
    fn spans_lines(&self, open: usize) -> bool {
        let (opener, closer) = match self.tokens[open].ty {
            TokenTy::OpenParens => (TokenTy::OpenParens, TokenTy::ClosingParens),
            _ => (TokenTy::OpenSquareBracket, TokenTy::ClosingSquareBracket),
        };

        let mut depth = 0;
        for t in self.tokens.iter().skip(open) {
            if t.ty == opener {
                depth += 1;
            } else if t.ty == closer {
                depth -= 1;
                if depth == 0 {
                    return self.src[self.tokens[open].end..t.start].contains('\n');
                }
            }
        }
        false
    }

    fn text(&self, t: Token) -> &'a str {
        &self.src[t.start..t.end]
    }

    fn break_line(&mut self, blank_line: bool) {
        if self.out.is_empty() {
            return;
        }
        if !self.line_is_empty {
            self.out.push('\n');
        }
        if blank_line && !self.out.ends_with("\n\n") {
            self.out.push('\n');
        }
        self.line_is_empty = true;
    }

    fn start_line(&mut self, indent: usize) {
        for _ in 0..indent {
            self.out.push_str(INDENT);
        }
        self.line_is_empty = false;
    }

    fn needs_space(&self, tok: Token) -> bool {
        let Some(prev) = self.prev else {
            return false;
        };

        match tok.ty {
            TokenTy::SemiColon
            | TokenTy::Comma
            | TokenTy::ClosingParens
            | TokenTy::ClosingSquareBracket => return false,
            TokenTy::OpenSquareBracket if prev.ty.matches(TokenTy::Identifier) => return false,
            TokenTy::ClosingCurly if prev.ty == TokenTy::OpenCurly => return false,
            // Upcasts are written as `(u32)Type`.
            _ if prev.ty == TokenTy::ClosingParens && tok.ty.matches(TokenTy::Identifier) => {
                return false
            }
            _ => {}
        }

        !matches!(
            prev.ty,
            TokenTy::OpenParens | TokenTy::OpenSquareBracket | TokenTy::HashMark
        )
    }

    fn blank_line_before(&self, i: usize, tok: Token) -> bool {
        if matches!(
            tok.ty,
            TokenTy::ClosingCurly | TokenTy::ClosingSquareBracket
        ) {
            return false;
        }

        if self.stack.is_empty() {
            let Some(last) = self.last_significant else {
                return false;
            };
            if self.last_was_standalone_comment {
                return false;
            }

            let ends_statement = matches!(
                last.ty,
                TokenTy::SemiColon | TokenTy::ClosingCurly | TokenTy::ClosingSquareBracket
            );
            // Commands are allowed to be grouped together.
            let is_command_group = last.ty == TokenTy::SemiColon
                && tok.ty == TokenTy::HashMark
                && self.newlines_before(i) < 2;

            return ends_statement && !is_command_group;
        }

        let after_opener = self
            .prev
            .is_some_and(|p| matches!(p.ty, TokenTy::OpenCurly | TokenTy::OpenSquareBracket));
        let before_closer = matches!(
            tok.ty,
            TokenTy::ClosingCurly | TokenTy::ClosingSquareBracket
        );
        let in_array = self
            .stack
            .last()
            .is_some_and(|o| matches!(o.ty, TokenTy::OpenSquareBracket | TokenTy::OpenParens));

        self.newlines_before(i) >= 2 && !after_opener && !before_closer && !in_array
    }

    fn format(mut self) -> String {
        for i in 0..self.tokens.len() {
            let tok = self.tokens[i];
            let next = self.tokens.get(i + 1).copied();
            let newlines = self.newlines_before(i);

            let closed = match tok.ty {
                TokenTy::ClosingCurly | TokenTy::ClosingSquareBracket | TokenTy::ClosingParens => {
                    self.stack.pop()
                }
                _ => None,
            };

            // Line breaks inside of multiline arrays and conditions are kept.
            let top_is_multiline_array = self.stack.last().is_some_and(|o| {
                matches!(o.ty, TokenTy::OpenSquareBracket | TokenTy::OpenParens) && o.multiline
            });

            let inline_comment =
                tok.ty == TokenTy::BlockComment && newlines == 0 && self.prev.is_some();
            let must_break = match tok.ty {
                TokenTy::DescriptiveComment => true,
                TokenTy::BitwiseOr => self.stack.last().is_some_and(|o| o.is_map),
                TokenTy::BlockComment => !inline_comment,
                TokenTy::ClosingCurly => closed.is_some_and(|o| o.multiline),
                TokenTy::ClosingSquareBracket => closed.is_some_and(|o| o.multiline),
                _ => top_is_multiline_array && newlines > 0,
            };

            // Block comments on the same line as the previous token stay there, even if a
            // line break would otherwise be required.
            let saved_pending = self.pending_break;
            let breaks = if inline_comment {
                false
            } else {
                must_break || self.pending_break
            };

            if breaks {
                let blank = self.blank_line_before(i, tok);
                self.break_line(blank);
            }
            self.pending_break = false;

            if self.line_is_empty {
                self.start_line(self.indent());
            } else if self.needs_space(tok) {
                self.out.push(' ');
            }

            match tok.ty {
                TokenTy::DescriptiveComment => {
                    let text = self.text(tok)[3..].trim();
                    self.out.push_str("///");
                    if !text.is_empty() {
                        self.out.push(' ');
                        self.out.push_str(text);
                    }
                }
                TokenTy::BlockComment => self.push_block_comment(tok),
                _ => {
                    let text = self.text(tok);
                    self.out.push_str(text);
                }
            }

            match tok.ty {
                TokenTy::OpenCurly => {
                    let multiline = next.is_some_and(|n| n.ty != TokenTy::ClosingCurly);
                    let is_map = self.stack.is_empty()
                        && i >= 5
                        && self.tokens[i - 5].ty == TokenTy::Map
                        && self.tokens[i - 2].ty == TokenTy::To;
                    self.stack.push(Open {
                        ty: tok.ty,
                        multiline,
                        is_map,
                    });
                    self.pending_break = multiline;
                }
                TokenTy::OpenSquareBracket => {
                    let multiline = self.spans_lines(i);
                    self.stack.push(Open {
                        ty: tok.ty,
                        multiline,
                        is_map: false,
                    });
                    self.pending_break = multiline;
                }
                TokenTy::OpenParens => {
                    let multiline = self.spans_lines(i);
                    self.stack.push(Open {
                        ty: tok.ty,
                        multiline,
                        is_map: false,
                    });
                }
                TokenTy::SemiColon | TokenTy::DescriptiveComment => self.pending_break = true,
                TokenTy::Comma if self.stack.last().is_some_and(|o| o.is_map) => {
                    self.pending_break = true
                }
                TokenTy::ClosingCurly => {
                    self.pending_break = !next.is_some_and(|n| {
                        matches!(
                            n.ty,
                            TokenTy::OpenCurly
                                | TokenTy::OpenSquareBracket
                                | TokenTy::SemiColon
                                | TokenTy::Comma
                                | TokenTy::Else
                                | TokenTy::ClosingCurly
                                | TokenTy::ClosingSquareBracket
                        )
                    });
                }
                TokenTy::ClosingSquareBracket => {
                    self.pending_break =
                        self.stack.is_empty() && !next.is_some_and(|n| n.ty == TokenTy::OpenCurly);
                }
                TokenTy::BlockComment if inline_comment => self.pending_break = saved_pending,
                TokenTy::BlockComment => self.pending_break = true,
                _ => {}
            }

            self.last_was_standalone_comment = matches!(tok.ty, TokenTy::DescriptiveComment)
                || (tok.ty == TokenTy::BlockComment && !inline_comment);
            if !matches!(tok.ty, TokenTy::DescriptiveComment | TokenTy::BlockComment) {
                self.last_significant = Some(tok);
            }
            self.prev = Some(tok);
        }

        let mut out = self
            .out
            .lines()
            .map(|l| l.trim_end())
            .collect::<Vec<_>>()
            .join("\n");
        out.truncate(out.trim_end().len());
        out.push('\n');
        align_enumerators(&out)
    }

    fn push_block_comment(&mut self, tok: Token) {
        let indent = self.indent();
        let text = self.text(tok);
        let mut lines = text.lines();

        self.out.push_str(lines.next().unwrap().trim_end());
        for line in lines {
            self.out.push('\n');
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            let indent = if line.starts_with("*/") {
                indent
            } else {
                indent + 1
            };
            for _ in 0..indent {
                self.out.push_str(INDENT);
            }
            self.out.push_str(line);
        }
    }
}

/// Aligns the `=` of the enumerators inside every `enum` and `flag` body.
fn align_enumerators(src: &str) -> String {
    let lines = src.lines().collect::<Vec<_>>();
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        out.push(line.to_string());
        i += 1;
        if !((line.starts_with("enum ") || line.starts_with("flag ")) && line.ends_with('{')) {
            continue;
        }

        let start = i;
        while i < lines.len() && !lines[i].starts_with('}') {
            i += 1;
        }

        let enumerator = |l: &str| -> Option<(usize, usize)> {
            let body = l.strip_prefix(INDENT)?;
            let name_len = body.find(" = ")?;
            let name = &body[..name_len];
            (!name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_'))
                .then_some((name_len, INDENT.len() + name_len))
        };
        let width = lines[start..i]
            .iter()
            .filter_map(|l| enumerator(l))
            .map(|(n, _)| n)
            .max()
            .unwrap_or(0);

        for l in &lines[start..i] {
            match enumerator(l) {
                Some((name_len, eq)) => {
                    let (name, rest) = l.split_at(eq);
                    out.push(format!("{name}{}{rest}", " ".repeat(width - name_len)));
                }
                None => out.push(l.to_string()),
            }
        }
    }

    let mut out = out.join("\n");
    out.push('\n');
    out
}
