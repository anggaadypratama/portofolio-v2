use laravel::{http::UploadedFile, str};
use regex::Regex;
use std::sync::LazyLock;

pub fn build_file_name<T, F>(data: T, icon: &UploadedFile, cb: F) -> String
where
    F: Fn(T) -> String,
{
    let extension = icon.extension().unwrap_or("png");
    let string_builder = sanitize_file_name(&cb(data));
    let suffix = str::random(8);

    format!("{string_builder}-{suffix}.{extension}")
}

pub fn sanitize_file_name(input: &str) -> String {
    static NON_ALNUM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^a-zA-Z0-9]+").unwrap());
    let clean_stem = |s: &str| NON_ALNUM.replace_all(s, "-").trim_matches('-').to_lowercase();

    let (raw_stem, raw_ext) = match input.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => (stem, Some(extension)),
        _ => (input, None),
    };

    let mut stem = clean_stem(raw_stem);
    if stem.is_empty() {
        stem = "file".to_string();
    };

    match raw_ext {
        Some(ext) => {
            let ext_clean = NON_ALNUM.replace_all(ext, "").to_lowercase();
            if ext_clean.is_empty() {
                stem
            } else {
                format!("{stem}.{ext_clean}")
            }
        }
        None => stem,
    }
}
