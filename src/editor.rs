pub(crate) struct Editor {
    /// Char index into `text`, from 0 to `text.len()` (after the last char)
    cursor: usize,
    /// The line being edited
    text: Vec<char>,
}

impl Editor {
    pub(crate) fn new() -> Self {
        Self {
            cursor: 0,
            text: Vec::new(),
        }
    }

    /// Move cursor backwards 1 position in text
    pub(crate) fn move_left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1)
    }

    /// Move cursor forward 1 position in text
    pub(crate) fn move_right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.text.len())
    }

    /// Insert new char into cursor position in text
    pub(crate) fn add_char(&mut self, ch: char) {
        self.text.insert(self.cursor, ch);
        self.cursor += 1;
    }

    /// Remove Char infront of cursor
    pub(crate) fn delete(&mut self) {
        if self.cursor < self.text.len() {
            let _ = self.text.remove(self.cursor);
        }
    }

    /// Remove Char before cursor
    pub(crate) fn backspace(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            let _ = self.text.remove(self.cursor);
        }
    }

    pub(crate) fn home() {
        todo!()
    }
    pub(crate) fn end() {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BASE_TEXT: &'static str = "The Quick Brown Fox";

    fn editor_with_text() -> Editor {
        let mut editor = Editor::new();
        editor.text = BASE_TEXT.chars().collect();
        editor.cursor = editor.text.len();
        editor
    }

    #[test]
    fn backspace_from_end_of_text() {
        let mut editor = editor_with_text();
        editor.backspace();
        let mut expected: Vec<char> = BASE_TEXT.chars().collect();
        let _ = expected.pop();
        assert_eq!(editor.text, expected);
        assert_eq!(editor.cursor, editor.text.len()); // Still at end of text
    }

    #[test]
    fn backspace_from_middle_of_text() {
        let mut editor = editor_with_text();
        editor.cursor = 5;
        editor.backspace();
        let expected: Vec<char> = "The uick Brown Fox".chars().collect(); // Removed char at idx 4
        assert_eq!(editor.text, expected);
        assert_eq!(editor.cursor, 4); // Moved 1 back from initial position
    }

    #[test]
    fn backspace_from_start_of_text() {
        let mut editor = editor_with_text();
        editor.cursor = 0;
        editor.backspace();
        let expected: Vec<char> = BASE_TEXT.chars().collect();
        assert_eq!(editor.text, expected); // No chars to remove before cursor
        assert_eq!(editor.cursor, 0);
    }

    #[test]
    fn delete_char_from_middle_of_text() {
        let mut editor = editor_with_text();
        editor.cursor = 2;
        editor.delete();
        let expected: Vec<char> = "Th Quick Brown Fox".chars().collect(); // Removed char at idx 2
        assert_eq!(editor.text, expected);
        assert_eq!(editor.cursor, 2);
    }

    #[test]
    fn delete_char_at_end_of_text() {
        let mut editor = editor_with_text();
        editor.delete();
        let expected: Vec<char> = BASE_TEXT.chars().collect();
        assert_eq!(editor.text, expected); // No forward characters to delete
        assert_eq!(editor.cursor, editor.text.len());
    }

    #[test]
    fn delete_char_at_start_of_text() {
        let mut editor = editor_with_text();
        editor.cursor = 0;
        editor.delete();
        let expected: Vec<char> = BASE_TEXT.chars().collect();
        assert_eq!(editor.text, expected[1..]);
        assert_eq!(editor.cursor, 0);
    }

    #[test]
    fn add_char_to_empty_text() {
        let mut editor = Editor::new();
        editor.add_char('❤');
        assert_eq!(editor.text, vec!['❤']);
        assert_eq!(editor.cursor, 1);
    }

    #[test]
    fn add_char_to_end_of_text() {
        let mut editor = editor_with_text();
        editor.add_char('❤');
        let expected: Vec<char> = BASE_TEXT.chars().chain(['❤']).collect();
        assert_eq!(editor.text, expected);
        assert_eq!(editor.cursor, expected.len());
    }

    #[test]
    fn add_char_to_middle_of_text() {
        let mut editor = Editor::new();
        for ch in "words".chars() {
            editor.add_char(ch);
        }
        // Add char into middle of string
        editor.cursor = 2;
        editor.add_char('❤');

        let expected: Vec<char> = "wo❤rds".chars().collect();
        assert_eq!(editor.text, expected)
    }

    #[test]
    fn move_cursor_left_with_no_text() {
        let mut editor = Editor::new();
        editor.move_left();
        assert_eq!(editor.cursor, 0);
    }

    #[test]
    fn move_cursor_left_bellow_zero() {
        let mut editor = editor_with_text();
        editor.cursor = 1; // Reset cursor to near start
        editor.move_left(); // Back to 0
        assert_eq!(editor.cursor, 0);
        editor.move_left(); // Reject move bellow 0
        assert_eq!(editor.cursor, 0);
    }

    #[test]
    fn move_cursor_left_into_text() {
        let mut editor = editor_with_text();
        editor.move_left();
        assert_eq!(editor.cursor, editor.text.len() - 1);
    }

    #[test]
    fn move_cursor_right_with_no_text() {
        let mut editor = Editor::new();
        editor.move_right();
        assert_eq!(editor.cursor, 0);
    }

    #[test]
    fn move_cursor_right_above_text_length() {
        let mut editor = editor_with_text();
        editor.cursor = editor.text.len() - 1;
        editor.move_right();
        assert_eq!(editor.cursor, editor.text.len());
        editor.move_right();
        assert_eq!(editor.cursor, editor.text.len());
    }

    #[test]
    fn move_cursor_right_into_text() {
        let mut editor = editor_with_text();
        editor.cursor = 0; // Reset cursor to have text to move into
        editor.move_right();
        assert_eq!(editor.cursor, 1);
    }
}
