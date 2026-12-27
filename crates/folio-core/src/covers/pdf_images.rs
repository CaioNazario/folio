//! A rehearsal of drawing a page, to check its images before they are decoded:
//! the renderer reserves memory by what an image says its size is, and running
//! out of memory ends the app (spec 17).
//!
//! It is hayro's own interpreter over a device that draws nothing, so it
//! reaches what the renderer would draw, and only that. An image gets to the
//! device undecoded. What a paint, a mask or a Type 3 glyph holds does not get
//! there by itself, and is followed here.

use std::collections::HashSet;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

use hayro_interpret::font::{Glyph, GlyphRun};
use hayro_interpret::hayro_syntax::object::{Dict, Stream};
use hayro_interpret::hayro_syntax::page::Page;
use hayro_interpret::kurbo::{Affine, BezPath, Rect};
use hayro_interpret::pattern::Pattern;
use hayro_interpret::{
    BlendMode, CacheKey, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, Paint, SoftMask, TransformExt, interpret_page,
};

use super::pdf_codecs;
use crate::images::within_limit;

/// How deep one content is followed inside another: as deep as hayro draws.
const MAX_DEPTH: u32 = 50;

/// How much work one rehearsal may take, in calls to the device: the depth
/// limit alone does not end a content that shows itself twice, which is 2⁵⁰
/// of them. A heavy map of 300 000 shapes takes 620 000, and spending it all
/// takes 1 to 2 s.
pub(super) const BUDGET: u32 = 1_000_000;

/// How many glyphs cost one call: a run is one call however long it is.
const GLYPHS_PER_CALL: usize = 10;

/// What unwinds the interpreter once the budget is spent.
struct OutOfBudget;

/// Whether drawing `page` with `settings` would decode an image above the
/// pixel limit, or takes more work to find out than `budget` allows.
pub(super) fn draws_a_huge_image(page: &Page, settings: InterpreterSettings, budget: u32) -> bool {
    let (width, height) = page.render_dimensions();
    let area = Rect::new(0.0, 0.0, f64::from(width), f64::from(height));
    let cache = InterpreterCache::new();
    let transform = page.initial_transform(true).to_kurbo();
    let mut context = Context::new(transform, area, &cache, page.xref(), settings);
    let mut rehearsal = Rehearsal::new(area, budget);
    // The interpreter has no way to be stopped, so it is unwound.
    let ended = catch_unwind(AssertUnwindSafe(|| {
        interpret_page(page, &mut context, &mut rehearsal);
    }));
    match ended {
        Ok(()) => rehearsal.huge,
        Err(payload) if payload.is::<OutOfBudget>() => {
            log::warn!("the page takes too much work to check");
            true
        }
        Err(payload) => resume_unwind(payload),
    }
}

/// A device that only takes note of the images.
#[derive(Default)]
struct Rehearsal {
    huge: bool,
    /// What the page is drawn on.
    area: Rect,
    /// The most work it may take: [`BUDGET`], less only in tests.
    budget: u32,
    /// The work taken so far.
    spent: u32,
    /// What was followed or checked, so that each is done once.
    seen: HashSet<u128>,
    depth: u32,
}

impl Rehearsal {
    fn new(area: Rect, budget: u32) -> Self {
        Self {
            area,
            budget,
            ..Self::default()
        }
    }

    /// Counts `cost` calls. Out of budget, unwinds without running the panic
    /// hook: nothing went wrong here.
    fn charge(&mut self, cost: usize) {
        let cost = u32::try_from(cost).unwrap_or(u32::MAX);
        self.spent = self.spent.saturating_add(cost);
        if self.spent > self.budget {
            resume_unwind(Box::new(OutOfBudget));
        }
    }

    /// Runs `draw` for the content `key`, unless it was followed already.
    fn follow(&mut self, key: u128, draw: impl FnOnce(&mut Self)) {
        self.charge(1);
        if self.huge || self.depth >= MAX_DEPTH || !self.seen.insert(key) {
            return;
        }
        self.depth += 1;
        draw(self);
        self.depth -= 1;
    }

