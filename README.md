# windows-fluent-materials

Native Windows 11 Fluent backdrop materials for `Windows.UI.Composition`: **Mica**, **Mica Alt**, and **Desktop Acrylic** — without XAML, WinUI, or a Windows App SDK runtime dependency.

[![CI](https://github.com/veryboringhwl/windows-fluent-materials/actions/workflows/ci.yml/badge.svg)](https://github.com/veryboringhwl/windows-fluent-materials/actions/workflows/ci.yml)

> Unofficial community implementation. Not affiliated with or endorsed by Microsoft.

## Why this crate

Fluent materials are part of Windows, but reproducing the official Mica and Desktop Acrylic appearance outside WinUI means rebuilding undocumented composition effect graphs and controller defaults. This crate packages those pieces as a small, framework-agnostic library:

- Generic over windowing frameworks: the core API only needs a `Windows.UI.Composition.Compositor`; it does not assume WinUI, XAML, WPF, or any application schema.
- Optional window helpers cover the standard Win32 composition-window setup when you want them.
- No Windows App SDK runtime dependency: uses the `windows` crate directly.

## Features

- **Mica** and **Mica Alt** using the OS-provided `TryCreateBlurredWallpaperBackdropBrush`.
- **Desktop Acrylic** with all three official `DesktopAcrylicController` variants: `Default`, `Base`, and `Thin`.
- **Light and dark recipes** matching the Windows App SDK 2.7 controller defaults.
- **Cached effect factories**: compile the Direct2D graph once per `(material, theme)` and create brushes cheaply.
- **Host backdrop** for live Desktop Acrylic with the sigma-30 hard blur and luminosity/tint blend recipe.
- **Fallback brushes** using each recipe's fallback color for inactive states, policy fallback, or graceful degradation.
- **Optional window helpers** for the dispatcher queue, desktop composition target, DWM frame extension, and host backdrop attribute.
- **No Windows App SDK runtime dependency**.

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
use windows_fluent_materials::{AcrylicKind, Material, MaterialBrushFactory, Theme, window};

let material = Material::acrylic(); // Material::mica(), mica_alt(), Acrylic(AcrylicKind::Base), ...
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

// Optional fallback / inactive-state brush using the recipe fallback color:
let fallback = factory.create_fallback_brush()?;
```

See [`examples/basic.rs`](examples/basic.rs) for a complete borderless window with a rounded material clip, fallback handling, and keyboard close.

```powershell
cargo run --example basic
cargo run --example basic -- mica light
cargo run --example basic -- acrylic-thin dark
```

Arguments: `mica`, `mica-alt`, `acrylic`, `acrylic-base`, `acrylic-thin`, `light`, `dark`. Press **Escape** to close the example window.

## API overview

- `Material::Mica`, `Material::MicaAlt`, `Material::Acrylic(AcrylicKind)`, plus constructors `Material::mica()`, `Material::mica_alt()`, and `Material::acrylic()` (default Acrylic).
- `AcrylicKind::Default | Base | Thin`.
- `Theme::Light | Dark`, with `Theme::from_dark(bool)` and `From<bool>`.
- `material.recipe(theme)` returns `MaterialRecipe` with `tint`, `tint_opacity`, `luminosity_opacity`, `fallback`, and `blur_sigma`.
- `material.fallback_color(theme)` returns an `Rgb`; `Rgb::to_color()` / `Color::from(rgb)` converts it to `Windows.UI.Color`.
- `MaterialBrushFactory::new(&compositor, material, theme)` compiles the effect graph. `create_brush()` creates a fresh `CompositionEffectBrush`; `create_fallback_brush()` creates a solid `CompositionColorBrush` using the recipe fallback color. Recreate factories when the theme changes.
- Optional window helpers: `window::create_dispatcher_queue_controller()`, `window::create_desktop_window_target(...)`, `window::extend_frame_into_client_area(hwnd)`, `window::enable_host_backdrop(hwnd)`, and `window::prepare_window(hwnd)`.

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
- **Active appearance only**: this crate renders the active material appearance. It does not reproduce the system controller's active/inactive crossfade animation, battery saver/material policy fallback, or high-contrast substitution. Use `material.recipe(theme).fallback` or `MaterialBrushFactory::create_fallback_brush()` for your own policy and fallback rendering. Overlay windows that never take focus can simply keep rendering the active appearance.
- This crate uses public `Windows.UI.Composition` and Win32 APIs; it does not call private DWM APIs or load Windows App SDK binaries.

## License

MIT © 2026 veryboringhwl.
