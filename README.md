# windows-fluent-materials

Native Windows 11 Fluent backdrop materials for `Windows.UI.Composition`: **Mica**, **Mica Alt**, and **Desktop Acrylic** — without XAML, WinUI, or a Windows App SDK runtime dependency.

[![CI](https://github.com/veryboringhwl/windows-fluent-materials/actions/workflows/ci.yml/badge.svg)](https://github.com/veryboringhwl/windows-fluent-materials/actions/workflows/ci.yml)

> Unofficial community implementation. Not affiliated with or endorsed by Microsoft.

## Features

- **Mica** and **Mica Alt** using the OS provided `TryCreateBlurredWallpaperBackdropBrush`.
- **Desktop Acrylic** with all three official `DesktopAcrylicController` variants: `Default`, `Base`, and `Thin`.
- **Light and dark recipes** matching the Windows App SDK 2.7 controller defaults.
- **Cached effect factories**: compile the Direct2D graph once per `(material, theme)` and create brushes cheaply.
- **System host backdrop** for live Desktop Acrylic with the same sigma-30 hard blur and luminosity/tint blend recipe.
- **Fallback colors** exposed in every recipe so callers can render a solid material when creation fails.
- **Small window helpers** for the required dispatcher queue, desktop composition target, DWM frame extension, and host backdrop attribute.
- **Zero Windows App SDK runtime dependency**: uses raw `Windows.UI.Composition` and Win32 APIs through the `windows` crate.

## Requirements

- Windows 11.
- A recent Rust toolchain with edition 2024 support.
- The pinned `microsoft/windows-rs` revision in `Cargo.toml` (latest Windows APIs).

## Installation

Until the crate is published on crates.io, depend on the repository:

```toml
[dependencies]
windows-fluent-materials = { git = "https://github.com/veryboringhwl/windows-fluent-materials" }
```

The crate re-exports its exact `windows` dependency as `windows_fluent_materials::windows`, so you do not need to add a matching `windows` dependency yourself.

## Quick start

Create a top-level window with `WS_EX_NOREDIRECTIONBITMAP`, then run the material setup on the UI thread:

```rust
use windows_fluent_materials::windows::UI::Composition::Compositor;
use windows_fluent_materials::{
    AcrylicKind, Material, MaterialBrushFactory, Theme, recipe, window,
};

let material = Material::acrylic(); // Or Acrylic(AcrylicKind::Base), Mica, MicaAlt
let theme = Theme::Dark;

// One dispatcher queue per UI thread; keep it alive with the window.
let _dispatcher = window::create_dispatcher_queue_controller()?;
let compositor = Compositor::new()?;

// Extends the DWM frame and enables DWMWA_USE_HOSTBACKDROPBRUSH for Acrylic.
window::prepare_window(hwnd)?;
let target = window::create_desktop_window_target(&compositor, hwnd, false)?;

let root = compositor.CreateContainerVisual()?;
// Size root and create a SpriteVisual for your client area (see the example).

let factory = MaterialBrushFactory::new(&compositor, material, theme)?;
let brush = factory.create_brush()?;
// Attach the brush to a SpriteVisual inside `root`, then:
target.SetRoot(&root)?;

// On failure, paint a solid shape with the recipe fallback color:
let fallback = recipe(material, theme).fallback.to_color();
```

See [`examples/basic.rs`](examples/basic.rs) for a complete borderless window with a rounded material clip, fallback handling, and keyboard close.

```powershell
cargo run --example basic
cargo run --example basic -- mica light
cargo run --example basic -- acrylic thin dark
```

Arguments: `mica`, `mica-alt`, `acrylic`, `acrylic-base`, `acrylic-thin`, `light`, `dark`. Press **Escape** to close the example window.

## API overview

- `Material::Mica`, `Material::MicaAlt`, `Material::Acrylic(AcrylicKind)`; `Material::acrylic()` is shorthand for `Acrylic(AcrylicKind::Default)`.
- `AcrylicKind::Default | Base | Thin`.
- `Theme::Light | Dark`, with `Theme::from_dark(bool)`.
- `recipe(material, theme) -> MaterialRecipe` exposes `tint`, `tint_opacity`, `luminosity_opacity`, `fallback`, and `blur_sigma`.
- `Rgb::to_color()` converts a fallback color to `Windows.UI.Color`.
- `MaterialBrushFactory::new(&compositor, material, theme)` compiles the effect graph; `create_brush()` creates a fresh `CompositionEffectBrush` for a visual. Recreate factories when the theme changes.
- `window::create_dispatcher_queue_controller()`, `window::create_desktop_window_target(...)`, and `window::prepare_window(hwnd)`.

## Recipe defaults

| Material | Theme | Tint | Tint opacity | Luminosity opacity | Fallback | Blur sigma |
| --- | --- | --- | --- | --- | --- | --- |
| Mica | Light | `#F3F3F3` | 0.5 | 1.0 | `#F3F3F3` | 0 |
| Mica | Dark | `#202020` | 0.8 | 1.0 | `#202020` | 0 |
| Mica Alt | Light | `#DADADA` | 0.5 | 1.0 | `#E8E8E8` | 0 |
| Mica Alt | Dark | `#0A0A0A` | 0.0 | 1.0 | `#202020` | 0 |
| Acrylic Default | Light | `#FCFCFC` | 0.0 | 0.85 | `#F9F9F9` | 30 |
| Acrylic Default | Dark | `#2C2C2C` | 0.15 | 0.96 | `#2C2C2C` | 30 |
| Acrylic Base | Light | `#F3F3F3` | 0.0 | 0.90 | `#EEEEEE` | 30 |
| Acrylic Base | Dark | `#202020` | 0.5 | 0.96 | `#1C1C1C` | 30 |
| Acrylic Thin | Light | `#D3D3D3` | 0.0 | 0.44 | `#D3D3D3` | 30 |
| Acrylic Thin | Dark | `#545454` | 0.0 | 0.64 | `#545454` | 30 |

## Fidelity notes

- **Mica / Mica Alt** use the OS `TryCreateBlurredWallpaperBackdropBrush` and the exact controller Base/BaseAlt defaults and luminosity + tint blend graph.
- **Desktop Acrylic** uses `CreateHostBackdropBrush` over the live window backdrop, the exact `DesktopAcrylicController` Default/Base/Thin defaults, and the WinUI sigma-30 hard Gaussian blur + luminosity/tint blend graph. Controlled pixel comparison against a live Windows App SDK 2.7.2 `DesktopAcrylicBackdrop` window matched color plateaus within +/-1–3 8-bit levels and matched the blur transition width.
- **No noise layer**: matching the Windows App SDK 2.7 controller, active Desktop Acrylic renders without grain. Earlier Windows App SDK versions or XAML `AcrylicBrush` may include noise.
- **Active appearance only**: this crate renders the active material appearance. It does not reproduce the system controller's active/inactive crossfade animation, battery saver/material policy fallback, or high-contrast substitution. Use `recipe(...).fallback` for your own policy and fallback rendering. Overlay windows that never take focus can simply keep rendering the active appearance.
- This crate uses public `Windows.UI.Composition` and Win32 APIs; it does not call private DWM APIs or load Windows App SDK binaries.

## License

MIT © 2026 veryboringhwl.
