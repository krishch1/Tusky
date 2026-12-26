//! A piece of glass: backdrop, tint, rim, shadow and content that all follow one shape.
//!
//! The shape is five numbers in one property set. Springs run on those numbers inside the
//! compositor, and everything else is an expression of them, so no part can lag behind another.
use crate::effect::Effect;
use crate::gfx::Gfx;
use smooth_motion::{Animated, Spring};
use smooth_shapes::color::{Color, Palette};
use smooth_shapes::{rect, Rect};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Foundation::{IReference, PropertyValue, TimeSpan};
use windows::Graphics::Effects::IGraphicsEffectSource;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

pub fn ui_color(c: Color) -> windows::UI::Color {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    windows::UI::Color { A: q(c.a), R: q(c.r), G: q(c.g), B: q(c.b) }
}
pub fn single(v: f32) -> Result<IReference<f32>> {
    PropertyValue::CreateSingle(v)?.cast()
}
pub fn span(d: Duration) -> TimeSpan {
    TimeSpan { Duration: (d.as_nanos() / 100) as i64 }
}

/// How the glass is made; shared by all pieces on one screen.
#[derive(Clone)]
pub enum Backdrop {
    /// What is behind the window, blurred live by the compositor.
    Live(CompositionBrush),
    /// The wallpaper, blurred once. Placed at the origin of the overlay.
    Wallpaper(CompositionBrush),
    Solid,
}

impl Backdrop {
    pub fn live(gfx: &Gfx, blur: f32, saturation: f32) -> Result<Self> {
        let source = gfx.compositor.CreateHostBackdropBrush()?.cast()?;
        Self::filter(gfx, &source, blur, saturation).map(Self::Live)
    }

    pub fn wallpaper(gfx: &Gfx, source: &CompositionBrush, blur: f32, saturation: f32) -> Result<Self> {
        Self::filter(gfx, source, blur, saturation).map(Self::Wallpaper)
    }

    fn filter(gfx: &Gfx, source: &CompositionBrush, blur: f32, saturation: f32) -> Result<CompositionBrush> {
        if blur == 0.0 && saturation == 1.0 {
            return Ok(source.clone());
        }
        let c = &gfx.compositor;
        let input = CompositionEffectSourceParameter::Create(h!("behind"))?;
        let input = if blur > 0.0 { Effect::blur(input.cast()?, blur).cast()? } else { input.cast()? };
        let fx = Effect::saturation(input, saturation);
        let brush = c.CreateEffectFactory(&fx)?.CreateBrush()?;
        brush.SetSourceParameter(h!("behind"), source)?;
        brush.cast()
    }
}

pub struct GlassStyle {
    pub backdrop: Backdrop,
    pub shadow: CompositionNineGridBrush,
    pub shadow_reach: f32,
    pub shadow_opacity: f32,
    pub shadow_offset: f32,
    pub opacity: f32,
}

/// Default shadow parameters for floating panels and compact bar islands.
pub const PANEL_SHADOW_REACH: f32 = 34.0;
pub const PANEL_SHADOW_CORNER: f32 = 22.0;
pub const BAR_SHADOW_REACH: f32 = 14.0;
pub const BAR_SHADOW_CORNER: f32 = 18.0;
pub const BAR_SHADOW_SCALE: f32 = 0.65;

impl GlassStyle {
    pub fn new(gfx: &Rc<Gfx>, scale: f32, softness: f32) -> Result<GlassStyle> {
        Self::with_shadow(gfx, scale, softness, PANEL_SHADOW_REACH, PANEL_SHADOW_CORNER)
    }
    /// Tighter contact shadow for bar islands so halos do not bleed far over active apps.
    pub fn bar(gfx: &Rc<Gfx>, scale: f32, softness: f32) -> Result<GlassStyle> {
        Self::with_shadow(gfx, scale, softness, BAR_SHADOW_REACH, BAR_SHADOW_CORNER)
    }
    fn with_shadow(gfx: &Rc<Gfx>, scale: f32, softness: f32, reach_u: f32, corner_u: f32) -> Result<GlassStyle> {
        let (reach, corner) = ((reach_u * scale * softness).round().max(1.0), (corner_u * scale).round());
        let inset = reach + corner;
        let n = (inset * 2.0) as u32 + 2;
        // Bake at unit strength so dark/light transitions animate shadow.Opacity without rebuilding bitmaps.
        let px = shadow_pixels(n, reach, corner, 1.0);
        let layer = gfx.layer()?;
        layer.paint(n as f32, n as f32, 1.0, |p| p.raw(n, n, &px))?;
        layer.stretch()?;
        let nine = gfx.compositor.CreateNineGridBrush()?;
        nine.SetInsets(inset)?;
        nine.SetSource(layer.brush())?;
        Ok(GlassStyle { backdrop: Backdrop::Solid, shadow: nine, shadow_reach: reach, shadow_opacity: 1.0, shadow_offset: 0.0, opacity: 1.0 })
    }
}

