use std::sync::Mutex;

use windows::Foundation::{IPropertyValue, PropertyValue};
use windows::Graphics::Effects::{
    IGraphicsEffect, IGraphicsEffect_Impl, IGraphicsEffectSource, IGraphicsEffectSource_Impl,
};
use windows::UI::Composition::{
    CompositionColorBrush, CompositionEffectBrush, CompositionEffectFactory,
    CompositionEffectSourceParameter, Compositor,
};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_BLEND_MODE, D2D1_BLEND_MODE_COLOR, D2D1_BLEND_MODE_LUMINOSITY, D2D1_BORDER_MODE,
    D2D1_BORDER_MODE_HARD, D2D1_COMPOSITE_MODE, D2D1_COMPOSITE_MODE_SOURCE_OVER,
};
use windows::Win32::Graphics::Direct2D::{
    CLSID_D2D1Blend, CLSID_D2D1Composite, CLSID_D2D1Flood, CLSID_D2D1GaussianBlur,
    D2D1_GAUSSIANBLUR_OPTIMIZATION, D2D1_GAUSSIANBLUR_OPTIMIZATION_BALANCED,
};
use windows::Win32::System::WinRT::Graphics::Direct2D::{
    GRAPHICS_EFFECT_PROPERTY_MAPPING, IGraphicsEffectD2D1Interop, IGraphicsEffectD2D1Interop_Impl,
};
use windows::core::{
    AgileReference, ComObject, Error, GUID, HRESULT, HSTRING, Interface, PCWSTR, Result,
};

use crate::material::{Material, MaterialRecipe, Rgb, Theme};

const BACKDROP_SOURCE: &str = "Backdrop";
const BLURRED_WALLPAPER_BACKDROP_SOURCE: &str = "BlurredWallpaperBackdrop";
const E_INVALIDARG: HRESULT = HRESULT(0x8007_0057_u32 as i32);
const E_FAIL: HRESULT = HRESULT(0x8000_4005_u32 as i32);

/// Cached composition effect factory for one material and theme.
///
/// Construct one factory per `(material, theme)` for a [`Compositor`] and call
/// [`Self::create_brush`] whenever a new visual needs the material. The factory
/// retains the compositor it was created from and must be used on that
/// compositor's UI thread.
pub struct MaterialBrushFactory {
    compositor: Compositor,
    material: Material,
    recipe: MaterialRecipe,
    factory: CompositionEffectFactory,
}

impl MaterialBrushFactory {
    /// Compiles the material effect graph for the given compositor, material, and theme.
    pub fn new(compositor: &Compositor, material: Material, theme: Theme) -> Result<Self> {
        let recipe = material.recipe(theme);
        let root = build_effect_graph(material, recipe)?;
        let factory = compositor.CreateEffectFactory(&root.effect)?;
        Ok(Self { compositor: compositor.clone(), material, recipe, factory })
    }

    /// Returns the material variant this factory renders.
    #[must_use]
    pub const fn material(&self) -> Material {
        self.material
    }

    /// Returns the resolved recipe this factory was built from.
    #[must_use]
    pub const fn recipe(&self) -> MaterialRecipe {
        self.recipe
    }

    /// Creates a fresh brush with its system backdrop source bound.
    ///
    /// Mica and Mica Alt bind `TryCreateBlurredWallpaperBackdropBrush`;
    /// Acrylic binds `CreateHostBackdropBrush`, which requires the target window
    /// to enable host backdrop sampling (see [`crate::window::prepare_window`]).
    pub fn create_brush(&self) -> Result<CompositionEffectBrush> {
        let brush = self.factory.CreateBrush()?;
        match self.material {
            Material::Mica | Material::MicaAlt => {
                let backdrop = self.compositor.TryCreateBlurredWallpaperBackdropBrush()?;
                brush.SetSourceParameter(
                    &HSTRING::from(BLURRED_WALLPAPER_BACKDROP_SOURCE),
                    &backdrop,
                )?;
            }
            Material::Acrylic(_) => {
                let backdrop = self.compositor.CreateHostBackdropBrush()?;
                brush.SetSourceParameter(&HSTRING::from(BACKDROP_SOURCE), &backdrop)?;
            }
        }
        Ok(brush)
    }

    /// Creates an opaque solid brush using the recipe's fallback color.
    ///
    /// This is intended for inactive-window states, material policy fallback,
    /// and graceful degradation when brush creation fails.
    pub fn create_fallback_brush(&self) -> Result<CompositionColorBrush> {
        let brush = self.compositor.CreateColorBrush()?;
        brush.SetColor(self.recipe.fallback.to_color())?;
        Ok(brush)
    }
}

struct EffectNode {
    effect: IGraphicsEffect,
    source: IGraphicsEffectSource,
}

#[derive(Clone, Copy)]
enum EffectProperty {
    Single(f32),
    UInt32(u32),
    SingleArray4([f32; 4]),
}

impl EffectProperty {
    fn to_value(self) -> Result<IPropertyValue> {
        let inspectable = match self {
            Self::Single(value) => PropertyValue::CreateSingle(value)?,
            Self::UInt32(value) => PropertyValue::CreateUInt32(value)?,
            Self::SingleArray4(values) => PropertyValue::CreateSingleArray(&values)?,
        };
        Interface::cast::<IPropertyValue>(&inspectable)
    }
}

#[windows::core::implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct D2DEffect {
    effect_id: GUID,
    name: Mutex<HSTRING>,
    properties: Vec<EffectProperty>,
    sources: Vec<AgileReference<IGraphicsEffectSource>>,
}

impl IGraphicsEffect_Impl for D2DEffect_Impl {
    fn Name(&self) -> Result<HSTRING> {
        self.name
            .lock()
            .map(|name| name.clone())
            .map_err(|_| Error::new(E_FAIL, "effect name lock poisoned"))
    }

