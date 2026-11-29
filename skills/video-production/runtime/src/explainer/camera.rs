//! The journey camera and callout cards: pure geometry, no ffmpeg.
//!
//! The capture is letterboxed into a *canvas* with the same aspect ratio as the picture
//! region (the frame below the title band). Every camera framing is a rectangle of that
//! aspect ratio inside the canvas, so `zoompan` (which crops at its input's aspect) can
//! ease between framings with `z = canvas_w / rect_w`.
//!
//! Box coordinates are CSS pixels; multiplying by the capture-to-viewport ratio gives
//! capture pixels, and adding the canvas padding gives canvas pixels.
use super::plan::{Callout, CssBox, Place, Res, overlay_size, wrap};

/// Seconds the smoothstep ease from the previous framing lasts.
pub const EASE_SECONDS: f64 = 0.6;
/// Seconds after beat start before a card may appear (it also waits for the ease to end).
pub const CARD_DELAY: f64 = 0.4;
/// Card width as a share of the frame width.
pub const CARD_WIDTH_SHARE: f64 = 0.31;
/// Minimum gap between a card and its target, in pixels.
pub const CARD_GAP: f64 = 16.0;

/// An axis-aligned rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Left.
    pub x: f64,
    /// Top.
    pub y: f64,
    /// Width.
    pub w: f64,
    /// Height.
    pub h: f64,
}

impl Rect {
    /// Right edge.
    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    /// Bottom edge.
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
    /// Whether the interiors overlap.
    ///
    /// ```
    /// use video_production_runtime::explainer::camera::Rect;
    /// let a = Rect { x: 0.0, y: 0.0, w: 10.0, h: 10.0 };
    /// assert!(a.overlaps(&Rect { x: 9.0, y: 9.0, w: 5.0, h: 5.0 }));
    /// assert!(!a.overlaps(&Rect { x: 10.0, y: 0.0, w: 5.0, h: 5.0 }));
    /// ```
    pub fn overlaps(&self, o: &Rect) -> bool {
        self.x < o.right() && o.x < self.right() && self.y < o.bottom() && o.y < self.bottom()
    }
}

/// Where the capture sits on the canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    /// Canvas width (even).
    pub canvas_w: u32,
    /// Canvas height (even).
    pub canvas_h: u32,
    /// Capture width in pixels.
    pub cap_w: u32,
    /// Capture height in pixels.
    pub cap_h: u32,
    /// Left padding of the capture on the canvas.
    pub pad_x: u32,
    /// Top padding of the capture on the canvas.
    pub pad_y: u32,
    /// Region (output picture) width.
    pub region_w: u32,
    /// Region (output picture) height.
    pub region_h: u32,
    /// Capture pixels per CSS pixel.
    pub css_scale: f64,
}

fn even_up(n: f64) -> u32 {
    (n.ceil() as u32).div_ceil(2) * 2
}

impl Geometry {
    /// Lay a `cap_w`×`cap_h` capture of a `viewport_w`-CSS-pixel-wide page onto the canvas
    /// for a `region_w`×`region_h` picture region.
    pub fn new(cap_w: u32, cap_h: u32, viewport_w: f64, region_w: u32, region_h: u32) -> Geometry {
        let asp = f64::from(region_w) / f64::from(region_h);
        let (canvas_w, canvas_h) = if f64::from(cap_w) / f64::from(cap_h) < asp {
            (
                even_up(f64::from(cap_h) * asp).max(cap_w),
                even_up(f64::from(cap_h)),
            )
        } else {
            (
                even_up(f64::from(cap_w)),
                even_up(f64::from(cap_w) / asp).max(cap_h),
            )
        };
        Geometry {
            canvas_w,
            canvas_h,
            cap_w,
            cap_h,
            pad_x: (canvas_w - cap_w) / 2,
            pad_y: (canvas_h - cap_h) / 2,
            region_w,
            region_h,
            css_scale: f64::from(cap_w) / viewport_w,
        }
    }

    /// Region aspect ratio.
    pub fn aspect(&self) -> f64 {
        f64::from(self.region_w) / f64::from(self.region_h)
    }

    /// The whole canvas: what `wide` shows.
    pub fn full(&self) -> Rect {
        Rect {
            x: 0.0,
            y: 0.0,
            w: f64::from(self.canvas_w),
            h: f64::from(self.canvas_h),
        }
    }

    fn capture(&self) -> Rect {
        Rect {
            x: f64::from(self.pad_x),
            y: f64::from(self.pad_y),
            w: f64::from(self.cap_w),
            h: f64::from(self.cap_h),
        }
    }

