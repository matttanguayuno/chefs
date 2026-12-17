//! The cooking video of Uno's LiveCookingPage: a `MediaPlayerElement` with compact transport
//! controls that starts playing CookingVideo.mp4 on its own, as
//! `<MediaPlayerElement AreTransportControlsEnabled="True" AutoPlay="True" Source="ms-appx:///Assets/Videos/CookingVideo.mp4">`
//! with `<MediaTransportControls IsCompact="True" />`.
//!
//! FerroUI's player and its controls come with the WinUI look only, the look Uno's controls
//! have too (the Material theme does not restyle them), so the WinUI theme is added to the
//! player alone. The video plays with Media Foundation on Windows, with GStreamer on Linux, and
//! with the page's own `<video>` in the browser. All three need a real GPU: on software
//! rendering the player says so instead of playing.

use ferroui_base::rendering::composition::{ElementComposition, ICompositionGpuInterop};
use ferroui_base::threading::{Dispatcher, DispatcherPriority, DispatcherTimer};
use ferroui_base::styling::IStyle;
use ferroui_base::Ref;
use ferroui_media::frames::FrameBudget;
use ferroui_media::{MediaError, MediaErrorKind};
use ferroui_media_controls::TextureFrameImporter;
use ferroui_media_video::{MediaPlayerProvider, MediaSource};
use ferroui_media_video_controls::MediaPlayerElement;
use ferroui_view::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

type Providers = (Rc<dyn MediaPlayerProvider>, Rc<dyn TextureFrameImporter>);

/// The player for the platform the app runs on.
fn providers(interop: &dyn ICompositionGpuInterop, budget: FrameBudget) -> Result<Providers, MediaError> {
    #[cfg(windows)]
    {
        Ok((
            Rc::new(ferroui_media_video_windows::WindowsVideoProvider {
                frames: ferroui_media_windows::WindowsFrameProducer::from_interop(interop, budget)?,
            }),
            Rc::new(ferroui_media_windows::NativeGlTextureImporter),
        ))
    }
    #[cfg(target_os = "linux")]
    {
        Ok((
            Rc::new(ferroui_media_video_linux::LinuxVideoProvider {
                frames: ferroui_media_linux::LinuxFrameSource::from_interop(interop, budget)?,
            }),
            Rc::new(ferroui_media_linux::NativeGlTextureImporter),
        ))
    }
    #[cfg(target_os = "emscripten")]
    {
        Ok((
            Rc::new(ferroui_media_video_browser::BrowserVideoProvider {
                frames: ferroui_media_browser::WebGlFrameProducer::from_interop(interop, budget)?,
            }),
            Rc::new(ferroui_media_browser::BrowserTextureImporter),
        ))
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "emscripten")))]
    {
        let _ = (interop, budget);
        Err(MediaError::new(MediaErrorKind::Unsupported, "No video player for this platform"))
    }
}

/// The video: inside the program on the desktop, beside the page in the browser (the web
/// page's wwwroot/Assets/Videos), so the page's download does not grow by it.
fn source() -> MediaSource {
    #[cfg(target_os = "emscripten")]
    {
        MediaSource::Url("Assets/Videos/CookingVideo.mp4".into())
    }
    #[cfg(not(target_os = "emscripten"))]
    {
        static VIDEO: &[u8] = include_bytes!("../assets/videos/CookingVideo.mp4");
        MediaSource::Resource { name: "CookingVideo.mp4".into(), content_type: "video/mp4".into(), encoded: VIDEO.into() }
    }
}

thread_local! {
    static WINUI: RefCell<Option<Rc<dyn IStyle>>> = const { RefCell::new(None) };
}

/// The WinUI theme, made once, for the player's controls.
fn winui_style() -> Rc<dyn IStyle> {
    WINUI.with(|w| w.borrow_mut().get_or_insert_with(|| ferroui_themes_winui::WinUITheme::new().as_style()).clone())
}

/// Opens the video once the player is on screen: the GPU it draws with is known only then.
fn open_when_shown(view: &Ref<MediaPlayerElement>) {
    let weak = view.downgrade();
    let pending = RefCell::new(Some(source()));
    DispatcherTimer::run(
        move || {
            let Some(view) = weak.upgrade() else { return false };
            let Some(visual) = ElementComposition::get_element_visual(&view) else { return true };
            let compositor = visual.compositor().clone();
            let Some(source) = pending.borrow_mut().take() else { return false };
            let weak = weak.clone();
            Dispatcher::ui_thread().spawn_local(async move {
                let result: Result<(), MediaError> = async {
                    let interop = compositor
                        .try_get_composition_gpu_interop()
                        .await
                        .ok_or_else(|| MediaError::new(MediaErrorKind::Unsupported, "No GPU for video"))?;
                    let Some(view) = weak.upgrade() else { return Ok(()) };
                    let budget = FrameBudget::new(Default::default());
                    // Lets the player recover by itself when the GPU is reset.
                    let again = budget.clone();
                    view.set_provider_factory(Some(Rc::new(move |interop: &dyn ICompositionGpuInterop| providers(interop, again.clone()))));
                    let (provider, importer) = providers(&*interop, budget)?;
                    view.set_source(source, provider, importer).await
                }
                .await;
                if let Err(error) = result {
                    eprintln!("chefs: the cooking video cannot play: {error}");
                }
            });
            false
        },
        Duration::from_millis(25),
        DispatcherPriority::NORMAL,
    )
    // Dropping the handle would stop the timer: it stops by itself once the video opens.
    .detach();
}

/// The player, `height` high, playing the cooking video.
pub fn player(height: f64) -> Element {
    border()
        .name("VideoPlayer")
        .height(height)
        .with(|host| {
            let view = MediaPlayerElement::new();
            view.styles().add(winui_style());
            view.set_autoplay(true);
            view.set_are_transport_controls_enabled(true);
            view.transport_controls().set_is_compact(true);
            host.set_child(Some(view.clone().upcast()));
            open_when_shown(&view);
        })
        .into()
}
