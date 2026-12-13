use std::{
    env,
    ffi::{OsStr, c_void},
    io,
    os::windows::ffi::OsStrExt,
    ptr,
};

/// Passed to the restarted program, so it never tries to restart again.
const RESTARTED: &str = "--restarted-as-admin";

const SW_SHOWNORMAL: i32 = 1;

#[link(name = "shell32")]
unsafe extern "system" {
    fn IsUserAnAdmin() -> i32;
    fn ShellExecuteW(
        window: *mut c_void,
        verb: *const u16,
        file: *const u16,
        parameters: *const u16,
        directory: *const u16,
        show: i32,
    ) -> *mut c_void;
}

/// Firewall rules can only be changed with administrator rights.
pub fn is_admin() -> bool {
    // SAFETY: the function takes no arguments and only reads the process token.
    unsafe { IsUserAnAdmin() != 0 }
}

/// If needed, asks Windows to start this program again as administrator, in a
/// new window. Returns `true` if it did, meaning this copy should exit.
/// Returns `false` if the user said no, so this copy can continue without.
pub fn restart_as_admin() -> io::Result<bool> {
    if is_admin() || env::args().any(|arg| arg == RESTARTED) {
        return Ok(false);
    }
    let verb = wide("runas");
    let program = wide(env::current_exe()?);
    let parameters = wide(RESTARTED);
    // SAFETY: the strings end in a null and outlive the call; the window and
    // directory may be null.
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            verb.as_ptr(),
            program.as_ptr(),
            parameters.as_ptr(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // Windows documents values above 32 as success.
    Ok(result as usize > 32)
}

fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}