    /// The largest region-aspect rectangle inside the capture, centred: zoom 1.0.
    pub fn fit(&self) -> Rect {
        let c = self.capture();
        let (w, h) = if c.w / c.h >= self.aspect() {
            (c.h * self.aspect(), c.h)
        } else {
            (c.w, c.w / self.aspect())
        };
        Rect {
            x: c.x + (c.w - w) / 2.0,
            y: c.y + (c.h - h) / 2.0,
            w,
            h,
        }
    }

    /// A CSS-pixel box in canvas pixels.
    pub fn target(&self, b: &CssBox) -> Rect {
        Rect {
            x: b.x * self.css_scale + f64::from(self.pad_x),
            y: b.y * self.css_scale + f64::from(self.pad_y),
            w: b.width * self.css_scale,
            h: b.height * self.css_scale,
        }
    }

    /// Camera framing for a beat. No `zoom` (or `wide`) shows the whole canvas; otherwise the
    /// framing is the fitted view divided by `zoom`, centred on the target, widened if the
    /// target is larger, and clamped inside the capture.
    ///
    /// ```
    /// use video_production_runtime::explainer::camera::Geometry;
    /// let g = Geometry::new(1600, 900, 1600.0, 1920, 875);
    /// let r = g.framing(false, Some(1.5), Some(g.target(&video_production_runtime::explainer::plan::CssBox { x: 1500.0, y: 800.0, width: 80.0, height: 50.0 })));
    /// assert!(r.right() <= f64::from(g.pad_x + 1600) + 1e-6 && r.bottom() <= f64::from(g.pad_y + 900) + 1e-6);
    /// ```
    pub fn framing(&self, wide: bool, zoom: Option<f64>, target: Option<Rect>) -> Rect {
        let Some(zoom) = zoom.filter(|_| !wide) else {
            return self.full();
        };
        let (fit, cap) = (self.fit(), self.capture());
        let asp = self.aspect();
        let t = target.unwrap_or(Rect {
            x: cap.x + cap.w / 2.0,
            y: cap.y + cap.h / 2.0,
            w: 0.0,
            h: 0.0,
        });
        let w = (fit.w / zoom).max(t.w).max(t.h * asp).min(fit.w);
        let h = w / asp;
        let x = (t.x + t.w / 2.0 - w / 2.0).clamp(cap.x, (cap.right() - w).max(cap.x));
        let y = (t.y + t.h / 2.0 - h / 2.0).clamp(cap.y, (cap.bottom() - h).max(cap.y));
        Rect { x, y, w, h }
    }

    /// Map a canvas rectangle through the camera `cam` into frame pixels (below the band).
    pub fn to_frame(&self, cam: &Rect, band: u32, r: &Rect) -> Rect {
        let k = f64::from(self.region_w) / cam.w;
        Rect {
            x: (r.x - cam.x) * k,
            y: (r.y - cam.y) * k + f64::from(band),
            w: r.w * k,
            h: r.h * k,
        }
    }

    /// The ffmpeg filter chain from the capture to the region-sized camera picture, easing
    /// from `from` to `to` over [`EASE_SECONDS`] with a smoothstep from output frame 0.
    pub fn filter(&self, from: &Rect, to: &Rect, fps: u32) -> String {
        let f = if f64::from(self.canvas_w) >= f64::from(self.region_w) * 1.2 {
            1.0
        } else {
            2.0
        };
        let mut chain = format!(
            "pad={}:{}:{}:{}:color=0x101827",
            self.canvas_w, self.canvas_h, self.pad_x, self.pad_y
        );
        if f > 1.0 {
            chain += ",scale=iw*2:ih*2:flags=bicubic";
        }
        let u = format!("clip(on/{fps}/{EASE_SECONDS},0,1)");
        let s = format!("({u}*{u}*(3-2*{u}))");
        let lerp = |a: f64, b: f64| {
            if (a - b).abs() < 1e-6 {
                format!("{:.4}", a * f)
            } else {
                format!("{:.4}+({:.4})*{s}", a * f, (b - a) * f)
            }
        };
        let cw = f64::from(self.canvas_w) * f;
        let w = lerp(from.w, to.w);
        let z = if (from.w - to.w).abs() < 1e-6 {
            format!("{:.6}", cw / (from.w * f))
        } else {
            format!("{cw:.4}/({w})")
        };
        chain += &format!(
            ",zoompan=z='{z}':x='{}':y='{}':d=1:s={}x{}:fps={fps},setsar=1",
            lerp(from.x, to.x),
            lerp(from.y, to.y),
            self.region_w,
            self.region_h
        );
        chain
    }
}

