/// Extracts the lowercase first character if it is `'a'..='z'`.
pub fn extract_initial(word: &str) -> Option<char> {
    word.trim()
        .chars()
        .next()
        .map(|c| c.to_ascii_lowercase())
        .filter(|c| matches!(c, 'a'..='z'))
}

/// For objects keep small and capital
pub fn extract_object_initial(word: &str) -> Option<char> {
    word.trim()
        .chars()
        .next()
        .filter(|c| matches!(c, 'a'..='z' | 'A'..='Z'))
}