fn shadow_pixels(n: u32, reach: f32, corner: f32, strength: f32) -> Vec<u8> {
    let half = n as f32 / 2.0;
    let edge = half - reach;
    let mut out = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let (px, py) = ((x as f32 + 0.5 - half).abs(), (y as f32 + 0.5 - half).abs());
            let (qx, qy) = (px - edge + corner, py - edge + corner);
            let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - corner;
            // A wide soft fall-off plus a tight contact shadow.
            let soft = (1.0 - (d / reach + 0.12).clamp(0.0, 1.0)).powi(3) * 0.62;
            let tight = (1.0 - (d / (reach * 0.22)).clamp(0.0, 1.0)).powi(2) * 0.30;
            let a = ((soft + tight) * strength).clamp(0.0, 1.0);
            out.extend_from_slice(&[0, 0, 0, (a * 255.0).round() as u8]);
        }
    }
    out
}

/// Where a piece of glass is, in physical pixels of its overlay. `ax`/`ay` say which point of it
/// stays put while it grows: `(0.5, 1.0)` is the middle of the bottom edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub rect: Rect,
    pub radius: f32,
}

pub struct Glass {
    gfx: Rc<Gfx>,
    pub root: ContainerVisual,
    props: CompositionPropertySet,
    backdrop: SpriteVisual,
    tint: SpriteVisual,
    shadow: SpriteVisual,
    rim: ShapeVisual,
    /// Clipped to the shape; its origin is the overlay's origin.
    pub content: ContainerVisual,
    /// Not clipped; its origin is the overlay's origin too.
    pub above: ContainerVisual,
    anchor: Cell<(f32, f32)>,
    values: RefCell<[Animated; 5]>,
    visible: Cell<bool>,
    pressed: Cell<bool>,
    lifted: Cell<f32>,
    fade_until: Cell<Option<Instant>>,
    /// Blurs what other glass of the same window shows underneath.
    frost: RefCell<Option<SpriteVisual>>,
    /// Cached brushes and stops so tint/theme transitions animate in place without reallocating.
    tint_stops: RefCell<Option<(CompositionColorGradientStop, CompositionColorGradientStop)>>,
    rim_stops: RefCell<Option<(CompositionColorGradientStop, CompositionColorGradientStop)>>,
    tint_colors: Cell<Option<(Color, Color)>>,
    rim_colors: Cell<Option<(Color, Color)>>,
    solid_brush: RefCell<Option<CompositionColorBrush>>,
    solid_color: Cell<Option<Color>>,
    backdrop_kind: Cell<u8>,
    backdrop_brush: RefCell<Option<CompositionBrush>>,
    backdrop_opacity: Cell<Option<f32>>,
    frost_state: Cell<Option<bool>>,
    shadow_geometry: Cell<Option<(f32, f32)>>,
    shadow_opacity: Cell<Option<f32>>,
}

const NAMES: [&HSTRING; 5] = [h!("px"), h!("py"), h!("w"), h!("h"), h!("r")];

