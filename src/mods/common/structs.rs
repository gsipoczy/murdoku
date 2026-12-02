use serde::Deserialize;
use std::collections::HashMap;

/// Helper struct matching the top-level YAML structure
#[derive(Deserialize)]
pub struct RawPuzzleFile {
    pub location: HashMap<String, String>,
    /// Option<Vec<String>> handles `cecil:` (null) as well as `cecil: []`
    #[serde(default)]
    pub clues: HashMap<String, Option<Vec<String>>>,
}