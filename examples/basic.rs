//! Minimal borderless window showing one Fluent material.
//!
//! Run with:
//! `cargo run --example basic`
//! `cargo run --example basic -- mica light`
//! `cargo run --example basic -- acrylic-thin dark`
//!
//! Press Escape to close the window.

use windows_fluent_materials::windows::Foundation::Numerics::Vector2;
use windows_fluent_materials::windows::UI::Composition::Compositor;
use windows_fluent_materials::windows::Win32::Foundation::HWND;
use windows_fluent_materials::windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows_fluent_materials::windows::Win32::UI::WindowsAndMessaging::{WM_KEYDOWN, WS_POPUP};
use windows_fluent_materials::{AcrylicKind, Material, MaterialBrushFactory, Theme, window};

fn main() -> windows_fluent_materials::windows::core::Result<()> {
    let mut material = Material::acrylic();
    let mut theme = Theme::Dark;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "mica" => material = Material::mica(),
            "mica-alt" => material = Material::mica_alt(),
            "acrylic" => material = Material::acrylic(),
            "acrylic-base" => material = Material::Acrylic(AcrylicKind::Base),
            "acrylic-thin" => material = Material::Acrylic(AcrylicKind::Thin),
            "light" => theme = Theme::Light,
            "dark" => theme = Theme::Dark,
            other => {
                eprintln!("unknown argument: {other}");
                std::process::exit(2);
            }
        }
    }

    let window = windows_window::Window::new("Windows Fluent Materials")
        .style(WS_POPUP.0)
        .client_size(720, 480)
        .no_redirection_bitmap()
        .on_message(move |_, message, wparam, _| {
            if message == WM_KEYDOWN && wparam == VK_ESCAPE.0 as usize {
                windows_window::quit();
                return Some(0);
            }
            None
        })
        .create()?;

    let hwnd = HWND(window.hwnd());
    window::prepare_window(hwnd)?;
    let _dispatcher = window::create_dispatcher_queue_controller()?;
    let compositor = Compositor::new()?;
    let target = window::create_desktop_window_target(&compositor, hwnd, false)?;

    let (width, height) = window.client_size();
    let size = Vector2 { x: width as f32, y: height as f32 };
    let root = compositor.CreateContainerVisual()?;
    root.SetSize(size)?;

    let material_visual = compositor.CreateSpriteVisual()?;
    material_visual.SetSize(size)?;
    let geometry = compositor.CreateRoundedRectangleGeometry()?;
    geometry.SetSize(size)?;
    geometry.SetCornerRadius(Vector2 { x: 20.0, y: 20.0 })?;
    let clip = compositor.CreateGeometricClipWithGeometry(&geometry)?;
    material_visual.SetClip(&clip)?;

    match MaterialBrushFactory::new(&compositor, material, theme) {
        Ok(factory) => match factory.create_brush() {
            Ok(brush) => material_visual.SetBrush(&brush)?,
            Err(error) => {
                eprintln!("material brush unavailable, using fallback color: {error}");
                material_visual.SetBrush(&factory.create_fallback_brush()?)?;
            }
        },
        Err(error) => {
            eprintln!("material factory unavailable, using fallback color: {error}");
            let fallback = compositor.CreateColorBrush()?;
            fallback.SetColor(material.fallback_color(theme).to_color())?;
            material_visual.SetBrush(&fallback)?;
        }
    }

    root.Children()?.InsertAtTop(&material_visual)?;
    target.SetRoot(&root)?;

    windows_window::run_with(|| Ok(false))
}