impl Glass {
    pub fn new(gfx: &Rc<Gfx>, overlay: (f32, f32)) -> Result<Glass> {
        let c = &gfx.compositor;
        let props = c.CreatePropertySet()?;
        for n in NAMES.iter().chain(&[h!("ax"), h!("ay")]) {
            props.InsertScalar(n, 0.0)?;
        }
        let expr = |e: &HSTRING| -> Result<ExpressionAnimation> {
            let x = c.CreateExpressionAnimationWithExpression(e)?;
            x.SetReferenceParameter(h!("g"), &props)?;
            Ok(x)
        };
        const POS: &str = "Vector2(g.px - g.w * g.ax, g.py - g.h * g.ay)";
        let pos2 = expr(&HSTRING::from(POS))?;
        let pos3 = expr(&HSTRING::from("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay, 0)"))?;
        let size = expr(h!("Vector2(g.w, g.h)"))?;
        let radius = expr(h!("Vector2(Max(0, Min(g.r, Min(g.w, g.h) / 2)), Max(0, Min(g.r, Min(g.w, g.h) / 2)))"))?;

        let geo = c.CreateRoundedRectangleGeometry()?;
        geo.StartAnimation(h!("Offset"), &pos2)?;
        geo.StartAnimation(h!("Size"), &size)?;
        geo.StartAnimation(h!("CornerRadius"), &radius)?;

        let root = c.CreateContainerVisual()?;
        let shadow = c.CreateSpriteVisual()?;
        let body = c.CreateContainerVisual()?;
        body.SetSize(Vector2 { X: overlay.0, Y: overlay.1 })?;
        body.SetClip(&c.CreateGeometricClipWithGeometry(&geo)?)?;
        let (backdrop, tint) = (c.CreateSpriteVisual()?, c.CreateSpriteVisual()?);
        for v in [&backdrop, &tint] {
            v.StartAnimation(h!("Offset"), &pos3)?;
            v.StartAnimation(h!("Size"), &size)?;
            body.Children()?.InsertAtTop(v)?;
        }
        let content = c.CreateContainerVisual()?;
        body.Children()?.InsertAtTop(&content)?;
        let above = c.CreateContainerVisual()?;

        let rim = c.CreateShapeVisual()?;
        rim.SetSize(Vector2 { X: overlay.0, Y: overlay.1 })?;
        let line = c.CreateRoundedRectangleGeometry()?;
        line.StartAnimation(h!("Offset"), &expr(h!("Vector2(g.px - g.w * g.ax + 0.5, g.py - g.h * g.ay + 0.5)"))?)?;
        line.StartAnimation(h!("Size"), &expr(h!("Vector2(Max(g.w - 1, 0), Max(g.h - 1, 0))"))?)?;
        line.StartAnimation(h!("CornerRadius"), &expr(h!("Vector2(Max(0, Min(g.r, Min(g.w, g.h) / 2) - 0.5), Max(0, Min(g.r, Min(g.w, g.h) / 2) - 0.5))"))?)?;
        let shape = c.CreateSpriteShapeWithGeometry(&line)?;
        shape.SetStrokeThickness(1.0)?;
        rim.Shapes()?.Append(&shape)?;

        let kids = root.Children()?;
        kids.InsertAtTop(&shadow)?;
        kids.InsertAtTop(&body)?;
        kids.InsertAtTop(&rim)?;
        kids.InsertAtTop(&above)?;
        root.SetIsVisible(false)?;
        Ok(Glass {
            gfx: gfx.clone(),
            root,
            props,
            backdrop,
            tint,
            shadow,
            rim,
            content,
            above,
            anchor: Cell::new((0.0, 0.0)),
            values: RefCell::new([Animated::new(0.0); 5]),
            visible: Cell::new(false),
            pressed: Cell::new(false),
            lifted: Cell::new(0.0),
            fade_until: Cell::new(None),
            frost: RefCell::new(None),
            tint_stops: RefCell::new(None),
            rim_stops: RefCell::new(None),
            tint_colors: Cell::new(None),
            rim_colors: Cell::new(None),
            solid_brush: RefCell::new(None),
            solid_color: Cell::new(None),
            backdrop_kind: Cell::new(0),
            backdrop_brush: RefCell::new(None),
            backdrop_opacity: Cell::new(None),
            frost_state: Cell::new(None),
            shadow_geometry: Cell::new(None),
            shadow_opacity: Cell::new(None),
        })
    }

