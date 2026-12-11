//! What acorn takes for a name, a keyword and a reserved word
//! (`identifier.js`), for ECMAScript 2025 module code.

use crate::identifier_tables::{
    ASTRAL_CONTINUE, ASTRAL_START, NON_ASCII_CONTINUE, NON_ASCII_START,
};

fn in_ranges(code: i32, ranges: &[(u16, u16)]) -> bool {
    let Ok(code) = u16::try_from(code) else {
        return false;
    };
    ranges
        .binary_search_by(|&(start, end)| {
            if code < start {
                std::cmp::Ordering::Greater
            } else if code > end {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

fn in_astral_set(code: i32, set: &[u32]) -> bool {
    let code = i64::from(code);
    let mut pos: i64 = 0x10000;
    for pair in set.as_chunks::<2>().0 {
        pos += i64::from(pair[0]);
        if pos > code {
            return false;
        }
        pos += i64::from(pair[1]);
        if pos >= code {
            return true;
        }
    }
    false
}

/// For each ASCII code: bit 0 set when it starts a name, bit 1 when it
/// continues one.
const ASCII_NAME: [u8; 128] = {
    let mut table = [0u8; 128];
    let mut code = 0;
    while code < 128 {
        let c = code as u8;
        let start = c == b'$' || c == b'_' || c.is_ascii_alphabetic();
        let continues = start || c.is_ascii_digit();
        table[code] = (start as u8) | ((continues as u8) << 1);
        code += 1;
    }
    table
};

/// `isIdentifierStart(code, true)`. A `code` below zero is the end of
/// the input.
#[inline]
pub(crate) fn is_identifier_start(code: i32) -> bool {
    if (0..128).contains(&code) {
        return ASCII_NAME[code as usize] & 1 != 0;
    }
    code >= 0 && is_non_ascii_identifier_start(code)
}

#[inline(never)]
fn is_non_ascii_identifier_start(code: i32) -> bool {
    if code <= 0xffff {
        return code >= 0xaa && in_ranges(code, NON_ASCII_START);
    }
    in_astral_set(code, ASTRAL_START)
}

/// `isIdentifierChar(code, true)`.
#[inline]
pub(crate) fn is_identifier_char(code: i32) -> bool {
    if (0..128).contains(&code) {
        return ASCII_NAME[code as usize] & 2 != 0;
    }
    code >= 0 && is_non_ascii_identifier_char(code)
}

#[inline(never)]
fn is_non_ascii_identifier_char(code: i32) -> bool {
    if code <= 0xffff {
        return code >= 0xaa && in_ranges(code, NON_ASCII_CONTINUE);
    }
    in_astral_set(code, ASTRAL_START) || in_astral_set(code, ASTRAL_CONTINUE)
}

/// The words that are never names.
pub(crate) fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "break"
            | "case"
            | "catch"
            | "continue"
            | "debugger"
            | "default"
            | "do"
            | "else"
            | "finally"
            | "for"
            | "function"
            | "if"
            | "return"
            | "switch"
            | "throw"
            | "try"
            | "var"
            | "while"
            | "with"
            | "null"
            | "true"
            | "false"
            | "instanceof"
            | "typeof"
            | "void"
            | "delete"
            | "new"
            | "in"
            | "this"
            | "const"
            | "class"
            | "extends"
            | "export"
            | "import"
            | "super"
    )
}

/// Reserved in a module, strict or not.
pub(crate) fn is_reserved(word: &str) -> bool {
    matches!(word, "enum" | "await")
}

/// Reserved in strict code.
pub(crate) fn is_reserved_strict(word: &str) -> bool {
    is_reserved(word)
        || matches!(
            word,
            "implements"
                | "interface"
                | "let"
                | "package"
                | "private"
                | "protected"
                | "public"
                | "static"
                | "yield"
        )
}

/// Reserved in strict code where a name is bound or assigned to.
pub(crate) fn is_reserved_strict_bind(word: &str) -> bool {
    is_reserved_strict(word) || matches!(word, "eval" | "arguments")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// acorn's own comparisons for codes below 128, which the table
    /// replaces.
    #[test]
    fn the_ascii_table_follows_acorn() {
        for code in -1..128 {
            let start =
                code == 36 || code == 95 || (65..91).contains(&code) || (97..123).contains(&code);
            let continues = start || (48..58).contains(&code);
            assert_eq!(is_identifier_start(code), start, "{code}");
            assert_eq!(is_identifier_char(code), continues, "{code}");
        }
    }
}
