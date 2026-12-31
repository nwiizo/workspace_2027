use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Fixture(PathBuf);

impl Fixture {
    fn new(name: &str) -> io::Result<Self> {
        let path =
            std::env::temp_dir().join(format!("workspace-check-{}-{name}", std::process::id()));
        fs::create_dir(&path)?;
        let repo = Self(path);
        repo.git(&["init", "-q"])?;
        fs::write(repo.0.join("README.md"), "| [Skills](skills/) | 手順 |\n")?;
        fs::create_dir_all(repo.0.join("skills/demo"))?;
        fs::write(repo.0.join("skills/README.md"), "| [demo](demo/) | 例 |\n")?;
        fs::write(repo.0.join("skills/demo/SKILL.md"), "# Demo\n")?;
        repo.git(&["add", "README.md", "skills"])?;
        Ok(repo)
    }

    fn run(&self, program: impl AsRef<OsStr>, args: &[&str]) -> io::Result<Output> {
        Command::new(program)
            .current_dir(&self.0)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", &self.0)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(args)
            .output()
    }

    fn git(&self, args: &[&str]) -> io::Result<()> {
        let result = self.run("git", args)?;
        assert!(result.status.success(), "git {args:?} failed: {result:?}");
        Ok(())
    }

    fn check(&self, expected: i32) -> io::Result<String> {
        let result = self.run(env!("CARGO_BIN_EXE_workspace-check"), &[])?;
        assert_eq!(result.status.code(), Some(expected), "{result:?}");
        Ok(String::from_utf8_lossy(&result.stderr).into_owned())
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn reads_the_staged_index_even_if_working_copy_differs() -> io::Result<()> {
    let repo = Fixture::new("index")?;
    fs::write(repo.0.join("skills/README.md"), "# Skills\n")?;
    repo.check(0)?;
    repo.git(&["add", "skills/README.md"])?;
    assert!(repo.check(1)?.contains("skills/demo"));
    Ok(())
}

#[test]
fn only_an_empty_blog_placeholder_can_be_shared() -> io::Result<()> {
    let repo = Fixture::new("placeholder")?;
    fs::write(
        repo.0.join(".gitignore"),
        include_str!("../../../.gitignore"),
    )?;
    fs::create_dir_all(repo.0.join("blogs/contents"))?;
    fs::write(repo.0.join("blogs/README.md"), "local")?;
    fs::write(repo.0.join("blogs/contents/draft.md"), "draft")?;
    let marker = repo.0.join("blogs/.gitkeep");
    fs::write(&marker, "")?;
    repo.git(&["add", ".gitignore", "blogs"])?;
    let tracked = repo.run("git", &["ls-files", "blogs"])?;
    assert_eq!(tracked.stdout, b"blogs/.gitkeep\n");
    fs::write(&marker, "private text")?;
    repo.check(0)?;
    repo.git(&["add", "blogs/.gitkeep"])?;
    fs::write(&marker, "")?;
    let errors = repo.check(1)?;
    assert!(errors.contains(".gitkeep") && !errors.contains("private text"));
    Ok(())
}

#[test]
fn private_paths_are_rejected_without_disclosing_names() -> io::Result<()> {
    let repo = Fixture::new("privacy")?;
    fs::write(
        repo.0.join(".gitignore"),
        include_str!("../../../.gitignore"),
    )?;
    fs::create_dir(repo.0.join("blogs"))?;
    fs::write(repo.0.join("blogs/confidential.md"), "private text")?;
    fs::write(repo.0.join(".env"), "")?;
    repo.git(&["add", ".gitignore"])?;
    repo.check(0)?;
    repo.git(&["add", "-f", "blogs/confidential.md"])?;
    let errors = repo.check(1)?;
    assert!(!errors.contains("confidential") && !errors.contains("private text"));
    repo.git(&["add", "-f", ".env"])?;
    assert!(repo.check(1)?.contains(".env"));
    Ok(())
}

#[test]
fn a_listed_skill_needs_an_entry_point() -> io::Result<()> {
    let repo = Fixture::new("missing")?;
    repo.git(&["mv", "skills/demo/SKILL.md", "skills/demo/notes.md"])?;
    assert!(repo.check(1)?.contains("skills/demo/SKILL.md"));
    Ok(())
}