    /// For glass that lies on other glass. The live backdrop only knows what is behind the window, so
    /// without this the text underneath would shine through. Call it before `style`.
    pub fn over(&self) -> Result<()> {
        let v = self.gfx.compositor.CreateSpriteVisual()?;
        v.StartAnimation(h!("Offset"), &self.expr(h!("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay, 0)"))?)?;
        v.StartAnimation(h!("Size"), &self.expr(h!("Vector2(g.w, g.h)"))?)?;
        self.backdrop.Parent()?.Children()?.InsertAbove(&v, &self.backdrop)?;
        self.frost.replace(Some(v));
        Ok(())
    }
    /// A formula in which `g` is the shape.
    fn expr(&self, e: &HSTRING) -> Result<ExpressionAnimation> {
        let x = self.gfx.compositor.CreateExpressionAnimationWithExpression(e)?;
        x.SetReferenceParameter(h!("g"), &self.props)?;
        Ok(x)
    }

    pub fn style(&self, s: &GlassStyle, p: &Palette) -> Result<()> {
        self.style_smooth(s, p, Duration::ZERO)
    }

    /// Apply glass backdrop, tint, rim, and shadow style, smoothly animating colors and shadow
    /// opacity in place when `time` is non-zero without reallocating brushes or bitmaps.
    pub fn style_smooth(&self, s: &GlassStyle, p: &Palette, time: Duration) -> Result<()> {
        let c = &self.gfx.compositor;
        let kind: u8 = match &s.backdrop {
            Backdrop::Solid => 1,
            Backdrop::Wallpaper(_) => 2,
            Backdrop::Live(_) => 3,
        };
        let was_kind = self.backdrop_kind.replace(kind);
        match &s.backdrop {
            Backdrop::Live(b) | Backdrop::Wallpaper(b) => {
                let mut cached = self.backdrop_brush.borrow_mut();
                if cached.as_ref() != Some(b) {
                    self.backdrop.SetBrush(b)?;
                    *cached = Some(b.clone());
                }
                self.solid_color.set(None);
            }
            Backdrop::Solid => {
                let brush = {
                    let mut slot = self.solid_brush.borrow_mut();
                    match slot.as_ref() {
                        Some(b) => b.clone(),
                        None => {
                            let b = c.CreateColorBrushWithColor(ui_color(p.solid))?;
                            *slot = Some(b.clone());
                            b
                        }
                    }
                };
                if was_kind != 1 {
                    self.backdrop.SetBrush(&brush)?;
                    paint_color(&brush, p.solid, Duration::ZERO, false)?;
                } else if self.solid_color.get() != Some(p.solid) {
                    paint_color(&brush, p.solid, time, true)?;
                }
                self.solid_color.set(Some(p.solid));
                self.backdrop_brush.borrow_mut().take();
            }
        }
        if self.backdrop_opacity.replace(Some(s.opacity)) != Some(s.opacity) {
            self.backdrop.SetOpacity(s.opacity)?;
        }
        if let Some(f) = self.frost.borrow().clone() {
            let live = matches!(s.backdrop, Backdrop::Live(_));
            if self.frost_state.replace(Some(live)) != Some(live) {
                if live {
                    let src = CompositionEffectSourceParameter::Create(h!("below"))?;
                    let brush = c.CreateEffectFactory(&Effect::blur(src.cast::<IGraphicsEffectSource>()?, PANEL_SHADOW_REACH * 0.6))?.CreateBrush()?;
                    brush.SetSourceParameter(h!("below"), &c.CreateBackdropBrush()?)?;
                    f.SetBrush(&brush)?;
                }
                f.SetIsVisible(live)?;
            }
        }
        // Re-bind backdrop geometry expressions only when switching between wallpaper and screen-aligned modes.
        if (was_kind == 2) != (kind == 2) || was_kind == 0 {
            let expr = |e: &HSTRING| self.expr(e);
            if kind == 2 {
                self.backdrop.StopAnimation(h!("Offset"))?;
                self.backdrop.StopAnimation(h!("Size"))?;
                self.backdrop.SetOffset(Vector3::default())?;
                self.backdrop.SetSize(self.rim.Size()?)?;
            } else {
                self.backdrop.StartAnimation(h!("Offset"), &expr(h!("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay, 0)"))?)?;
                self.backdrop.StartAnimation(h!("Size"), &expr(h!("Vector2(g.w, g.h)"))?)?;
            }
        }

        let tint_target = (p.tint.0.alpha(p.tint.0.a * s.opacity), p.tint.1.alpha(p.tint.1.a * s.opacity));
        let cached_tint = self.tint_stops.borrow().clone();
        if let Some((top, bot)) = cached_tint {
            let prev = self.tint_colors.replace(Some(tint_target));
            if prev != Some(tint_target) {
                paint_color(&top, tint_target.0, time, prev.is_some())?;
                paint_color(&bot, tint_target.1, time, prev.is_some())?;
            }
        } else {
            let tint = c.CreateLinearGradientBrush()?;
            tint.SetStartPoint(Vector2 { X: 0.0, Y: 0.0 })?;
            tint.SetEndPoint(Vector2 { X: 0.0, Y: 1.0 })?;
            let top = c.CreateColorGradientStopWithOffsetAndColor(0.0, ui_color(tint_target.0))?;
            let bot = c.CreateColorGradientStopWithOffsetAndColor(1.0, ui_color(tint_target.1))?;
            tint.ColorStops()?.Append(&top)?;
            tint.ColorStops()?.Append(&bot)?;
            self.tint.SetBrush(&tint)?;
            self.tint_stops.replace(Some((top, bot)));
            self.tint_colors.set(Some(tint_target));
        }

        let rim_target = (p.rim, p.rim.alpha(p.rim.a * 0.3));
        let cached_rim = self.rim_stops.borrow().clone();
        if let Some((top, bot)) = cached_rim {
            let prev = self.rim_colors.replace(Some(rim_target));
            if prev != Some(rim_target) {
                paint_color(&top, rim_target.0, time, prev.is_some())?;
                paint_color(&bot, rim_target.1, time, prev.is_some())?;
            }
        } else {
            let rim = c.CreateLinearGradientBrush()?;
            rim.SetStartPoint(Vector2 { X: 0.0, Y: 0.0 })?;
            rim.SetEndPoint(Vector2 { X: 0.0, Y: 1.0 })?;
            let top = c.CreateColorGradientStopWithOffsetAndColor(0.0, ui_color(rim_target.0))?;
            let bot = c.CreateColorGradientStopWithOffsetAndColor(1.0, ui_color(rim_target.1))?;
            rim.ColorStops()?.Append(&top)?;
            rim.ColorStops()?.Append(&bot)?;
            self.rim.Shapes()?.GetAt(0)?.cast::<CompositionSpriteShape>()?.SetStrokeBrush(&rim)?;
            self.rim_stops.replace(Some((top, bot)));
            self.rim_colors.set(Some(rim_target));
        }

        let geometry = (s.shadow_reach, s.shadow_offset);
        let previous = self.shadow_geometry.replace(Some(geometry));
        if previous.is_none() || self.shadow.Brush()? != s.shadow.cast::<CompositionBrush>()? {
            self.shadow.SetBrush(&s.shadow)?;
        }
        if previous != Some(geometry) {
            let r = s.shadow_reach;
            let expr = |e: &HSTRING| self.expr(e);
            self.shadow.StartAnimation(h!("Offset"), &expr(&HSTRING::from(format!("Vector3(g.px - g.w * g.ax - {r}, g.py - g.h * g.ay - {r} + {}, 0)", s.shadow_offset)))?)?;
            self.shadow.StartAnimation(h!("Size"), &expr(&HSTRING::from(format!("Vector2(g.w + {}, g.h + {})", r * 2.0, r * 2.0)))?)?;
        }
        let op = s.shadow_opacity.clamp(0.0, 1.0);
        if self.shadow_opacity.replace(Some(op)) != Some(op) {
            fade(&self.shadow, None, op, time, Duration::ZERO)?;
        }
        Ok(())
    }

