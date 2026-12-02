use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::application::{Tool, ToolOutput, Tools};

/// Where each tool's installer puts it, in the order they're tried. An app opened from Finder
/// doesn't get the shell's PATH, so the tools are looked for there.
fn candidates(tool: Tool, home: &Path) -> Vec<PathBuf> {
    match tool {
        Tool::Docker => vec![
            PathBuf::from("/usr/local/bin/docker"),
            PathBuf::from("/opt/homebrew/bin/docker"),
            home.join(".docker/bin/docker"),
            PathBuf::from("/Applications/Docker.app/Contents/Resources/bin/docker"),
        ],
        Tool::Brew => vec![
            PathBuf::from("/opt/homebrew/bin/brew"),
            PathBuf::from("/usr/local/bin/brew"),
        ],
        Tool::Hdiutil => vec![PathBuf::from("/usr/bin/hdiutil")],
        Tool::Osascript => vec![PathBuf::from("/usr/bin/osascript")],
    }
}

/// The PATH a tool runs with: its own folder, then the usual ones.
const SEARCH_PATH: &str = "/usr/local/bin:/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin";

/// Runs the installed tools. While the app looks at a test folder, Docker and Homebrew count as
/// not installed, so trying it out never touches the real ones. hdiutil and osascript stay:
/// they're only asked about disk images and apps that lie in the folder being cleaned.
pub struct SystemTools {
    home: PathBuf,
    fixture_mode: bool,
}

impl SystemTools {
    pub fn new(home: &Path, fixture_mode: bool) -> Self {
        Self {
            home: home.to_path_buf(),
            fixture_mode,
        }
    }

    fn locate(&self, tool: Tool) -> io::Result<PathBuf> {
        if self.fixture_mode && matches!(tool, Tool::Docker | Tool::Brew) {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "tools aren't used with a test folder",
            ));
        }
        candidates(tool, &self.home)
            .into_iter()
            .find(|path| path.is_file())
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("{} isn't installed", tool.name()),
                )
            })
    }
}

impl Tools for SystemTools {
    fn run(&self, tool: Tool, args: &[&str], timeout: Duration) -> io::Result<ToolOutput> {
        let program = self.locate(tool)?;
        let search_path = match program.parent() {
            Some(folder) => format!("{}:{SEARCH_PATH}", folder.display()),
            None => SEARCH_PATH.to_owned(),
        };
        let mut command = Command::new(&program);
        if tool == Tool::Brew {
            // Cleaning up must not update Homebrew, nor print tips meant for a terminal.
            command
                .env("HOMEBREW_NO_AUTO_UPDATE", "1")
                .env("HOMEBREW_NO_ENV_HINTS", "1")
                .env("HOMEBREW_NO_ANALYTICS", "1");
        }
        let mut child = command
            .args(args)
            .env("PATH", search_path)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let stdout = read_in_background(child.stdout.take());
        let stderr = read_in_background(child.stderr.take());
        let deadline = Instant::now() + timeout;
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!("{} didn't answer in time", tool.name()),
                ));
            }
            thread::sleep(Duration::from_millis(20));
        };
        Ok(ToolOutput {
            success: status.success(),
            stdout: stdout.join().unwrap_or_default(),
            stderr: stderr.join().unwrap_or_default(),
        })
    }
}

/// Reads a pipe to its end on another thread, so a tool that prints a lot never blocks on it.
fn read_in_background(pipe: Option<impl Read + Send + 'static>) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut bytes);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_runs_docker_or_brew_while_looking_at_a_test_folder() {
        let tools = SystemTools::new(Path::new("/var/empty"), true);

        for tool in [Tool::Docker, Tool::Brew] {
            let error = tools
                .run(tool, &["--version"], Duration::from_secs(5))
                .expect_err("not run");
            assert_eq!(error.kind(), io::ErrorKind::NotFound, "{tool:?}");
        }
    }

    #[test]
    fn still_reads_disk_images_while_looking_at_a_test_folder() {
        let tools = SystemTools::new(Path::new("/var/empty"), true);

        let output = tools
            .run(Tool::Hdiutil, &["info", "-plist"], Duration::from_secs(30))
            .expect("hdiutil");

        assert!(output.success);
        assert!(output.stdout.contains("<plist"));
    }
}
