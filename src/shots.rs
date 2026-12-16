//! Screenshots: with LADLE_SHOTS=<dir>, the window renders itself to <dir>/<name>.png and closes.

use ferroui_base::media::imaging::{IBitmap, PngBitmapEncoderOptions, RenderTargetBitmap};
use ferroui_base::threading::{DispatcherPriority, DispatcherTimer};
use ferroui_base::{PixelSize, Ref, Vector, Visual};
use ferroui_controls::Window;
use std::path::{Path, PathBuf};
use std::time::Duration;

const SHOTS: &str = "LADLE_SHOTS";

/// Takes the picture of `window` when `LADLE_SHOTS` names a
/// directory, then closes it; does nothing otherwise.
pub fn capture_if_asked(window: &Ref<Window>, name: &'static str) {
    let Some(directory) = std::env::var_os(SHOTS).map(PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(&directory);
    let window = window.clone();
    let _timer = DispatcherTimer::run_once(
        move || {
            capture(&window, &directory.join(format!("{name}.png")));
            window.close();
        },
        // `LADLE_SHOTS_DELAY_MS` waits longer.
        Duration::from_millis(std::env::var("LADLE_SHOTS_DELAY_MS").ok().and_then(|ms| ms.parse().ok()).unwrap_or(1500)),
        DispatcherPriority::NORMAL,
    )
    .detach();
}

fn capture(window: &Ref<Window>, file: &Path) {
    let scaling = window.render_scaling();
    let size = window.client_size();
    let pixels = PixelSize::new((size.width * scaling).round() as i32, (size.height * scaling).round() as i32);
    let bitmap = RenderTargetBitmap::with_dpi(pixels, Vector::new(96.0 * scaling, 96.0 * scaling));
    let visual: Ref<Visual> = window.clone().upcast();
    bitmap.render(&visual);
    let mut out = Vec::new();
    match IBitmap::save(&*bitmap, &mut out, &PngBitmapEncoderOptions::default().into()).and_then(|()| std::fs::write(file, out)) {
        Ok(()) => println!("wrote {}", file.display()),
        Err(error) => eprintln!("could not write {}: {error}", file.display()),
    }
}