/// Text and size of a callout card.
#[derive(Clone, Debug, PartialEq)]
pub struct CardSpec {
    /// Wrapped title lines.
    pub title: Vec<String>,
    /// Wrapped sub lines.
    pub sub: Vec<String>,
    /// Title font size.
    pub title_size: u32,
    /// Sub font size.
    pub sub_size: u32,
    /// Inner padding.
    pub pad: u32,
    /// Card width.
    pub w: f64,
    /// Card height.
    pub h: f64,
}

/// Line height as a multiple of the font size.
pub const LINE_HEIGHT: f64 = 1.25;
/// Width of the accent bar on a card's left edge.
pub const BAR: u32 = 6;

/// Lay out a card: about 31 per cent of the frame width, title at most two lines and sub at
/// most three (text is estimated at 0.6 em per character).
pub fn card_spec(frame_w: u32, frame_h: u32, c: &Callout) -> Res<CardSpec> {
    let w = (f64::from(frame_w) * CARD_WIDTH_SHARE).round();
    let title_size = overlay_size(frame_h, "caption").max((f64::from(frame_h) * 0.036) as u32);
    let sub_size = (f64::from(title_size) * 0.78).round() as u32;
    let pad = (f64::from(title_size) * 0.6).round() as u32;
    let inner = w - f64::from(2 * pad + BAR);
    let cols = |size: u32| ((inner / (f64::from(size) * 0.6)) as usize).max(1);
    let title = wrap(&c.title, cols(title_size));
    let sub = wrap(&c.sub, cols(sub_size));
    if title.len() > 2 || sub.len() > 3 {
        return Err("callout text does not fit the card; shorten it".into());
    }
    let mut h = f64::from(2 * pad) + title.len() as f64 * f64::from(title_size) * LINE_HEIGHT;
    if !sub.is_empty() {
        h += f64::from(pad) / 2.0 + sub.len() as f64 * f64::from(sub_size) * LINE_HEIGHT;
    }
    Ok(CardSpec {
        title,
        sub,
        title_size,
        sub_size,
        pad,
        w,
        h: h.ceil(),
    })
}

/// Frame constants for card placement.
#[derive(Clone, Copy, Debug)]
pub struct FrameBounds {
    /// Frame width.
    pub w: f64,
    /// Frame height.
    pub h: f64,
    /// Bottom of the title band.
    pub band: f64,
    /// Horizontal safe margin.
    pub margin_x: f64,
    /// Vertical safe margin.
    pub margin_y: f64,
}

/// Place a card beside `target` (frame pixels). Fails if the card would overlap the target or
/// anything in `avoid`, or leave the safe area.
pub fn place_card(
    b: &FrameBounds,
    spec: &CardSpec,
    target: Rect,
    place: Place,
    avoid: &[Rect],
) -> Res<Rect> {
    let (cw, ch) = (spec.w, spec.h);
    let (xmin, xmax) = (b.margin_x, b.w - b.margin_x - cw);
    let (ymin, ymax) = (b.band + 8.0, b.h - b.margin_y - ch);
    let cy = (target.y + target.h / 2.0 - ch / 2.0).clamp(ymin, ymax.max(ymin));
    let cx = (target.x + target.w / 2.0 - cw / 2.0).clamp(xmin, xmax.max(xmin));
    let left = Rect {
        x: target.x - CARD_GAP - cw,
        y: cy,
        w: cw,
        h: ch,
    };
    let right = Rect {
        x: target.right() + CARD_GAP,
        y: cy,
        w: cw,
        h: ch,
    };
    let above = Rect {
        x: cx,
        y: target.y - CARD_GAP - ch,
        w: cw,
        h: ch,
    };
    let below = Rect {
        x: cx,
        y: target.bottom() + CARD_GAP,
        w: cw,
        h: ch,
    };
    let rect = match place {
        Place::Left => left,
        Place::Right => right,
        Place::Above => above,
        Place::Below => below,
        Place::At { x, y } => Rect { x, y, w: cw, h: ch },
        Place::Auto => {
            let ok = |r: &Rect| check(b, r, &target, avoid).is_ok();
            let slack = |r: &Rect, horizontal: bool| {
                if horizontal {
                    (r.x - xmin).min(xmax - r.x)
                } else {
                    (r.y - ymin).min(ymax - r.y)
                }
            };
            let mut best: Option<(f64, Rect)> = None;
            for (r, h) in [(right, true), (left, true), (below, false), (above, false)] {
                if ok(&r) && best.is_none_or(|(s, _)| slack(&r, h) > s + 1e-9) {
                    best = Some((slack(&r, h), r));
                }
            }
            best.map(|(_, r)| r).ok_or("no side of the target has room for the callout card; zoom out or place it explicitly")?
        }
    };
    check(b, &rect, &target, avoid)?;
    Ok(rect)
}