    pub fn resize_overlay(&self, w: f32, h: f32) -> Result<()> {
        let s = Vector2 { X: w, Y: h };
        self.rim.SetSize(s)?;
        self.content.Parent()?.cast::<Visual>()?.SetSize(s)
    }

    /// Tie content of size `w`×`h` to the resting point: while the glass grows from its bottom
    /// edge the content stays on that edge and is only uncovered.
    pub fn pin(&self, v: &ContainerVisual, w: f32, h: f32) -> Result<()> {
        v.SetSize(Vector2 { X: w, Y: h })?;
        let x = self.gfx.compositor.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("Vector3(g.px - {w} * g.ax, g.py - {h} * g.ay, 0)")))?;
        x.SetReferenceParameter(h!("g"), &self.props)?;
        v.StartAnimation(h!("Offset"), &x)
    }

    fn numbers(&self, s: Shape) -> [f32; 5] {
        let (ax, ay) = self.anchor.get();
        [s.rect.x + s.rect.w * ax, s.rect.y + s.rect.h * ay, s.rect.w, s.rect.h, s.radius]
    }

    /// Change the resting point without moving anything.
    pub fn set_anchor(&self, ax: f32, ay: f32) -> Result<()> {
        if self.anchor.get() == (ax, ay) {
            return Ok(());
        }
        let now = Instant::now();
        let shape = self.shape(now);
        self.anchor.set((ax, ay));
        self.props.InsertScalar(h!("ax"), ax)?;
        self.props.InsertScalar(h!("ay"), ay)?;
        self.move_to(shape, None)
    }

    /// Head for a shape. `None` jumps there.
    pub fn move_to(&self, s: Shape, spring: Option<Spring>) -> Result<()> {
        let now = Instant::now();
        let target = self.numbers(s);
        let mut vals = self.values.borrow_mut();
        for (i, a) in vals.iter_mut().enumerate() {
            if a.target() == target[i] && (spring.is_some() || a.settled(now)) {
                continue;
            }
            drive(&self.gfx.compositor, &self.props, NAMES[i], a, target[i], spring, now)?;
        }
        Ok(())
    }
    /// Where it is on screen right now.
    pub fn shape(&self, now: Instant) -> Shape {
        let v = self.values.borrow();
        let [px, py, w, h, r] = [0, 1, 2, 3, 4].map(|i| v[i].value(now));
        let (ax, ay) = self.anchor.get();
        Shape { rect: rect(px - w * ax, py - h * ay, w, h), radius: r }
    }
    pub fn target(&self) -> Shape {
        let v = self.values.borrow();
        let [px, py, w, h, r] = [0, 1, 2, 3, 4].map(|i| v[i].target());
        let (ax, ay) = self.anchor.get();
        Shape { rect: rect(px - w * ax, py - h * ay, w, h), radius: r }
    }
    pub fn settled(&self, now: Instant) -> bool {
        self.values.borrow().iter().all(|v| v.settled(now))
    }
    pub fn visible(&self) -> bool {
        self.visible.get()
    }
    pub fn show(&self) -> Result<()> {
        self.visible.set(true);
        self.fade_until.set(None);
        self.root.SetIsVisible(true)?;
        fade(&self.root, None, 1.0, Duration::ZERO, Duration::ZERO)?;
        scale(&self.root, None, 1.0, None, Duration::ZERO)
    }
    pub fn hide(&self) -> Result<()> {
        self.visible.set(false);
        self.fade_until.set(None);
        self.root.SetIsVisible(false)
    }
    /// Give way a little under the finger.
    pub fn press(&self, down: bool, on: Option<Spring>) -> Result<()> {
        if self.pressed.replace(down) == down {
            return Ok(());
        }
        let r = self.target().rect;
        self.root.SetCenterPoint(Vector3 { X: r.cx(), Y: r.cy(), Z: 0.0 })?;
        scale(&self.root, None, if down { 0.955 } else { 1.0 }, on, Duration::ZERO)
    }
    /// Rise towards the pointer by `dy` pixels; 0 to lie down again.
    pub fn lift(&self, dy: f32, on: Option<Spring>) -> Result<()> {
        if self.lifted.replace(dy) == dy {
            return Ok(());
        }
        go(&self.root, h!("Offset.Y"), None, dy, on, Duration::ZERO)
    }
    /// The point that stays while the glass grows, for expressions about it.
    pub(crate) fn rest(&self, v: &Visual) -> Result<()> {
        let x = self.gfx.compositor.CreateExpressionAnimationWithExpression(h!("Vector3(g.px, g.py, 0)"))?;
        x.SetReferenceParameter(h!("g"), &self.props)?;
        v.StartAnimation(h!("CenterPoint"), &x)
    }
    pub fn anchor(&self) -> (f32, f32) {
        self.anchor.get()
    }
    /// Fade and scale in from the point nearest its owner, continuing smoothly if interrupted.
    pub fn pop_in(&self, from: (f32, f32), time: Duration, spring: Option<Spring>, start_scale: f32) -> Result<()> {
        let was_leaving = self.fade_until.replace(None).is_some();
        self.visible.set(true);
        self.root.SetIsVisible(true)?;
        if time.is_zero() {
            fade(&self.root, None, 1.0, Duration::ZERO, Duration::ZERO)?;
            return scale(&self.root, None, 1.0, None, Duration::ZERO);
        }
        if !was_leaving {
            self.root.SetCenterPoint(Vector3 { X: from.0, Y: from.1, Z: 0.0 })?;
        }
        fade(&self.root, (!was_leaving).then_some(0.0), 1.0, time, Duration::ZERO)?;
        let sc = (!was_leaving).then_some(start_scale);
        match spring {
            Some(s) => scale(&self.root, sc, 1.0, Some(s), Duration::ZERO),
            None => zoom(&self.root, sc, 1.0, time),
        }
    }
    pub fn pop_out(&self, time: Duration) -> Result<()> {
        if time.is_zero() || !self.visible() {
            return self.hide();
        }
        self.visible.set(false);
        self.fade_until.set(Some(Instant::now() + time));
        fade(&self.root, None, 0.0, time, Duration::ZERO)?;
        zoom(&self.root, None, 0.96, time)
    }
    /// On its way out, but still to be seen.
    pub fn leaving(&self) -> bool {
        self.fade_until.get().is_some()
    }
    /// Finish a `pop_out`. Returns when to call again.
    pub fn tick(&self, now: Instant) -> Result<Option<Instant>> {
        match self.fade_until.get() {
            Some(t) if now >= t => self.hide().map(|_| None),
            other => Ok(other),
        }
    }
}

