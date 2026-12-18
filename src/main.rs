//! A starter Xila application: a window, a label and a button.

// The guest API exists only on the WebAssembly target.
#[cfg(target_arch = "wasm32")]
mod application {
    use std::ffi::{CStr, CString};
    use wasm::*;

    // The name and the icon of the running application. `shortcuts/main.json`
    // holds the same values for the launcher.
    const NAME: &CStr = c"Xila Wasm App";
    const ICON_TEXT: &CStr = c"W";
    const ICON_COLOR: Color = Color {
        red: 64,
        green: 92,
        blue: 160,
    };

    pub fn run() -> Result<()> {
        // Fail here, not at a later call, on a Xila that is too old for this guest.
        require_graphics(GUEST_MINIMUM_MINOR, FEATURE_GRAPHICS)?;

        // SAFETY: the handles come from the graphics calls and the strings end with NUL.
        unsafe {
            let window = window_create()?;
            window_set_icon(window, ICON_TEXT.as_ptr(), ICON_COLOR)?;
            window_set_caption(window, NAME.as_ptr(), 0)?;
            object_set_flex_flow(window, FlexFlow::Column)?;
            object_set_flex_align(
                window,
                FlexAlign::Center,
                FlexAlign::Center,
                FlexAlign::Center,
            )?;

            let label = label_create(window)?;
            label_set_text(label, c"Button presses: 0".as_ptr())?;

            let button = button_create(window)?;
            let button_label = label_create(button)?;
            label_set_text(button_label, c"Press me".as_ptr())?;

            let mut presses = 0_u32;
            loop {
                // The guest sleeps here until the window has an event.
                let Some(event) = wait_for_window_event(window, WAIT_WITHOUT_TIME_LIMIT)? else {
                    continue;
                };
                if event.kind == EVENT_CLOSE_REQUESTED {
                    return Ok(());
                }
                if event.kind == EventCode::Clicked as u32 && event.target == button {
                    presses += 1;
                    let text = CString::new(format!("Button presses: {presses}")).unwrap();
                    label_set_text(label, text.as_ptr())?;
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn main() -> wasm::Result<()> {
    application::run()
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    println!("Build this app for wasm32-wasip1 to run it in Xila.");
}
