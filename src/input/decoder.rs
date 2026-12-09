/// Key strokes excepted as actions
#[derive(PartialEq, Debug)]
pub(crate) enum Key {
    Char(char),
    Left,
    Right,
    Up,
    Down,
    Tab,
    ShiftTab,
    Enter,
    Esc,
    Delete,
    Backspace,
    PageUp,
    PageDown,
    ScrollUp,
    ScrollDown,
}

pub(crate) struct Decoder {
    /// Remaing bytes of partial key codes
    ///
    /// Not garenteed to recieve complete key codes
    /// each time bytes are decoded
    pending: Vec<u8>,
}

impl Decoder {
    pub(crate) fn new() -> Self {
        Decoder {
            pending: Vec::new(),
        }
    }

    pub(crate) fn feed(&mut self, bytes: &[u8]) -> Vec<Key> {
        /* Pickup left over bytes from previous feed */
        self.pending.extend_from_slice(bytes);
        let mut keys = Vec::new();
        let mut used = 0;

        while used < self.pending.len() {
            let rest = &self.pending[used..];

            /* Isolate begining special/escape sequences */
            match match_key(rest) {
                KeyMatch::Key(key, length) => {
                    keys.push(key);
                    used += length;
                    continue;
                }
                KeyMatch::Ignored => {
                    used += 1;
                    continue;
                }
                KeyMatch::Incomplete => break, // wait for the rest of the sequence
                KeyMatch::NotSpecial => {}
            }

            match decode_char(&rest) {
                Ok((ch,length)) => {
                    keys.push(Key::Char(ch));
                    used += length;
                }
                Err(Utf8Error::Incomplete) => break, // Wait for more data
                Err(_) => {
                    keys.push(Key::Char('\u{FFFD}')); // � Unknown utf marker
                    used += 1; // skip the bad byte, resync on the next
                }
            }
        }

        self.pending.drain(..used); // keep incomplete sequence for next feed
        keys
    }

    /// Emits whatever is pending as keys, for when no more bytes are coming
    pub(crate) fn flush(&mut self) -> Vec<Key> {
        todo!()
    }
}

/// Outcome of matching a special key at the start of the bytes
#[derive(Debug, PartialEq)]
enum KeyMatch {
    Key(Key, usize), // key and bytes used
    Incomplete,      // start of a known sequence, wait for more
    NotSpecial,      // decode as a UTF-8 char
    Ignored,         // control code not implemented
}

/// Special key at the start of `bytes`, codes from `showkey -a`
fn match_key(bytes: &[u8]) -> KeyMatch {
    match bytes {
        /* Known Escape Codes */
        [0x1b, b'[', b'5', b'~', ..] => KeyMatch::Key(Key::PageUp, 4),
        [0x1b, b'[', b'6', b'~', ..] => KeyMatch::Key(Key::PageDown, 4),
        [0x1b, b'[', b'3', b'~', ..] => KeyMatch::Key(Key::Delete, 4),
        [0x1b, b'[', b'A', ..] => KeyMatch::Key(Key::Up, 3),
        [0x1b, b'[', b'B', ..] => KeyMatch::Key(Key::Down, 3),
        [0x1b, b'[', b'C', ..] => KeyMatch::Key(Key::Right, 3),
        [0x1b, b'[', b'D', ..] => KeyMatch::Key(Key::Left, 3),

        /* Inverse Actions */
        [0x1b, b'[', b'Z', ..] => KeyMatch::Key(Key::ShiftTab, 3),
        
        /* Parial Known Escape Codes */
        [0x1b] | [0x1b, b'['] | [0x1b, b'[', b'3' | b'5' | b'6'] => KeyMatch::Incomplete,
        [0x1b, ..] => KeyMatch::Key(Key::Esc, 1), // unknown sequence or Esc

        /* Base Codes */
        [b'\t', ..] => KeyMatch::Key(Key::Tab, 1),
        [b'\r', b'\n', ..] => KeyMatch::Key(Key::Enter, 2), // \r\n pasted strings from web
        [b'\r' | b'\n', ..] => KeyMatch::Key(Key::Enter, 1), // \r raw mode, \n line mode
        [0x7f | 0x08, ..] => KeyMatch::Key(Key::Backspace, 1), // 0x08 is Ctrl+H
                                                               //
        /* Unused Control Codes */
        [0x00..=0x1f, ..] => KeyMatch::Ignored,

        /* Any non special key */
        _ => KeyMatch::NotSpecial,
    }
}