    /// The images of a tiling pattern used as paint, and of a soft mask.
    fn styles<'a>(&mut self, paint: Option<&Paint<'a>>, mask: Option<&SoftMask<'a>>) {
        if let Some(mask) = mask {
            self.follow(mask.cache_key(), |device| mask.interpret(device));
        }
        let Some(Paint::Pattern(pattern)) = paint else {
            return;
        };
        if let Pattern::Tiling(tiling) = pattern.as_ref() {
            self.follow(tiling.cache_key(), |device| {
                // `None` is a cell the renderer does not draw either.
                let _ = tiling.interpret(device, tiling.matrix);
            });
        }
    }

    /// The image `stream` and its mask, which is decoded with it.
    fn image(&mut self, stream: &Stream) {
        if !self.seen.insert(stream.cache_key()) {
            return;
        }
        let dict = stream.dict();
        let masks = [b"SMask".as_slice(), b"Mask"];
        let mut masks = masks.into_iter().filter_map(|key| dict.get::<Stream>(key));
        self.huge |= too_big(stream) || masks.any(|mask| too_big(&mask));
    }

    /// Whether the renderer leaves `image` out, before decoding it, for falling
    /// off the page (its `misses_target`). Only known on the page itself: a
    /// pattern or a mask is drawn on a surface of its own.
    fn misses_the_page(&self, image: &Image, props: &ImageDrawProps) -> bool {
        let size = (f64::from(image.width()), f64::from(image.height()));
        let local = Rect::new(0.0, 0.0, size.0, size.1);
        let shown = props.transform.transform_rect_bbox(local);
        self.depth == 0 && !shown.overlaps(self.area)
    }

    fn glyph<'a>(&mut self, glyph: &Glyph<'a>, at: Affine, props: &DrawProps<'a>) {
        let Glyph::Type3(type3) = glyph else {
            return;
        };
        self.follow(type3.cache_key(), |device| {
            type3.interpret(device, props.transform, at, &props.paint);
        });
    }
}

impl<'a> Device<'a> for Rehearsal {
    fn draw_path(&mut self, _: &BezPath, props: DrawProps<'a>, _: &DrawMode) {
        self.charge(1);
        self.styles(Some(&props.paint), props.soft_mask.as_ref());
    }

    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: DrawProps<'a>, mode: &DrawMode) {
        self.charge(1 + run.glyphs().len() / GLYPHS_PER_CALL);
        if matches!(mode, DrawMode::Invisible) {
            return;
        }
        self.styles(Some(&props.paint), props.soft_mask.as_ref());
        for glyph in run.glyphs() {
            self.glyph(glyph, glyph.transform(), &props);
        }
    }

    fn draw_image(&mut self, image: Image<'a, '_>, props: ImageDrawProps<'a>) {
        self.charge(1);
        if self.misses_the_page(&image, &props) {
            return;
        }
        self.styles(None, props.soft_mask.as_ref());
        match &image {
            Image::Raster(raster) => self.image(raster.stream()),
            Image::Stencil(stencil) => self.image(stencil.stream()),
        }
    }

    fn push_transparency_group(
        &mut self,
        _: f32,
        mask: Option<SoftMask<'a>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
        self.charge(1);
        self.styles(None, mask.as_ref());
    }

    /// Every form pushes its box, even an empty one.
    fn push_clip_path(&mut self, _: &ClipPath) {
        self.charge(1);
    }
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}
}

/// Whether the image `stream` declares more pixels than the app opens, in its
/// dictionary or in its own data.
fn too_big(stream: &Stream) -> bool {
    let dict = stream.dict();
    let size = side(dict, b"W", b"Width").zip(side(dict, b"H", b"Height"));
    let Some(size) = size else {
        // Without a size it is not decoded.
        return false;
    };
    within_limit(size).is_err() || pdf_codecs::too_big_inside(stream, size.1)
}

fn side(dict: &Dict, short: &[u8], long: &[u8]) -> Option<u32> {
    dict.get::<u32>(short).or_else(|| dict.get::<u32>(long))
}
