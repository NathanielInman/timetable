//! Starting other programs the same way on every platform.

use std::process::Command;

/// A command line run through the platform's shell: `sh -c` on Linux and
/// macOS, `cmd /C` on Windows. A leading `~/` is expanded first.
pub fn shell(cmd: &str) -> Command {
    let cmd = crate::paths::expand_command(cmd);
    #[cfg(unix)]
    {
        let mut c = Command::new("sh");
        c.arg("-c").arg(cmd);
        c
    }
    #[cfg(windows)]
    {
        // cmd.exe parses its own command line; hand it over untouched.
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("cmd");
        c.arg("/C").raw_arg(cmd);
        c
    }
}

/// Makes a child outlive us: its own session on Unix (so restarting the
/// bar does not take it along), a detached process group with no console
/// window on Windows.
pub fn detach(c: &mut Command) {
    #[cfg(unix)]
    unsafe {
        use std::os::unix::process::CommandExt;
        c.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW
        c.creation_flags(0x0000_0200 | 0x0800_0000);
    }
}
