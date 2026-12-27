//! Operating system services that macroquad does not cover.

pub use imp::{data_dir, lean, move_to_background, vibrate};

#[cfg(target_os = "android")]
mod imp {
    use std::ffi::c_void;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    use macroquad::miniquad::native::android::{self, ndk_utils};

    /// Called by miniquad's activity glue once the native library is loaded.
    #[no_mangle]
    pub extern "C" fn quad_main() {
        crate::app::start();
    }

    /// Bits of the latest lean as a float. NaN until the motion sensor reports.
    static LEAN: AtomicU32 = AtomicU32::new(f32::NAN.to_bits());

    /// Called by MainActivity whenever the motion sensor has news.
    #[no_mangle]
    pub extern "C" fn Java_com_christfans_squishymerge_MainActivity_onLean(
        _env: *mut c_void,
        _class: *mut c_void,
        radians: f32,
    ) {
        LEAN.store(radians.to_bits(), Ordering::Relaxed);
    }

    /// How far the phone leans to the side in radians, positive to the right.
    /// `None` without a motion sensor.
    pub fn lean() -> Option<f32> {
        Some(f32::from_bits(LEAN.load(Ordering::Relaxed))).filter(|lean| lean.is_finite())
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

    use macroquad::input::{is_key_down, KeyCode};

    /// Computers do not tilt, so the arrow keys stand in.
    const KEY_LEAN: f32 = 0.5;

    pub fn data_dir() -> Option<PathBuf> {
        let base = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
        let home = || std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"));
        Some(base.or_else(home)?.join("squishy-merge"))
    }

    pub fn lean() -> Option<f32> {
        let key = |code| if is_key_down(code) { KEY_LEAN } else { 0.0 };
        Some(key(KeyCode::Right) - key(KeyCode::Left))
    }

    pub fn vibrate(_milliseconds: i32) {}

    pub fn move_to_background() {
        macroquad::miniquad::window::quit();
    }
}