/// Why a byte sequence is not one UTF-8 char
#[derive(Debug, PartialEq)]
enum Utf8Error {
    BadLead,         // continuation byte or 11111xxx in lead position
    Incomplete,      // missing continuous bytes
    BadContinuation, // a following byte isn't 10xxxxxx
    Overlong,        // fits in fewer bytes
    NotCodePoint,    // surrogate or above 0x10FFFF
}

/// Returns the next utf-8 char from bytes
fn decode_char(bytes: &[u8]) -> Result<(char, usize), Utf8Error> {
    let (&lead, _) = bytes.split_first().ok_or(Utf8Error::Incomplete)?;

    /* Use length to validate utf-8 format */
    let length = utf8_length(lead).ok_or(Utf8Error::BadLead)?;

    /* Only the followers present: short input is still checked, never overread */
    if !bytes.iter().skip(1).take(length - 1).all(|&byte| is_continuation(byte)) {
        return Err(Utf8Error::BadContinuation);
    }
    if length > bytes.len() {
        return Err(Utf8Error::Incomplete);
    }
    let rest = &bytes[1..length];

    let mut code = match length {
        1 => lead as u32,
        n => (lead & (0xff >> (n + 1))) as u32, // drop the 110/1110/11110 marker
    };
    for &byte in rest {
        code = (code << 6) | (byte & 0x3f) as u32; // drop the 10 marker
    }

    /* Minimum expected value of utf-8 payload from length */
    let min = match length {
        2 => 0x80,
        3 => 0x800,
        4 => 0x10000,
        _ => 0,
    };
    if code < min {
        return Err(Utf8Error::Overlong);
    }
    char::from_u32(code).map(|ch| (ch, length)).ok_or(Utf8Error::NotCodePoint)
}

/// Expected length of a UTF-8 sequence from its lead byte, None if not a lead
fn utf8_length(lead: u8) -> Option<usize> {
    match lead.leading_ones() {
        0 => Some(1),
        2 => Some(2),
        3 => Some(3),
        4 => Some(4),
        _ => None, // 1: continuation byte, 5+: never valid
    }
}

/// Continuation bytes match 10xxxxxx
fn is_continuation(byte: u8) -> bool {
    (byte as i8) < -64
}

#[cfg(test)]
mod tests {
    use super::*;

    mod feed {
        use super::*;

        /// Only for printible text, \t -> Key::Char('\t') != of Key::Tab
        fn text_chars(text: &str) -> Vec<Key> {
            text.chars().map(|ch| Key::Char(ch)).collect()
        }

        #[test]
        fn feed_decodes_plane_text_bytes_to_keys() {
            let text = "plan text";
            let mut decoder = Decoder::new();
            let keys: Vec<Key> = decoder.feed(text.as_bytes());
            assert_eq!(keys, text_chars(text));
        }

        #[test]
        fn feed_decodes_unicode_bytes_to_keys() {
            let unicode = "❤❤❤❤❤❤";
            let mut decoder = Decoder::new();
            let keys: Vec<Key> = decoder.feed(unicode.as_bytes());
            assert_eq!(keys, text_chars(unicode));
        }

        #[test]
        fn feed_multi_unicode_lengh_text_to_keys() {
            let unicode = "text & ❤❤❤";
            let mut decoder = Decoder::new();
            let keys: Vec<Key> = decoder.feed(unicode.as_bytes());
            assert_eq!(keys, text_chars(unicode));
        }

        #[test]
        fn feed_partial_unicode_holds_pending() {
            let partial_unicode = &"❤❤❤❤❤❤".as_bytes()[..2];
            let mut decoder = Decoder::new();
            let keys: Vec<Key> = decoder.feed(partial_unicode);
            assert_eq!(decoder.pending, partial_unicode);
            assert_eq!(keys, Vec::new()); // Nothing returned yet
        }

        #[test]
        fn feed_partial_unicode_continues() {
            let unicode = "❤❤❤";
            let (start, end) = unicode.as_bytes().split_at(2);
            let mut decoder = Decoder::new();
            let keys: Vec<Key> = decoder.feed(start);
            assert_eq!(keys, Vec::new()); // Nothing returned yet
            let keys: Vec<Key> = decoder.feed(end);
            assert_eq!(keys, text_chars(unicode));
        }

        #[test]
        fn feed_invalid_byte_becomes_replacement_char() {
            let mut decoder = Decoder::new();
            let keys: Vec<Key> = decoder.feed(&[b'a', 0x80, b'b']);
            assert_eq!(
                keys,
                vec![Key::Char('a'), Key::Char('\u{FFFD}'), Key::Char('b')]
            );
        }

