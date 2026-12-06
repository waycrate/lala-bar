use std::{os::unix::process::CommandExt, process::Stdio};

pub fn launch(cmd: &[String]) {
    use std::process::Command;
    let mut command = Command::new(&cmd[0]);

    command
        .args(&cmd[1..])
        .env("XDG_SESSION_TYPE", "wayland")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    if let Err(e) = command.spawn() {
        tracing::warn!("Failed to launch process: {e}");
    }
}
