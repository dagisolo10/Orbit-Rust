pub enum Language {
    Rust,
    JavaScript,
    TypeScript,
}

pub struct ScanConfig {
    pub languages: Vec<Language>,
}