/// Run one number on a spring in the compositor, starting from where it is and how fast it moves.
pub fn drive(c: &Compositor, props: &CompositionPropertySet, name: &HSTRING, a: &mut Animated, target: f32, spring: Option<Spring>, now: Instant) -> Result<()> {
    let from = a.value(now);
    let v = a.go(now, target, spring);
    match spring {
        Some(s) if !a.settled(now) => {
            let x = c.CreateSpringScalarAnimation()?;
            x.SetDampingRatio(s.zeta)?;
            x.SetPeriod(span(s.period()))?;
            x.SetInitialValue(&single(from)?)?;
            x.SetInitialVelocity(v)?;
            x.SetFinalValue(&single(target)?)?;
            props.StartAnimation(name, &x)
        }
        _ => {
            props.InsertScalar(name, target)?;
            put(props, name, target)
        }
    }
}

pub fn fade(v: &impl Interface, from: Option<f32>, to: f32, time: Duration, delay: Duration) -> Result<()> {
    let v: Visual = v.cast()?;
    if time.is_zero() {
        v.SetOpacity(to)?;
        return put(&v, h!("Opacity"), to);
    }
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    if let Some(f) = from {
        a.InsertKeyFrame(0.0, f)?;
    }
    a.InsertKeyFrameWithEasingFunction(1.0, to, &ease(&c)?)?;
    a.SetDuration(span(time))?;
    if !delay.is_zero() {
        a.SetDelayTime(span(delay))?;
        a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    }
    v.StartAnimation(h!("Opacity"), &a)
}