        #[test]
        fn feed_keeps_valid_char_after_broken_sequence() {
            let mut decoder = Decoder::new();
            let keys: Vec<Key> = decoder.feed(&[0xE2, b'A', 0xA4]);
            assert_eq!(
                keys,
                vec![Key::Char('\u{FFFD}'), Key::Char('A'), Key::Char('\u{FFFD}')]
            );
        }

        #[test]
        fn feed_decodes_keys_between_text() {
            let mut decoder = Decoder::new();
            let keys: Vec<Key> = decoder.feed(b"a\x1b[Db\t");
            assert_eq!(
                keys,
                vec![Key::Char('a'), Key::Left, Key::Char('b'), Key::Tab]
            );
        }

        #[test]
        fn feed_escape_split_across_reads_waits_for_rest() {
            let mut decoder = Decoder::new();
            assert_eq!(decoder.feed(b"\x1b["), Vec::new()); // Nothing returned yet
            assert_eq!(decoder.feed(b"A"), vec![Key::Up]);
        }

        #[test]
        fn feed_drops_control_bytes() {
            let mut decoder = Decoder::new();
            let keys: Vec<Key> = decoder.feed(&[b'a', 0x00, 0x01, 0x0c, b'b']); // NUL, Ctrl+A, Ctrl+L
            assert_eq!(keys, vec![Key::Char('a'), Key::Char('b')]);
        }

        #[test]
        fn feed_broken_utf8_does_not_hold_next_key() {
            let mut decoder = Decoder::new();
            let keys: Vec<Key> = decoder.feed(&[0xE9, b'\n']); // Latin-1 é, then Enter
            assert_eq!(keys, vec![Key::Char('\u{FFFD}'), Key::Enter]);
        }
    }

    mod flush {
        use super::*;

        #[test]
        fn flush_emits_lone_esc() {
            let mut decoder = Decoder::new();
            assert_eq!(decoder.feed(b"\x1b"), Vec::new()); // Could still be a sequence
            assert_eq!(decoder.flush(), vec![Key::Esc]);
        }

        #[test]
        fn flush_empties_pending() {
            let mut decoder = Decoder::new();
            decoder.feed(b"\x1b");
            decoder.flush();
            assert_eq!(decoder.flush(), Vec::new());
        }

        #[test]
        fn flush_with_nothing_pending_returns_nothing() {
            let mut decoder = Decoder::new();
            assert_eq!(decoder.flush(), Vec::new());
        }
    }

    mod match_key {
        use super::*;

        #[test]
        fn arrows() {
            assert_eq!(match_key(b"\x1b[A"), KeyMatch::Key(Key::Up, 3));
            assert_eq!(match_key(b"\x1b[B"), KeyMatch::Key(Key::Down, 3));
            assert_eq!(match_key(b"\x1b[C"), KeyMatch::Key(Key::Right, 3));
            assert_eq!(match_key(b"\x1b[D"), KeyMatch::Key(Key::Left, 3));
        }

        #[test]
        fn page_up_down_and_delete() {
            assert_eq!(match_key(b"\x1b[5~"), KeyMatch::Key(Key::PageUp, 4));
            assert_eq!(match_key(b"\x1b[6~"), KeyMatch::Key(Key::PageDown, 4));
            assert_eq!(match_key(b"\x1b[3~"), KeyMatch::Key(Key::Delete, 4));
        }

        #[test]
        fn single_byte_keys() {
            assert_eq!(match_key(b"\t"), KeyMatch::Key(Key::Tab, 1));
            assert_eq!(match_key(b"\r"), KeyMatch::Key(Key::Enter, 1)); // raw mode
            assert_eq!(match_key(b"\n"), KeyMatch::Key(Key::Enter, 1)); // line mode
            assert_eq!(match_key(&[0x7f]), KeyMatch::Key(Key::Backspace, 1));
            assert_eq!(match_key(&[0x08]), KeyMatch::Key(Key::Backspace, 1)); // Ctrl+H
        }

        #[test]
        fn crlf_is_one_enter() {
            assert_eq!(match_key(b"\r\n"), KeyMatch::Key(Key::Enter, 2)); // pasted Windows line end
        }

        #[test]
        fn only_first_key_is_used() {
            assert_eq!(match_key(b"\x1b[Axyz"), KeyMatch::Key(Key::Up, 3));
        }

        #[test]
        fn start_of_escape_sequence_is_incomplete() {
            assert_eq!(match_key(b"\x1b"), KeyMatch::Incomplete);
            assert_eq!(match_key(b"\x1b["), KeyMatch::Incomplete);
            assert_eq!(match_key(b"\x1b[5"), KeyMatch::Incomplete);
        }

