use super::*;

#[cfg(target_os = "macos")]
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    /// Returns the primary display identifier on macOS.
    ///
    /// # Returns
    ///
    /// - `u32` - Main display ID.
    fn CGMainDisplayID() -> u32;
    /// Associates or disassociates mouse movement from the macOS cursor position.
    ///
    /// # Arguments
    ///
    /// - `u32` - Non-zero to associate, zero to lock cursor position.
    ///
    /// # Returns
    ///
    /// - `i32` - CoreGraphics error status code.
    fn CGAssociateMouseAndMouseCursorPosition(connected: u32) -> i32;
    /// Hides the macOS cursor on the given display.
    ///
    /// # Arguments
    ///
    /// - `u32` - Target display ID.
    ///
    /// # Returns
    ///
    /// - `i32` - CoreGraphics error status code.
    fn CGDisplayHideCursor(display: u32) -> i32;
    /// Shows the macOS cursor on the given display.
    ///
    /// # Arguments
    ///
    /// - `u32` - Target display ID.
    ///
    /// # Returns
    ///
    /// - `i32` - CoreGraphics error status code.
    fn CGDisplayShowCursor(display: u32) -> i32;
    /// Retrieves raw relative mouse deltas since the last poll on macOS.
    ///
    /// # Arguments
    ///
    /// - `*mut i32` - Pointer to receive horizontal delta.
    /// - `*mut i32` - Pointer to receive vertical delta.
    fn CGGetLastMouseDelta(delta_x: *mut i32, delta_y: *mut i32);
}

/// Checks whether a case-insensitive ASCII character key is currently held down.
///
/// # Arguments
///
/// - `&InputState` - Current frame input state.
/// - `char` - Lowercase ASCII key character.
///
/// # Returns
///
/// - `bool` - `true` when held down.
#[inline]
pub(crate) fn key_down_ch(input: &InputState, lower: char) -> bool {
    input.is_key_down(KeyCode::Character(lower))
        || input.is_key_down(KeyCode::Character(lower.to_ascii_uppercase()))
}

/// Checks whether a case-insensitive ASCII character key was just pressed.
///
/// # Arguments
///
/// - `&InputState` - Current frame input state.
/// - `char` - Lowercase ASCII key character.
///
/// # Returns
///
/// - `bool` - `true` when just pressed.
#[inline]
pub(crate) fn key_just_ch(input: &InputState, lower: char) -> bool {
    input.is_key_just_pressed(KeyCode::Character(lower))
        || input.is_key_just_pressed(KeyCode::Character(lower.to_ascii_uppercase()))
}

/// Locks the macOS cursor and flushes any pending relative deltas.
#[cfg(target_os = "macos")]
pub(crate) fn os_lock_cursor() {
    unsafe {
        let display: u32 = CGMainDisplayID();
        let _: i32 = CGAssociateMouseAndMouseCursorPosition(0);
        let _: i32 = CGDisplayHideCursor(display);
        let mut dx: i32 = 0;
        let mut dy: i32 = 0;
        CGGetLastMouseDelta(&mut dx, &mut dy);
    }
}

/// Unlocks and shows the macOS cursor.
#[cfg(target_os = "macos")]
pub(crate) fn os_unlock_cursor() {
    unsafe {
        let display: u32 = CGMainDisplayID();
        let _: i32 = CGAssociateMouseAndMouseCursorPosition(1);
        let _: i32 = CGDisplayShowCursor(display);
    }
}

/// Polls raw relative mouse movement deltas on macOS.
///
/// # Returns
///
/// - `(f32, f32)` - Raw horizontal and vertical mouse deltas.
#[cfg(target_os = "macos")]
pub(crate) fn os_poll_mouse_delta() -> (f32, f32) {
    unsafe {
        let mut dx: i32 = 0;
        let mut dy: i32 = 0;
        CGGetLastMouseDelta(&mut dx, &mut dy);
        (dx as f32, dy as f32)
    }
}

/// No-op cursor lock fallback on non-macOS targets.
#[cfg(not(target_os = "macos"))]
pub(crate) fn os_lock_cursor() {}

/// No-op cursor unlock fallback on non-macOS targets.
#[cfg(not(target_os = "macos"))]
pub(crate) fn os_unlock_cursor() {}

/// No-op mouse delta fallback on non-macOS targets.
///
/// # Returns
///
/// - `(f32, f32)` - Zero delta.
#[cfg(not(target_os = "macos"))]
pub(crate) fn os_poll_mouse_delta() -> (f32, f32) {
    (0.0, 0.0)
}