/// Both sides of a visual's size, each animated on its own: other movements touch only one of them.
const SIDES: [&HSTRING; 2] = [h!("Scale.X"), h!("Scale.Y")];

pub fn zoom(v: &impl Interface, from: Option<f32>, to: f32, time: Duration) -> Result<()> {
    let v: Visual = v.cast()?;
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    if let Some(f) = from {
        a.InsertKeyFrame(0.0, f)?;
    }
    a.InsertKeyFrameWithEasingFunction(1.0, to, &ease(&c)?)?;
    a.SetDuration(span(time.max(Duration::from_millis(1))))?;
    SIDES.iter().try_for_each(|n| v.StartAnimation(n, &a))
}

/// Set one number of something that may be moving, at once. An animation surely takes the place of
/// the one before. A value set after stopping that one can get lost, because the compositor skips
/// what it believes to be there already and does not know where the animation has got to.
pub fn put(o: &impl Interface, name: &HSTRING, v: f32) -> Result<()> {
    let o: CompositionObject = o.cast()?;
    let a = o.Compositor()?.CreateScalarKeyFrameAnimation()?;
    a.InsertKeyFrame(0.0, v)?;
    a.InsertKeyFrame(1.0, v)?;
    a.SetDuration(span(Duration::from_millis(1)))?;
    o.StartAnimation(name, &a)
}