        #[test]
        fn unknown_escape_is_esc_alone() {
            assert_eq!(match_key(b"\x1bx"), KeyMatch::Key(Key::Esc, 1)); // Alt+x
        }

        #[test]
        fn text_is_not_special() {
            assert_eq!(match_key(b"a"), KeyMatch::NotSpecial);
            assert_eq!(match_key("é".as_bytes()), KeyMatch::NotSpecial);
        }
    }

    mod decode_char {
        use super::*;

        #[test]
        fn decodes_first_char_of_each_length() {
            /* Trailing 'b' belongs to the next char */
            assert_eq!(decode_char(&[0x61, b'b']), Ok(('a',1)));
            assert_eq!(decode_char(&[0xC3, 0xA9, b'b']), Ok(('é',2)));
            assert_eq!(decode_char(&[0xE2, 0x9D, 0xA4, b'b']), Ok(('❤',3)));
            assert_eq!(decode_char(&[0xF0, 0x9F, 0xA6, 0x80, b'b']), Ok(('🦀',4)));
        }

        #[test]
        fn rejects_empty_input() {
            assert_eq!(decode_char(&[]), Err(Utf8Error::Incomplete));
        }

        #[test]
        fn rejects_incomplete_sequence() {
            assert_eq!(decode_char(&[0xE2, 0x9D]), Err(Utf8Error::Incomplete)); // short
        }

        #[test]
        fn rejects_stray_continuation_byte() {
            assert_eq!(decode_char(&[0x80]), Err(Utf8Error::BadLead));
        }

        #[test]
        fn rejects_non_continuation_after_lead() {
            assert_eq!(
                decode_char(&[0xE2, 0x41]), // short, but already broken: not Incomplete
                Err(Utf8Error::BadContinuation)
            );
        }

        #[test]
        fn rejects_overlong_encoding() {
            assert_eq!(decode_char(&[0xC0, 0x80]), Err(Utf8Error::Overlong)); // U+0000 in 2 bytes
            assert_eq!(decode_char(&[0xE0, 0x80, 0x80]), Err(Utf8Error::Overlong)); // U+0000 in 3 bytes
            assert_eq!(
                decode_char(&[0xF0, 0x80, 0x80, 0x80]),
                Err(Utf8Error::Overlong)
            ); // U+0000 in 4 bytes
        }

        #[test]
        fn rejects_surrogate() {
            assert_eq!(
                decode_char(&[0xED, 0xA0, 0x80]),
                Err(Utf8Error::NotCodePoint)
            ); // U+D800
        }

        #[test]
        fn rejects_above_unicode_max() {
            assert_eq!(
                decode_char(&[0xF4, 0x90, 0x80, 0x80]),
                Err(Utf8Error::NotCodePoint)
            ); // U+110000
        }
    }

    mod utf8_length {
        use super::*;

        #[test]
        fn ascii_lead_is_one_byte() {
            assert_eq!(utf8_length(0x00), Some(1));
            assert_eq!(utf8_length(b'a'), Some(1));
            assert_eq!(utf8_length(0x7F), Some(1));
        }

        #[test]
        fn lead_marker_gives_sequence_length() {
            assert_eq!(utf8_length(0xC3), Some(2)); // 110xxxxx
            assert_eq!(utf8_length(0xE2), Some(3)); // 1110xxxx
            assert_eq!(utf8_length(0xF0), Some(4)); // 11110xxx
        }

        #[test]
        fn continuation_byte_is_not_a_lead() {
            assert_eq!(utf8_length(0x80), None);
            assert_eq!(utf8_length(0xBF), None);
        }

        #[test]
        fn five_or_more_leading_ones_is_not_a_lead() {
            assert_eq!(utf8_length(0xF8), None);
            assert_eq!(utf8_length(0xFF), None);
        }
    }

    mod is_continuation {
        use super::*;

        #[test]
        fn accepts_10xxxxxx() {
            assert!(is_continuation(0x80));
            assert!(is_continuation(0xBF));
        }

        #[test]
        fn rejects_ascii() {
            assert!(!is_continuation(0x00));
            assert!(!is_continuation(0x7F));
        }

        #[test]
        fn rejects_lead_bytes() {
            assert!(!is_continuation(0xC0));
            assert!(!is_continuation(0xFF));
        }
    }

    //TODO: Tests for all the arrows and other keys to use
    // Must hand write codes taken from 'showkey -a' as
    // text_chars does not evaluate codes to keys
    //
    // Think about testing for delayed Esc, as to not trigger
    // escape chars without expecting
}
