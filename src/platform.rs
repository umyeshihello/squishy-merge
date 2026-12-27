//! Operating system services that macroquad does not cover.

pub use imp::{data_dir, move_to_background, vibrate};

#[cfg(target_os = "android")]
mod imp {
    use std::path::PathBuf;

    use macroquad::miniquad::native::android::{self, ndk_utils};

    /// Called by miniquad's activity glue once the native library is loaded.
    #[no_mangle]
    pub extern "C" fn quad_main() {
        crate::app::start();
    }

    /// The app's private directory. The process name is the package name, and every
    /// Android user owns a block of 100000 user ids.
    pub fn data_dir() -> Option<PathBuf> {
        use std::os::unix::fs::MetadataExt;

        let command = std::fs::read("/proc/self/cmdline").ok()?;
        let package = String::from_utf8(command.split(|&byte| byte == 0).next()?.to_vec()).ok()?;
        let user = std::fs::metadata("/proc/self").ok()?.uid() / 100_000;
        Some(PathBuf::from(format!("/data/user/{user}/{package}/files")))
    }

    pub fn vibrate(milliseconds: i32) {
        // SAFETY: miniquad sets ACTIVITY before it starts the game thread and keeps it
        // alive, and MainActivity declares `void vibrate(int)`.
        unsafe {
            let env = android::attach_jni_env();
            ndk_utils::call_void_method!(env, android::ACTIVITY, "vibrate", "(I)V", milliseconds);
        }
    }

    pub fn move_to_background() {
        // SAFETY: as above, MainActivity declares `void moveToBackground()`.
        unsafe {
            let env = android::attach_jni_env();
            ndk_utils::call_void_method!(env, android::ACTIVITY, "moveToBackground", "()V");
        }
    }
}

#[cfg(not(target_os = "android"))]
mod imp {
    use std::path::PathBuf;

    pub fn data_dir() -> Option<PathBuf> {
        let base = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
        let home = || std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"));
        Some(base.or_else(home)?.join("squishy-merge"))
    }

    pub fn vibrate(_milliseconds: i32) {}

    pub fn move_to_background() {
        macroquad::miniquad::window::quit();
    }
}