    fn SetName(&self, name: &HSTRING) -> Result<()> {
        let mut slot =
            self.name.lock().map_err(|_| Error::new(E_FAIL, "effect name lock poisoned"))?;
        *slot = name.clone();
        Ok(())
    }
}

impl IGraphicsEffectSource_Impl for D2DEffect_Impl {}

impl IGraphicsEffectD2D1Interop_Impl for D2DEffect_Impl {
    fn GetEffectId(&self) -> Result<GUID> {
        Ok(self.effect_id)
    }

    fn GetNamedPropertyMapping(
        &self,
        _name: &PCWSTR,
        _index: *mut u32,
        _mapping: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING,
    ) -> Result<()> {
        Err(Error::from_hresult(E_INVALIDARG))
    }

    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(self.properties.len() as u32)
    }

    fn GetProperty(&self, index: u32) -> Result<IPropertyValue> {
        self.properties
            .get(index as usize)
            .ok_or_else(|| Error::from_hresult(E_INVALIDARG))?
            .to_value()
    }

    fn GetSource(&self, index: u32) -> Result<IGraphicsEffectSource> {
        self.sources.get(index as usize).ok_or_else(|| Error::from_hresult(E_INVALIDARG))?.resolve()
    }

    fn GetSourceCount(&self) -> Result<u32> {
        Ok(self.sources.len() as u32)
    }
}

fn effect_source_parameter(name: &str) -> Result<IGraphicsEffectSource> {
    let parameter = CompositionEffectSourceParameter::Create(&HSTRING::from(name))?;
    Interface::cast(&parameter)
}

impl EffectNode {
    fn new(
        effect_id: GUID,
        properties: Vec<EffectProperty>,
        sources: Vec<IGraphicsEffectSource>,
    ) -> Result<Self> {
        let sources = sources
            .iter()
            .map(AgileReference::new)
            .collect::<Result<Vec<AgileReference<IGraphicsEffectSource>>>>()?;
        let object = ComObject::new(D2DEffect {
            effect_id,
            name: Mutex::new(HSTRING::new()),
            properties,
            sources,
        });
        Ok(Self {
            effect: object.to_interface::<IGraphicsEffect>(),
            source: object.to_interface::<IGraphicsEffectSource>(),
        })
    }

    fn color_source(rgb: Rgb, alpha: f32) -> Result<Self> {
        let [r, g, b] = rgb.components();
        Self::new(CLSID_D2D1Flood, vec![EffectProperty::SingleArray4([r, g, b, alpha])], Vec::new())
    }

    fn blend(
        mode: D2D1_BLEND_MODE,
        background: &IGraphicsEffectSource,
        foreground: &IGraphicsEffectSource,
    ) -> Result<Self> {
        Self::new(
            CLSID_D2D1Blend,
            vec![EffectProperty::UInt32(mode.0 as u32)],
            vec![background.clone(), foreground.clone()],
        )
    }

    fn gaussian_blur(
        source: &IGraphicsEffectSource,
        sigma: f32,
        optimization: D2D1_GAUSSIANBLUR_OPTIMIZATION,
        border_mode: D2D1_BORDER_MODE,
    ) -> Result<Self> {
        Self::new(
            CLSID_D2D1GaussianBlur,
            vec![
                EffectProperty::Single(sigma),
                EffectProperty::UInt32(optimization.0 as u32),
                EffectProperty::UInt32(border_mode.0 as u32),
            ],
            vec![source.clone()],
        )
    }

    fn composite(
        destination: &IGraphicsEffectSource,
        source: &IGraphicsEffectSource,
        mode: D2D1_COMPOSITE_MODE,
    ) -> Result<Self> {
        Self::new(
            CLSID_D2D1Composite,
            vec![EffectProperty::UInt32(mode.0 as u32)],
            vec![destination.clone(), source.clone()],
        )
    }
}

fn build_effect_graph(material: Material, recipe: MaterialRecipe) -> Result<EffectNode> {
    let luminosity_color = EffectNode::color_source(recipe.tint, recipe.luminosity_opacity)?;
    let tint_color = EffectNode::color_source(recipe.tint, recipe.tint_opacity)?;

    match material {
        Material::Mica | Material::MicaAlt => {
            let backdrop = effect_source_parameter(BLURRED_WALLPAPER_BACKDROP_SOURCE)?;
            blend_material_layers(&backdrop, &luminosity_color, &tint_color)
        }
        Material::Acrylic(_) => {
            let backdrop = effect_source_parameter(BACKDROP_SOURCE)?;
            let opaque_fallback = EffectNode::color_source(recipe.fallback, 1.0)?;
            let blended = EffectNode::composite(
                &opaque_fallback.source,
                &backdrop,
                D2D1_COMPOSITE_MODE_SOURCE_OVER,
            )?;
            let blurred = EffectNode::gaussian_blur(
                &blended.source,
                recipe.blur_sigma,
                D2D1_GAUSSIANBLUR_OPTIMIZATION_BALANCED,
                D2D1_BORDER_MODE_HARD,
            )?;
            blend_material_layers(&blurred.source, &luminosity_color, &tint_color)
        }
    }
}

fn blend_material_layers(
    backdrop: &IGraphicsEffectSource,
    luminosity_color: &EffectNode,
    tint_color: &EffectNode,
) -> Result<EffectNode> {
    let luminosity_blend =
        EffectNode::blend(D2D1_BLEND_MODE_COLOR, backdrop, &luminosity_color.source)?;
    EffectNode::blend(D2D1_BLEND_MODE_LUMINOSITY, &luminosity_blend.source, &tint_color.source)
}
