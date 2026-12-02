use std::io;
use std::time::Duration;

/// A command-line tool Osouji runs to find and remove what only that tool knows about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Docker,
    Brew,
    Hdiutil,
    /// Runs AppleScript, here to have Finder put apps in the Trash.
    Osascript,
}

impl Tool {
    /// The command's name, as a shell would run it.
    pub fn name(self) -> &'static str {
        match self {
            Tool::Docker => "docker",
            Tool::Brew => "brew",
            Tool::Hdiutil => "hdiutil",
            Tool::Osascript => "osascript",
        }
    }
}

/// What a tool printed, and whether it succeeded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Runs tools. The app runs the installed ones; tests answer from a script.
pub trait Tools {
    /// Runs `tool` with `args`, giving up after `timeout`. Fails with `NotFound` when the tool
    /// isn't installed, or may not be used.
    fn run(&self, tool: Tool, args: &[&str], timeout: Duration) -> io::Result<ToolOutput>;
}
