use std::path::PathBuf;

pub fn workspace_test_file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap() // crates
        .parent()
        .unwrap() // workspace root
        .join("tests")
        .join(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_test_file() {
        let result = workspace_test_file("libil2cpp.so");
        let expected = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests")
            .join("libil2cpp.so");
        assert_eq!(result, expected);
    }
}