fn check(b: &FrameBounds, r: &Rect, target: &Rect, avoid: &[Rect]) -> Res<()> {
    if r.overlaps(target) {
        return Err("the callout card would cover its target box".into());
    }
    if r.x < b.margin_x - 1e-6
        || r.right() > b.w - b.margin_x + 1e-6
        || r.y < b.band - 1e-6
        || r.bottom() > b.h - b.margin_y + 1e-6
    {
        return Err("the callout card would leave the safe margin".into());
    }
    if avoid.iter().any(|a| r.overlaps(a)) {
        return Err("the callout card would cover the badge or caption".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds() -> FrameBounds {
        FrameBounds {
            w: 1280.0,
            h: 720.0,
            band: 136.0,
            margin_x: 64.0,
            margin_y: 36.0,
        }
    }

    fn spec() -> CardSpec {
        card_spec(
            1280,
            720,
            &Callout {
                title: "Booked in one step".into(),
                sub: "No form, no reload".into(),
                place: Place::Auto,
            },
        )
        .unwrap()
    }

    #[test]
    fn canvas_has_the_region_aspect() {
        let g = Geometry::new(1600, 900, 1600.0, 1280, 584);
        assert!((f64::from(g.canvas_w) / f64::from(g.canvas_h) - g.aspect()).abs() < 0.01);
        let f = g.fit();
        assert!((f.w / f.h - g.aspect()).abs() < 1e-6 && f.w <= 1600.0 && f.h <= 900.0);
    }

    #[test]
    fn framing_is_clamped_inside_the_capture() {
        let g = Geometry::new(1600, 900, 1600.0, 1280, 584);
        let t = g.target(&CssBox {
            x: 1550.0,
            y: 0.0,
            width: 50.0,
            height: 40.0,
        });
        let r = g.framing(false, Some(1.5), Some(t));
        assert!(
            r.x >= f64::from(g.pad_x)
                && r.right() <= f64::from(g.pad_x + 1600) + 1e-6
                && r.y >= -1e-6
        );
        assert_eq!(g.framing(true, Some(1.5), Some(t)), g.full());
        assert_eq!(g.framing(false, None, Some(t)), g.full());
    }

    #[test]
    fn auto_takes_the_side_with_more_room_and_never_covers_the_target() {
        let s = spec();
        let target = Rect {
            x: 200.0,
            y: 300.0,
            w: 300.0,
            h: 120.0,
        };
        let r = place_card(&bounds(), &s, target, Place::Auto, &[]).unwrap();
        assert!(r.x > target.right() && !r.overlaps(&target));
        let target = Rect {
            x: 800.0,
            y: 300.0,
            w: 300.0,
            h: 120.0,
        };
        let r = place_card(&bounds(), &s, target, Place::Auto, &[]).unwrap();
        assert!(r.right() < target.x);
    }

    #[test]
    fn explicit_overlap_and_margin_violations_fail() {
        let s = spec();
        let target = Rect {
            x: 400.0,
            y: 300.0,
            w: 300.0,
            h: 120.0,
        };
        assert!(
            place_card(&bounds(), &s, target, Place::At { x: 450.0, y: 320.0 }, &[])
                .unwrap_err()
                .contains("cover")
        );
        assert!(
            place_card(
                &bounds(),
                &s,
                target,
                Place::At {
                    x: 1200.0,
                    y: 320.0
                },
                &[]
            )
            .unwrap_err()
            .contains("safe margin")
        );
        let full = Rect {
            x: 0.0,
            y: 136.0,
            w: 1280.0,
            h: 584.0,
        };
        assert!(place_card(&bounds(), &s, full, Place::Auto, &[]).is_err());
    }

    #[test]
    fn filter_is_static_when_the_framing_does_not_move() {
        let g = Geometry::new(1600, 900, 1600.0, 1280, 584);
        let f = g.filter(&g.full(), &g.full(), 24);
        assert!(!f.contains("clip") && f.contains("zoompan"));
        let r = g.fit();
        assert!(g.filter(&g.full(), &r, 24).contains("clip(on/24/0.6,0,1)"));
    }
}
