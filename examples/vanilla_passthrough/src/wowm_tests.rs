//! Checks whether messages have a test in the `wowm` files and appends a test
//! (from `to_test_case_string`) to the file defining the message for 1.12 if one is missing.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const TEST_CASE_VERSION_ENV: &str = "WOWM_TEST_CASE_WORLD_VERSION";
pub const TEST_CASE_VERSION: &str = "1.12";

/// Version components of the client, used to check whether a version tag applies to it.
const CLIENT_VERSION: [u16; 4] = [1, 12, 1, 5875];

/// Messages that get a new test written every time they are seen, even if tests already exist.
const ALWAYS_WRITE: &[&str] = &["MSG_LIST_STABLED_PETS_Server"];

const DEFINITION_KEYWORDS: [&str; 3] = ["smsg", "cmsg", "msg"];
const TOP_LEVEL_KEYWORDS: [&str; 7] = ["smsg", "cmsg", "msg", "test", "struct", "enum", "flag"];

pub type WowmTests = Arc<Mutex<Tests>>;

pub struct Tests {
    dir: PathBuf,
}

impl Tests {
    pub fn new() -> WowmTests {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../wow_message_parser/wowm/world");
        assert!(
            dir.is_dir(),
            "unable to find wowm directory {}",
            dir.display()
        );

        Arc::new(Mutex::new(Self { dir }))
    }

    /// Writes a test to the file defining `name` if no `wowm` file contains `test name`,
    /// or if `name` is in [`ALWAYS_WRITE`].
    ///
    /// The files are re-read for every message, so tests added while running are picked up.
    pub fn add_if_missing(&mut self, name: &str, test_case: impl FnOnce() -> Option<String>) {
        let always_write = ALWAYS_WRITE.contains(&name);

        let mut paths = Vec::new();
        find_wowm_files(&self.dir, &mut paths);
        let files: Vec<(PathBuf, String)> = paths
            .into_iter()
            .filter_map(|path| match std::fs::read_to_string(&path) {
                Ok(contents) => Some((path, contents)),
                Err(e) => {
                    println!("Unable to read {}: {e}", path.display());
                    None
                }
            })
            .collect();

        if !always_write
            && files
                .iter()
                .any(|(_, contents)| contains_test(contents, name))
        {
            return;
        }

        let Some(test_case) = test_case() else {
            println!("No test for {name}, but no test case can be generated for it");
            return;
        };

        // MSG tests are named with a _Client/_Server suffix, the definition might not be
        let base_name = name
            .strip_suffix("_Client")
            .or_else(|| name.strip_suffix("_Server"));
        let Some(path) = find_definition(&files, name)
            .or_else(|| base_name.and_then(|base| find_definition(&files, base)))
        else {
            println!("No test for {name}, but unable to find the file defining it for 1.12");
            return;
        };

        if let Err(e) = append_test(path, &test_case) {
            println!("Unable to write test for {name} to {}: {e}", path.display());
            return;
        }

        println!("Wrote new test for {name} to {}", path.display());
    }
}

/// Searches for a `test name` that applies to the client version.
fn contains_test(contents: &str, name: &str) -> bool {
    // Cheap check first since this runs for every message
    let needle = format!("test {name}");
    let possible = contents.match_indices(&needle).any(|(i, _)| {
        !contents[i + needle.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_')
    });

    possible
        && parse_objects(contents)
            .iter()
            .any(|o| o.keyword == "test" && o.name == name && o.covers_client_version())
}

fn find_definition<'a>(files: &'a [(PathBuf, String)], name: &str) -> Option<&'a PathBuf> {
    files.iter().find_map(|(path, contents)| {
        parse_objects(contents)
            .iter()
            .any(|o| {
                o.name == name
                    && DEFINITION_KEYWORDS.contains(&o.keyword.as_str())
                    && o.covers_client_version()
            })
            .then_some(path)
    })
}

fn append_test(path: &Path, test_case: &str) -> std::io::Result<()> {
    let mut contents = std::fs::read_to_string(path)?;
    if !contents.ends_with('\n') {
        contents.push('\n');
    }
    contents.push('\n');
    contents.push_str(test_case.trim_end());
    contents.push('\n');

    std::fs::write(path, contents)
}

fn find_wowm_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("unable to read directory {}: {e}", dir.display()));

    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            find_wowm_files(&path, files);
        } else if path.extension().is_some_and(|a| a == "wowm") {
            files.push(path);
        }
    }
}

struct Object {
    keyword: String,
    name: String,
    /// `#tag_all versions`/`paste_versions` of the file together with `versions` and `paste_versions` of the object.
    versions: Vec<String>,
}

impl Object {
    fn covers_client_version(&self) -> bool {
        self.versions.iter().any(|v| covers_client_version(v))
    }
}

