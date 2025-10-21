//! lib.rs - The library core for word_counter.
//!
//! This module contains the primary logic for counting statistics from a text stream.
//! By separating this from `main.rs`, we can easily test the core functionality
//! without worrying about command-line argument parsing or file I/O.

/// A struct to hold the results of the counting operation.
#[derive(Debug, PartialEq)]
pub struct Counts {
    pub lines: usize,
    pub words: usize,
    pub chars: usize,
}

/// Counts the number of lines, words, and characters in a given string slice.
///
/// # Arguments
///
/// * `contents` - A string slice that holds the content to be analyzed.
///
/// # Returns
///
/// A `Counts` struct containing the line, word, and character counts.
///
/// # Examples
///
/// ```
/// use word_counter::{count, Counts};
///
/// let text = "hello world\nfrom rust";
/// let result = count(text);
/// assert_eq!(result, Counts { lines: 2, words: 4, chars: 21 });
/// ```
pub fn count(contents: &str) -> Counts {
    let lines = contents.lines().count();
    let words = contents.split_whitespace().count();
    let chars = contents.chars().count();

    Counts {
        lines,
        words,
        chars,
    }
}

// Unit tests module
#[cfg(test)]
mod tests {
    use super::*; // Import everything from the parent module (lib.rs)

    #[test]
    fn test_count_simple_text() {
        let text = "Hello world, this is a test.\nAnother line here.";
        let expected = Counts {
            lines: 2,
            words: 9,
            chars: 48,
        };
        assert_eq!(count(text), expected);
    }

    #[test]
    fn test_count_empty_string() {
        let text = "";
        let expected = Counts {
            lines: 0,
            words: 0,
            chars: 0,
        };
        assert_eq!(count(text), expected);
    }

    #[test]
    fn test_count_with_extra_whitespace() {
        let text = "  leading space\nand trailing space  \n\nmultiple newlines";
        let expected = Counts {
            lines: 4,
            words: 6,
            chars: 58,
        };
        assert_eq!(count(text), expected);
    }
}
