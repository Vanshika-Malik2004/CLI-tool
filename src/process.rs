/// Basic text cleaning function.
///
/// - Takes a &str (borrowed string slice)
/// - Splits on any whitespace (spaces, tabs, newlines)
/// - Joins back with a single space
/// - Returns a new owned String
pub fn clean_text(input: &str) -> String {
    input
        .split_whitespace()       // "a   b\nc" -> ["a", "b", "c"]
        .collect::<Vec<_>>()      // collect into Vec<&str>
        .join(" ")                // join with single spaces -> "a b c"
}