fn covers_client_version(version: &str) -> bool {
    if version == "*" {
        return true;
    }

    let Ok(parts) = version
        .split('.')
        .map(|a| a.parse::<u16>())
        .collect::<Result<Vec<_>, _>>()
    else {
        return false;
    };

    parts.len() <= CLIENT_VERSION.len() && CLIENT_VERSION.starts_with(&parts)
}

/// Returns the value of `key = "value";` if `line` is that key.
fn tag_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = line.trim().strip_prefix(key)?.trim_start();
    let rest = rest.strip_prefix('=')?.trim_start().strip_prefix('"')?;
    rest.split('"').next()
}

/// Splits a `wowm` file into top level objects, which always start at the beginning of a line.
fn parse_objects(contents: &str) -> Vec<Object> {
    let mut file_versions = Vec::new();
    let mut objects: Vec<Object> = Vec::new();

    for line in contents.lines() {
        if let Some(rest) = line.strip_prefix("#tag_all") {
            let rest = rest.trim_start();
            if let Some(rest) = rest
                .strip_prefix("versions")
                .or_else(|| rest.strip_prefix("paste_versions"))
            {
                if let Some(v) = rest
                    .trim_start()
                    .strip_prefix('"')
                    .and_then(|a| a.split('"').next())
                {
                    file_versions.extend(v.split_whitespace().map(|a| a.to_string()));
                }
            }
            continue;
        }

        let mut words = line.split_whitespace();
        if let (Some(keyword), Some(name)) = (words.next(), words.next()) {
            if !line.starts_with(char::is_whitespace) && TOP_LEVEL_KEYWORDS.contains(&keyword) {
                objects.push(Object {
                    keyword: keyword.to_string(),
                    name: name.trim_end_matches('{').to_string(),
                    versions: Vec::new(),
                });
                continue;
            }
        }

        if let Some(o) = objects.last_mut() {
            for key in ["versions", "paste_versions"] {
                if let Some(v) = tag_value(line, key) {
                    o.versions
                        .extend(v.split_whitespace().map(|a| a.to_string()));
                }
            }
        }
    }

    for o in &mut objects {
        o.versions.extend(file_versions.iter().cloned());
    }

    objects
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_version() {
        for v in ["*", "1", "1.12", "1.12.1", "1.12.1.5875"] {
            assert!(covers_client_version(v), "{v}");
        }
        for v in ["2", "1.1", "1.10", "2.4.3", "1.12.2", "1.12.1.5876"] {
            assert!(!covers_client_version(v), "{v}");
        }
    }

    #[test]
    fn test_search() {
        let contents = "test SMSG_A {\n} [\n] {\n    versions = \"1.12\";\n}\n\ntest SMSG_B_C {\n} [\n] {\n    versions = \"1\";\n}\n\ntest SMSG_D {\n} [\n] {\n    versions = \"2.4.3 3.3.5\";\n}\n";
        assert!(contains_test(contents, "SMSG_A"));
        assert!(contains_test(contents, "SMSG_B_C"));
        assert!(!contains_test(contents, "SMSG_B"));
        assert!(!contains_test(contents, "SMSG_C"));
        assert!(!contains_test(contents, "SMSG_D"));

        let contents = "#tag_all versions \"2.4.3\";\n\ntest SMSG_E {\n} [\n] {\n    versions = \"1.12\";\n}\n";
        assert!(contains_test(contents, "SMSG_E"));
        let contents = "#tag_all versions \"2.4.3\";\n\ntest SMSG_E {\n} [\n]\n";
        assert!(!contains_test(contents, "SMSG_E"));
    }

    #[test]
    fn objects() {
        let contents = r#"#tag_all versions "1 2 3";

smsg SMSG_A = 0x01 {
    u32 a;
}

cmsg CMSG_B = 0x02 {
    u32 b;
} {
    paste_versions = "2.4.3 3.3.5";
}

test SMSG_A {
    a = 1;
} [
    0x00, 0x06, /* size */
] {
    versions = "1.12";
}
"#;
        let objects = parse_objects(contents);
        let found: Vec<_> = objects
            .iter()
            .map(|o| (o.keyword.as_str(), o.name.as_str(), o.versions.join(" ")))
            .collect();

        assert_eq!(
            found,
            vec![
                ("smsg", "SMSG_A", "1 2 3".to_string()),
                ("cmsg", "CMSG_B", "2.4.3 3.3.5 1 2 3".to_string()),
                ("test", "SMSG_A", "1.12 1 2 3".to_string()),
            ]
        );

        let objects = parse_objects(
            "#tag_all paste_versions \"1.12 2.4.3 3.3.5\";\n\nsmsg SMSG_C = 0x03 {\n    u32 c;\n}\n",
        );
        assert_eq!(objects.len(), 1);
        assert!(objects[0].covers_client_version());
    }
}