/// Send one number of something to a value: on a spring that starts from where it is, as fast as it
/// moves, or from `from`; without a spring at once. It sets out `after` a while.
pub fn go(o: &impl Interface, name: &HSTRING, from: Option<f32>, to: f32, on: Option<Spring>, after: Duration) -> Result<()> {
    let o: CompositionObject = o.cast()?;
    let c = o.Compositor()?;
    // A spring without a way to go would not even start, and leave everything as it is.
    let Some(s) = on.filter(|_| from != Some(to)) else {
        return put(&o, name, to);
    };
    let a = c.CreateSpringScalarAnimation()?;
    a.SetDampingRatio(s.zeta)?;
    a.SetPeriod(span(s.period()))?;
    a.SetFinalValue(&single(to)?)?;
    if let Some(f) = from {
        a.SetInitialValue(&single(f)?)?;
    }
    if !after.is_zero() {
        a.SetDelayTime(span(after))?;
        a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    }
    o.StartAnimation(name, &a)
}
pub fn scale(v: &impl Interface, from: Option<f32>, to: f32, on: Option<Spring>, after: Duration) -> Result<()> {
    SIDES.iter().try_for_each(|n| go(v, n, from, to, on, after))
}

/// Quick start, long soft landing.
pub fn ease(c: &Compositor) -> Result<CubicBezierEasingFunction> {
    c.CreateCubicBezierEasingFunction(Vector2 { X: 0.16, Y: 1.0 }, Vector2 { X: 0.3, Y: 1.0 })
}

fn paint_color(o: &impl Interface, target: Color, time: Duration, animated: bool) -> Result<()> {
    let o: CompositionObject = o.cast()?;
    let c = o.Compositor()?;
    if time.is_zero() && !animated {
        return Ok(());
    }
    let a = c.CreateColorKeyFrameAnimation()?;
    a.SetInterpolationColorSpace(CompositionColorSpace::RgbLinear)?;
    let col = ui_color(target);
    if time.is_zero() {
        a.InsertKeyFrame(0.0, col)?;
        a.InsertKeyFrame(1.0, col)?;
        a.SetDuration(span(Duration::from_millis(1)))?;
    } else {
        a.InsertKeyFrameWithEasingFunction(1.0, col, &ease(&c)?)?;
        a.SetDuration(span(time))?;
    }
    o.StartAnimation(h!("Color"), &a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_shadow_has_tighter_reach_and_fades_to_zero_at_border() {
        const {
            assert!(BAR_SHADOW_REACH < PANEL_SHADOW_REACH / 2.0);
            assert!(BAR_SHADOW_SCALE < 1.0);
        }
        let (reach, corner) = (BAR_SHADOW_REACH, BAR_SHADOW_CORNER);
        let n = ((reach + corner) * 2.0) as u32 + 2;
        let px = shadow_pixels(n, reach, corner, 1.0 * BAR_SHADOW_SCALE);
        // Outer edge pixel alpha must be zero (no hard clipping box leaking onto apps).
        assert_eq!(px[3], 0);
        assert_eq!(px[(n as usize / 2) * 4 + 3], 0);
        // Inside edge (contact shadow) stays non-zero.
        let center_row = (n as usize / 2) * n as usize;
        assert!(px[(center_row + reach as usize) * 4 + 3] > 0);
    }

    #[test]
    fn unit_shadow_stays_bounded_for_opacity_scaling() {
        let (reach, corner) = (BAR_SHADOW_REACH, BAR_SHADOW_CORNER);
        let n = ((reach + corner) * 2.0) as u32 + 2;
        let px = shadow_pixels(n, reach, corner, 1.0);
        let max_a = px.as_chunks::<4>().0.iter().map(|p| p[3]).max().unwrap_or(0);
        assert!(max_a > 0 && max_a <= (0.95 * 255.0) as u8);
        assert_eq!(px[3], 0);
    }
}
