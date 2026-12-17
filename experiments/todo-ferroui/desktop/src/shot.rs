//! With `TODO_FERROUI_SHOT=<file.png>`, the window renders itself into that
//! file once shown and closes. Used to verify the UI without a person.

use ferroui_base::media::imaging::{IBitmap, PngBitmapEncoderOptions, RenderTargetBitmap};
use ferroui_base::threading::{DispatcherPriority, DispatcherTimer};
use ferroui_base::{PixelSize, Ref, Vector, Visual};
use ferroui_controls::Window;
use std::path::PathBuf;
use std::time::Duration;

pub const SHOT: &str = "TODO_FERROUI_SHOT";

pub fn capture_if_asked(window: &Ref<Window>) {
    let Some(file) = std::env::var_os(SHOT).map(PathBuf::from) else { return };
    let window = window.clone();
    let _timer = DispatcherTimer::run_once(
        move || {
            let scaling = window.render_scaling();
            let size = window.client_size();
            let pixels = PixelSize::new((size.width * scaling).round() as i32, (size.height * scaling).round() as i32);
            let bitmap = RenderTargetBitmap::with_dpi(pixels, Vector::new(96.0 * scaling, 96.0 * scaling));
            let visual: Ref<Visual> = window.clone().upcast();
            bitmap.render(&visual);
            let mut out = Vec::new();
            match IBitmap::save(&*bitmap, &mut out, &PngBitmapEncoderOptions::default().into())
                .and_then(|()| std::fs::write(&file, out))
            {
                Ok(()) => println!("wrote {}", file.display()),
                Err(error) => eprintln!("could not write {}: {error}", file.display()),
            }
            window.close();
        },
        Duration::from_millis(1500),
        DispatcherPriority::NORMAL,
    )
    .detach();
}
