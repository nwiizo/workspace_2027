use std::collections::BTreeSet;
use std::io;
use std::process::{Command, ExitCode};

const BLOG_PLACEHOLDER: &str = "blogs/.gitkeep";

fn git(args: &[&str]) -> io::Result<String> {
    let output = Command::new("git").args(args).output()?;
    if !output.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr)));
    }
    String::from_utf8(output.stdout).map_err(io::Error::other)
}

fn directories<'a>(files: &'a str, prefix: &str) -> BTreeSet<&'a str> {
    files
        .split_terminator('\0')
        .filter(|path| !path.starts_with("blogs/"))
        .filter_map(|path| path.strip_prefix(prefix))
        .filter_map(|path| path.split_once('/'))
        .map(|(name, _)| name)
        .filter(|name| !name.starts_with('.'))
        .collect()
}

fn check_index(files: &str, area: &str, readme: &str) -> BTreeSet<String> {
    let prefix = if area.is_empty() {
        String::new()
    } else {
        format!("{area}/")
    };
    let projects = directories(files, &prefix);
    let mut listed = BTreeSet::new();
    let mut issues = BTreeSet::new();
    for line in readme.lines() {
        let Some(cell) = line.strip_prefix('|').and_then(|row| row.split('|').next()) else {
            continue;
        };
        let Some((_, link)) = cell.trim().split_once("](") else {
            continue;
        };
        let Some(name) = link.strip_suffix("/)") else {
            issues.insert(format!(
                "{prefix}README.md のリンク先を確認してください。{link}"
            ));
            continue;
        };
        if !listed.insert(name) {
            issues.insert(format!("{prefix}{name} が目次に重複しています"));
        }
    }
    for name in projects.difference(&listed) {
        issues.insert(format!(
            "{prefix}{name} を {prefix}README.md に追加してください"
        ));
    }
    for name in listed.difference(&projects) {
        issues.insert(format!(
            "{prefix}{name} に Git 管理中のファイルがありません"
        ));
    }
    issues
}

fn main() -> io::Result<ExitCode> {
    let files = git(&["ls-files", "-z", "--full-name", "--", ":/"])?;
    let paths: BTreeSet<_> = files.split_terminator('\0').collect();
    let mut issues = BTreeSet::new();
    if paths
        .iter()
        .any(|&path| path.starts_with("blogs/") && path != BLOG_PLACEHOLDER)
        || (paths.contains(BLOG_PLACEHOLDER)
            && git(&["cat-file", "-s", &format!(":{BLOG_PLACEHOLDER}")])?.trim() != "0")
    {
        issues.insert("blogs/ で追跡できるのは空の .gitkeep だけです".to_owned());
    }
    let ignored = git(&[
        "ls-files",
        "-ci",
        "-z",
        "--full-name",
        "--exclude-per-directory=.gitignore",
        "--",
        ":/",
    ])?;
    for path in ignored
        .split_terminator('\0')
        .filter(|path| !path.starts_with("blogs/"))
    {
        issues.insert(format!("除外設定と追跡ファイルが重複しています。{path}"));
    }
    let areas = directories(&files, "");
    issues.extend(check_index(&files, "", &git(&["show", ":README.md"])?));
    for area in &areas {
        let path = format!("{area}/README.md");
        if !paths.contains(path.as_str()) {
            issues.insert(format!("{path} を追加してください"));
            continue;
        }
        let readme = git(&["show", &format!(":{path}")])?;
        issues.extend(check_index(&files, area, &readme));
    }
    for skill in directories(&files, "skills/") {
        let entry = format!("skills/{skill}/SKILL.md");
        if !paths.contains(entry.as_str()) {
            issues.insert(format!("{entry} を追加してください"));
        }
    }
    if issues.is_empty() {
        println!("{}区分の目次と Git の追跡対象を確認しました。", areas.len());
        return Ok(ExitCode::SUCCESS);
    }
    for issue in issues {
        eprintln!("{issue}");
    }
    Ok(ExitCode::FAILURE)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: &str =
        "tools/README.md\0tools/one/src/main.rs\0tools/one/Cargo.toml\0samples/two/README.md\0";

    #[test]
    fn one_entry_covers_all_files_in_a_project() {
        assert!(check_index(FILES, "tools", "| [one](one/) | CLI |").is_empty());
    }

    #[test]
    fn reports_missing_and_stale_entries_together() {
        let issues = check_index(FILES, "tools", "| [old](old/) | CLI |");
        assert_eq!(issues.len(), 2);
        assert!(issues.iter().any(|msg| msg.contains("tools/one")));
        assert!(issues.iter().any(|msg| msg.contains("tools/old")));
    }

    #[test]
    fn repeated_project_is_reported() {
        let row = "| [one](one/) | CLI |\n";
        assert_eq!(check_index(FILES, "tools", &row.repeat(2)).len(), 1);
    }

    #[test]
    fn discovers_new_areas_and_skips_hidden_directories() {
        let files = "skills/README.md\0harnesses/example/Cargo.toml\0.github/workflows/check.yml\0blogs/private.md\0";
        let root = "| [skills](skills/) | 手順 |\n| [harnesses](harnesses/) | 検査 |";
        assert!(check_index(files, "", root).is_empty());
        assert_eq!(check_index(files, "", "").len(), 2);
    }

    #[test]
    fn indented_markdown_example_is_not_an_entry() {
        let readme = "| [one](one/) | CLI |\n\n    | [demo](demo/) | 例 |";
        assert!(check_index(FILES, "tools", readme).is_empty());
    }
}
