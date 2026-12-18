//! Window and composition setup helpers required by the material renderer.

use windows::System::DispatcherQueueController;
use windows::UI::Composition::Compositor;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DWMWA_USE_HOSTBACKDROPBRUSH, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::System::WinRT::{
    Composition::ICompositorDesktopInterop, CreateDispatcherQueueController, DQTAT_COM_ASTA,
    DQTYPE_THREAD_CURRENT, DispatcherQueueOptions,
};
use windows::Win32::UI::Controls::MARGINS;
use windows::core::{Interface, Result};

/// Creates a system dispatcher queue on the current thread.
///
/// The UI thread must have a dispatcher queue before creating a
/// [`Compositor`]. Fails if the current thread already has one. Keep the returned
/// controller alive for as long as the thread uses composition objects.
pub fn create_dispatcher_queue_controller() -> Result<DispatcherQueueController> {
    let options = DispatcherQueueOptions {
        dwSize: std::mem::size_of::<DispatcherQueueOptions>() as u32,
        threadType: DQTYPE_THREAD_CURRENT,
        apartmentType: DQTAT_COM_ASTA,
    };
    // SAFETY: `options` is fully initialized and targets the current thread.
    unsafe { CreateDispatcherQueueController(options) }
}

/// Creates a [`DesktopWindowTarget`] for a live top-level HWND on the calling thread.
pub fn create_desktop_window_target(
    compositor: &Compositor,
    hwnd: HWND,
    is_topmost: bool,
) -> Result<DesktopWindowTarget> {
    let interop: ICompositorDesktopInterop = compositor.cast()?;
    // SAFETY: `hwnd` is a live top-level window owned by the calling thread.
    unsafe { interop.CreateDesktopWindowTarget(hwnd, is_topmost) }
}

/// Extends the DWM frame into the entire client area.
///
/// Transparent composition windows normally call this so the DWM frame and
/// client area form one continuous surface.
pub fn extend_frame_into_client_area(hwnd: HWND) -> Result<()> {
    let margins =
        MARGINS { cxLeftWidth: -1, cxRightWidth: -1, cyTopHeight: -1, cyBottomHeight: -1 };
    // SAFETY: `hwnd` is a live top-level window and `margins` remains valid for the call.
    unsafe { DwmExtendFrameIntoClientArea(hwnd, &margins) }
}

/// Enables `DWMWA_USE_HOSTBACKDROPBRUSH` for live host backdrop sampling.
///
/// Desktop Acrylic requires this attribute so its host backdrop brush samples
/// the live desktop/window backdrop instead of returning black. The attribute
/// is harmless for windows that only use Mica or Mica Alt.
pub fn enable_host_backdrop(hwnd: HWND) -> Result<()> {
    let enable_host_backdrop: i32 = 1;
    // SAFETY: `hwnd` is a live top-level window; the attribute pointer and byte
    // length describe a valid `i32` for the duration of the call.
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_HOSTBACKDROPBRUSH,
            &enable_host_backdrop as *const i32 as *const core::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        )
    }
}

/// Prepares a top-level window for transparent composition content and live host backdrop sampling.
///
/// This calls [`extend_frame_into_client_area`] and [`enable_host_backdrop`].
/// Create the window with `WS_EX_NOREDIRECTIONBITMAP` so its client area is
/// rendered solely by composition.
pub fn prepare_window(hwnd: HWND) -> Result<()> {
    extend_frame_into_client_area(hwnd)?;
    enable_host_backdrop(hwnd)
}
