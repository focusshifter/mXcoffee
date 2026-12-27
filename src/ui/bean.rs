use super::{
    graph::{draw_antialiased_polyline, draw_m5_line},
    Skin, UiData, BEAN,
};
use crate::session::SessionState;
use core::fmt::Write;
use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::{raw::RawU16, Rgb565},
    prelude::*,
    primitives::{Circle, PrimitiveStyle, Rectangle},
    text::Text,
};

const BG: Rgb565 = BEAN.theme.screen.render;
const BLUE: Rgb565 = BEAN.theme.graph_pressure.render;
const GOLD: Rgb565 = BEAN.theme.splash_bean.render;
const GREEN: Rgb565 = Rgb565::new(0, 58, 20);
const GREY: Rgb565 = Rgb565::new(18, 37, 21);
const WHITE: Rgb565 = BEAN.theme.panel_text.render;
const GRID: &[u8] = include_bytes!("../../assets/skins/bean/grid.rgb565");
const CHAMBER: &[u8] = include_bytes!("../../assets/skins/bean/chamber.rgb565");
const PUCK: &[u8] = include_bytes!("../../assets/skins/bean/puck.rgb565");
const CUP: &[u8] = include_bytes!("../../assets/skins/bean/cup.rgb565");
const DIGITS: &[u8] = include_bytes!("../../assets/skins/bean/digits.rgb565");

#[derive(Default, Clone, Copy)]
struct Sample {
    ms: u32,
    pressure: i16,
    grams: f32,
    flow: f32,
}

#[derive(Default)]
pub struct BeanHistory {
    start: Option<u64>,
    samples: Vec<Sample>,
    step: u32,
    latest: Sample,
    last_ms: u64,
    released_at: Option<u64>,
    stream: bool,
    fraction: f32,
    drops: [u64; 4],
    next: usize,
}

impl BeanHistory {
    pub fn update(&mut self, session: &SessionState, pressure: i16, now: u64) {
        if self.start != session.shot_start_ms || now < self.last_ms {
            let mut samples = core::mem::take(&mut self.samples);
            samples.clear();
            *self = Self {
                samples,
                start: session.shot_start_ms,
                step: 180,
                last_ms: now,
                ..Self::default()
            };
        }
        let dt = now.saturating_sub(self.last_ms).min(200);
        self.last_ms = now;
        if pressure >= 1000 || self.start.is_none() || session.shot_weight <= 1. {
            self.released_at = None;
        } else {
            self.released_at.get_or_insert(now);
        }
        let flow = session.flow_rate.max(0.);
        // Hysteresis for a 2.5 mm effective outlet. A detached drop weighs about 40 mg.
        self.stream = if self.stream {
            flow > 0.61
        } else {
            flow >= 0.72
        };
        if self.stream || flow == 0. {
            self.fraction = 0.;
        } else {
            self.fraction += flow * dt as f32 / 40.;
            while self.fraction >= 1. {
                self.fraction -= 1.;
                self.drops[self.next] = now - (self.fraction * 40. / flow) as u64;
                self.next = (self.next + 1) % 4;
            }
        }
        let Some(start) = self.start else { return };
        let ms = now.saturating_sub(start) as u32;
        if self.samples.is_empty() {
            self.samples.reserve(200);
            self.samples.push(Sample::default());
        }
        if !session.timer_running
            && pressure <= 0
            && flow == 0.
            && self.latest.pressure <= 0
            && self.latest.flow == 0.
        {
            return;
        }
        self.latest = Sample {
            ms,
            pressure,
            grams: session.shot_weight,
            flow,
        };
        if ms >= self.samples.last().unwrap().ms + self.step {
            // Keep the whole shot on screen, including preinfusion, on longer pulls.
            if self.samples.len() == 200 {
                for i in 1..100 {
                    self.samples[i] = self.samples[i * 2];
                }
                self.samples.truncate(100);
                self.step *= 2;
            }
            self.samples.push(self.latest);
        }
    }
}

fn sprite<T: DrawTarget<Color = Rgb565>>(
    t: &mut T,
    bytes: &[u8],
    index: usize,
    x: i32,
    y: i32,
    w: usize,
    h: usize,
) -> Result<(), T::Error> {
    let len = w * h * 2;
    let pixels = bytes[index * len..(index + 1) * len]
        .chunks_exact(2)
        .map(|b| Rgb565::from(RawU16::new(u16::from_le_bytes([b[0], b[1]]))));
    t.fill_contiguous(
        &Rectangle::new(Point::new(x, y), Size::new(w as u32, h as u32)),
        pixels,
    )
}

fn dot<T: DrawTarget<Color = Rgb565>>(
    t: &mut T,
    at: Point,
    size: u32,
    col: Rgb565,
) -> Result<(), T::Error> {
    Circle::with_center(at, size)
        .into_styled(PrimitiveStyle::with_fill(col))
        .draw(t)
}

// Anchor the hatching to the plot even when samples share or skip pixel columns.
fn flow_bars<E>(
    points: impl IntoIterator<Item = Point>,
    mut bar: impl FnMut(Point) -> Result<(), E>,
) -> Result<(), E> {
    let mut points = points.into_iter();
    let Some(mut a) = points.next() else {
        return Ok(());
    };
    let mut x = 20 + ((a.x - 20).max(0) + 2) / 3 * 3;
    for b in points {
        let width = b.x - a.x;
        while width > 0 && x <= b.x {
            let y = (a.y * (b.x - x) + b.y * (x - a.x) + width / 2) / width;
            if y < 152 {
                bar(Point::new(x, y))?;
            }
            x += 3;
        }
        a = b;
    }
    Ok(())
}

fn graphs<T: DrawTarget<Color = Rgb565>>(
    t: &mut T,
    d: &UiData,
    h: &BeanHistory,
) -> Result<(), T::Error> {
    let step = h.latest.ms.div_ceil(35000).max(1) * 5;
    let x = |ms: u32| 19 + ((ms as u64 * 177 + 3500 * step as u64) / (7000 * step as u64)) as i32;
    for i in 0..=7 {
        let mut label = heapless::String::<16>::new();
        write!(label, "{}{}", i * step, if i == 7 { "s" } else { "" }).unwrap();
        let col = if i * step * 1000 <= h.latest.ms {
            WHITE
        } else {
            GREY
        };
        Text::new(
            &label,
            Point::new(x(i * step * 1000) - label.len() as i32 * 3, 168),
            MonoTextStyle::new(&FONT_6X10, col),
        )
        .draw(t)?;
    }
    if h.samples.is_empty() {
        return Ok(());
    }
    let end = x(h.latest.ms);
    for y in (9..154).step_by(3) {
        Pixel(Point::new(end, y), GREY).draw(t)?;
    }
    for i in 0..4 {
        draw_m5_line(
            t,
            Point::new(end - 3 + i, 5 + i),
            Point::new(end + 3 - i, 5 + i),
            WHITE,
        )?;
    }
    let n = h.samples.len();
    for (k, col) in [BLUE, GOLD, GREEN].into_iter().enumerate() {
        if !(if k == 0 {
            d.pressure_connected
        } else {
            d.scale_connected
        }) {
            continue;
        }
        let point = |i: usize| {
            let s = if i == n { h.latest } else { h.samples[i] };
            let y = match k {
                0 => 110 - (s.pressure.clamp(0, 12000) as i32 + 62) / 125,
                1 => 110 - (s.grams.clamp(0., 40.) * 2.4 + 0.5) as i32,
                _ => 153 - (s.flow.clamp(0., 2.) * 16. + 0.5) as i32,
            };
            Point::new(x(s.ms), y)
        };
        if k == 2 {
            flow_bars((0..=n).map(point), |p| {
                draw_m5_line(t, p, Point::new(p.x, 152), Rgb565::new(2, 20, 9))
            })?;
        }
        if d.antialias_graph {
            draw_antialiased_polyline(t, n + 1, point, col, BG)?;
        } else {
            for i in 1..=n {
                draw_m5_line(t, point(i - 1), point(i), col)?;
            }
        }
        dot(t, point(n), 7, BG)?;
        dot(t, point(n), 5, col)?;
    }
    Ok(())
}

fn puck_pose(pressure: i16, now: u64, released: bool) -> usize {
    if released {
        return [7, 8, 9, 8][(now / 550 % 4) as usize];
    }
    let blink = (now + 1000) % 4000 < 150;
    match pressure {
        ..=999 => {
            if blink {
                5
            } else {
                0
            }
        }
        1000..=3999 => {
            if blink {
                6
            } else {
                1
            }
        }
        4000..=6999 => 2,
        7000..=9000 => 3,
        _ => 4,
    }
}

// Match the chamber atlas in tools/generate_puck.cjs.
const BASKET_Y: i32 = 54;
const OUTLET_Y: i32 = BASKET_Y + 30;
const CUP_Y: i32 = 108;
const CUP_X: i32 = 230;
const CUP_WIDTH: usize = 84;
const CUP_HEIGHT: usize = 60;
const STROKE: usize = 28;

fn brew<T: DrawTarget<Color = Rgb565>>(
    t: &mut T,
    h: &BeanHistory,
    now: u64,
    pressure: i16,
    grams: f32,
) -> Result<(), T::Error> {
    let spent = (grams / 40.).clamp(0., 1.);
    let mut depth = (STROKE - 3) as f32 * spent + 3. * (pressure as f32 / 2000. + spent).min(1.);
    // Yield drives travel independently of pressure, including during the taper.
    let color = if let Some(release) = h.released_at {
        let u = (now.saturating_sub(release) as f32 / 1250.).min(1.);
        depth *= 1. - u * u * (3. - 2. * u);
        4
    } else {
        match pressure {
            ..=4999 => 0,
            5000..=9999 => 1,
            10000..=11999 => 2,
            _ => 3,
        }
    };
    let travel = depth.round() as usize;
    sprite(
        t,
        CHAMBER,
        color * (STROKE + 1) + travel,
        233,
        0,
        62,
        BASKET_Y as usize,
    )?;
    sprite(
        t,
        PUCK,
        puck_pose(pressure, now, h.released_at.is_some()),
        221,
        BASKET_Y,
        86,
        31,
    )?;
    if color != 4 {
        bubbles(t, now, travel)?;
    }
    Ok(())
}

// Rise at a fixed speed in screen space. The piston masks each path without
// rescaling it, and each bubble wraps while completely outside the water.
fn bubbles<T: DrawTarget<Color = Rgb565>>(
    t: &mut T,
    now: u64,
    travel: usize,
) -> Result<(), T::Error> {
    let top = 24 + travel as i32;
    let bottom = BASKET_Y - 11;
    if top > bottom {
        return Ok(());
    }
    for (i, x) in [251, 269, 277, 258].into_iter().enumerate() {
        let period = 3400 - i as u64 * 350;
        let rise = ((now + i as u64 * 1190) % period) * 26 * 256 / period;
        let center = bottom + 3 - (rise >> 8) as i32;
        let frac = (rise & 255) as u32;
        // Interpolate adjacent pixel rows so even a two-pixel bubble moves smoothly.
        let rows: &[[u32; 3]] = if i < 2 {
            &[
                [0, 0, 0],
                [0, 255, 0],
                [255, 0, 255],
                [0, 255, 0],
                [0, 0, 0],
            ]
        } else {
            &[[0, 0, 0], [160, 160, 0], [160, 160, 0], [0, 0, 0]]
        };
        for (j, pair) in rows.windows(2).enumerate() {
            let y = center - 2 + j as i32;
            if !(top..=bottom).contains(&y) {
                continue;
            }
            for k in 0..3 {
                let a = (pair[0][k] * (256 - frac) + pair[1][k] * frac) >> 8;
                if a < 8 {
                    continue;
                }
                let col = Rgb565::new(
                    (1 + a * 15 / 255) as u8,
                    (8 + a * 44 / 255) as u8,
                    (6 + a * 25 / 255) as u8,
                );
                Pixel(Point::new(x + k as i32 - 1, y), col).draw(t)?;
            }
        }
    }
    Ok(())
}

fn draw_cup<T: DrawTarget<Color = Rgb565>>(
    t: &mut T,
    grams: usize,
    pour_state: Option<&BeanHistory>,
    now: u64,
) -> Result<(), T::Error> {
    sprite(t, CUP, grams, CUP_X, CUP_Y, CUP_WIDTH, CUP_HEIGHT)?;
    let Some(h) = pour_state else { return Ok(()) };
    // Match level() in generate_bean.cjs, measured from the sprite's top edge.
    let surface = CUP_Y + 49 - ((grams * 28 + 20) / 40) as i32;
    pour(t, h, now, surface)?;
    // The stream passes in front of the far lip and behind the near one.
    // Restore only the part of the empty glass touched by drops or the stream.
    for y in 16..=18 {
        for x in 23..=45 {
            let i = 2 * (y * CUP_WIDTH + x);
            let raw = u16::from_le_bytes([CUP[i], CUP[i + 1]]);
            if raw != 0 {
                Pixel(
                    Point::new(CUP_X + x as i32, CUP_Y + y as i32),
                    Rgb565::from(RawU16::new(raw)),
                )
                .draw(t)?;
            }
        }
    }
    Ok(())
}

fn pour<T: DrawTarget<Color = Rgb565>>(
    t: &mut T,
    h: &BeanHistory,
    now: u64,
    surface: i32,
) -> Result<(), T::Error> {
    let p = Point::new;
    if h.stream {
        for (row, r) in [6, 4, 2, 1].into_iter().enumerate() {
            let y = OUTLET_Y + row as i32;
            draw_m5_line(t, p(264 - r, y), p(264 + r, y), GOLD)?;
        }
        draw_m5_line(t, p(264, OUTLET_Y + 4), p(264, surface), GOLD)?;
    } else if h.fraction > 0. {
        dot(
            t,
            p(
                [258, 269, 261, 267][h.next],
                OUTLET_Y + (h.fraction * 2.) as i32,
            ),
            1 + (h.fraction * 3.) as u32,
            GOLD,
        )?;
    }
    for (start, x) in h.drops.iter().zip([258, 269, 261, 267]) {
        let age = now.saturating_sub(*start);
        if *start > 0 && age < 180 {
            // 586 pixels per metre, falling from rest under gravity.
            let y = OUTLET_Y + 3 + (age * age * 2875 / 1000000) as i32;
            if y < surface {
                dot(t, p(x, y), 3, GOLD)?;
            }
        }
    }
    Ok(())
}

fn number<T: DrawTarget<Color = Rgb565>>(
    t: &mut T,
    column: usize,
    value: Option<f32>,
) -> Result<(), T::Error> {
    let mut x = [8, 89, 167, 248][column];
    let mut buf = heapless::String::<8>::new();
    if let Some(v) = value {
        let v = v.clamp(-99., 999.);
        let tenths = (v.abs() * 10.).round() as u32;
        if v < 0. && tenths > 0 {
            buf.push('-').unwrap();
        }
        if v >= 99.95 || v <= -9.95 {
            write!(buf, "{}", (tenths + 5) / 10).unwrap();
        } else {
            write!(buf, "{}.{}", tenths / 10, tenths % 10).unwrap();
        }
    } else {
        buf.push_str("--").unwrap();
    }
    for b in buf.bytes() {
        let digit = match b {
            b'.' => 10,
            b'-' => 11,
            _ => (b - b'0') as usize,
        };
        sprite(t, DIGITS, column * 12 + digit, x, 197, 19, 32)?;
        x += if b == b'.' { 7 } else { 19 };
    }
    Ok(())
}

pub(super) fn draw<T: DrawTarget<Color = Rgb565>>(
    t: &mut T,
    d: &UiData,
    skin: &Skin,
) -> Result<(), T::Error> {
    sprite(t, GRID, 0, 0, 0, 320, 196)?;
    t.fill_solid(&Rectangle::new(Point::new(0, 196), Size::new(320, 44)), BG)?;
    let empty = BeanHistory::default();
    let h = d.bean_history.unwrap_or(&empty);
    graphs(t, d, h)?;
    let pressure = if d.pressure_connected {
        d.last_pressure.max(0)
    } else {
        0
    };
    brew(
        t,
        h,
        d.now_ms,
        pressure,
        if d.scale_connected { d.shot_weight } else { 0. },
    )?;
    let grams = if d.scale_connected {
        d.shot_weight.round().clamp(0., 40.) as usize
    } else {
        0
    };
    draw_cup(t, grams, d.scale_connected.then_some(h), d.now_ms)?;
    let angle = pressure.min(12000) as f32 * core::f32::consts::PI / 12000.;
    draw_m5_line(
        t,
        Point::new(124, 190),
        Point::new(
            124 - (angle.cos() * 4.).round() as i32,
            190 - (angle.sin() * 4.).round() as i32,
        ),
        BLUE,
    )?;
    number(t, 0, Some(d.shot_time_tenths as f32 / 10.))?;
    number(
        t,
        1,
        d.pressure_connected.then_some(pressure as f32 / 1000.),
    )?;
    number(t, 2, d.scale_connected.then_some(d.shot_weight))?;
    number(t, 3, d.scale_connected.then_some(d.flow_rate))?;
    if d.pressure_hex.starts_with("SIM") {
        Text::new(
            "DEMO",
            Point::new(293, 11),
            MonoTextStyle::new(&FONT_6X10, GREY),
        )
        .draw(t)?;
    }
    if d.debug_mode {
        t.fill_solid(&Rectangle::new(Point::new(0, 0), Size::new(213, 173)), BG)?;
        super::draw_debug_overlay(t, d, skin)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fast_framebuffer::FastFrameBuffer;

    #[test]
    fn bubbles_enter_at_the_bottom_and_exit_at_the_piston() {
        for travel in [0, 7, 15, 19, 28] {
            let mut pixels = vec![BG; 320 * 48];
            let mut last = [None; 4];
            for now in (0..7000).step_by(33) {
                pixels.fill(BG);
                bubbles(&mut FastFrameBuffer::new(&mut pixels, 320, 48), now, travel).unwrap();
                for (i, x) in [251, 269, 277, 258].into_iter().enumerate() {
                    let current = (0..48).find(|&y| {
                        pixels[y * 320 + x - 1..=y * 320 + x + 1]
                            .iter()
                            .any(|&c| c != BG)
                    });
                    match (last[i], current) {
                        (None, Some(y)) if now > 0 => assert_eq!(y, 43),
                        (Some(y), None) => assert_eq!(y, 24 + travel),
                        (Some(a), Some(b)) => assert!(b <= a && a - b <= 1),
                        _ => {}
                    }
                    last[i] = current;
                }
            }
        }
    }

    #[test]
    fn glass_outline_survives_every_fill_level_and_pour() {
        let mut pixels = vec![BG; 320 * 240];
        let mut empty = vec![BG; 320 * 240];
        draw_cup(&mut FastFrameBuffer::new(&mut empty, 320, 240), 0, None, 0).unwrap();
        let stream = BeanHistory {
            stream: true,
            ..Default::default()
        };
        let drip = BeanHistory {
            drops: [100; 4],
            ..Default::default()
        };
        for grams in 0..=40 {
            for state in [None, Some(&stream), Some(&drip)] {
                for now in (100..280).step_by(6) {
                    draw_cup(
                        &mut FastFrameBuffer::new(&mut pixels, 320, 240),
                        grams,
                        state,
                        now,
                    )
                    .unwrap();
                    for y in 0..CUP_HEIGHT {
                        for x in 0..CUP_WIDTH {
                            let index = (CUP_Y as usize + y) * 320 + CUP_X as usize + x;
                            // The incoming stream crosses the rear lip only.
                            if empty[index] != BG
                                && !(state.is_some() && (27..=40).contains(&x) && y < 4)
                            {
                                assert_eq!(
                                    pixels[index], empty[index],
                                    "fill {grams}, x {x}, y {y}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn readouts_fit_their_columns_and_preserve_the_four_crossbar() {
        let mut pixels = vec![BG; 320 * 240];
        for (column, (left, right)) in [(0, 81), (81, 159), (159, 240), (240, 320)]
            .into_iter()
            .enumerate()
        {
            for value in [
                None,
                Some(-99.),
                Some(-9.9),
                Some(44.4),
                Some(99.95),
                Some(999.),
            ] {
                pixels.fill(BG);
                number(
                    &mut FastFrameBuffer::new(&mut pixels, 320, 240),
                    column,
                    value,
                )
                .unwrap();
                for (i, pixel) in pixels.iter().enumerate() {
                    if *pixel != BG {
                        assert!((left..right).contains(&(i % 320)));
                        assert!((197..229).contains(&(i / 320)));
                    }
                }
                if value == Some(44.4) {
                    let x = [8, 89, 167, 248][column] + 18;
                    assert_ne!(pixels[(197 + 21) * 320 + x], BG);
                }
            }
        }
    }

    #[test]
    fn puck_faces_follow_pressure_and_include_nine_bar_in_the_sweet_spot() {
        for (pressure, expected) in [
            (0, 0),
            (999, 0),
            (1000, 1),
            (3999, 1),
            (4000, 2),
            (6999, 2),
            (7000, 3),
            (9000, 3),
            (9001, 4),
        ] {
            assert_eq!(puck_pose(pressure, 0, false), expected);
        }
        assert_eq!(puck_pose(0, 3000, false), 5);
        assert_eq!(puck_pose(2000, 3000, false), 6);
    }

    #[test]
    fn demo_returns_to_a_fresh_puck_after_the_finished_hold() {
        use crate::demo::{loop_shot_ms, simulated_pressure_mbar, SimulatedScale, CYCLE_MS};
        let mut history = BeanHistory::default();
        let mut session = SessionState::default();
        let mut scale = SimulatedScale::default();
        for now in (0..CYCLE_MS).step_by(50) {
            let shot = loop_shot_ms(now);
            let pressure = simulated_pressure_mbar(shot);
            session.update_pressure(pressure, now);
            session.update_scale(true, scale.update(shot), now);
            history.update(&session, pressure, now);
            if now < 32000 {
                assert!(history.released_at.is_none());
            }
            if now >= 34000 {
                assert!(history.released_at.is_some());
            }
        }
        history.update(&SessionState::default(), 0, CYCLE_MS);
        assert!(history.released_at.is_none());
        assert!(!history.stream);
        assert_eq!(history.drops, [0; 4]);
    }

    #[test]
    fn flow_hatching_stays_on_grid_across_irregular_samples() {
        let p = Point::new;
        let mut bars = Vec::new();
        flow_bars(
            [p(19, 148), p(21, 144), p(21, 142), p(26, 132), p(30, 136)],
            |b| {
                bars.push(b);
                Ok::<_, ()>(())
            },
        )
        .unwrap();
        assert_eq!(bars, [p(20, 146), p(23, 138), p(26, 132), p(29, 135)]);
    }

    #[test]
    fn drops_transition_to_a_stream_with_hysteresis() {
        let mut h = BeanHistory::default();
        let mut session = SessionState::default();
        session.update_pressure(2000, 100);
        session.flow_rate = 0.4;
        h.update(&session, 2000, 100);
        h.update(&session, 2000, 210);
        assert!(h.drops[0] > 0);
        assert!(!h.stream);
        for (ms, flow, expected) in [
            (300, 0.7, false),
            (400, 0.75, true),
            (500, 0.65, true),
            (600, 0.6, false),
        ] {
            session.flow_rate = flow;
            h.update(&session, 2000, ms);
            assert_eq!(h.stream, expected);
        }
    }

    #[test]
    fn long_shots_retain_the_start_and_reset_with_the_session() {
        let mut h = BeanHistory::default();
        let mut session = SessionState::default();
        for ms in (0..=120_000).step_by(100) {
            session.update_pressure(6000, ms);
            h.update(&session, 6000, ms);
        }
        assert_eq!(h.samples[0].ms, 0);
        assert!(h.samples.len() <= 200);
        assert_eq!(h.latest.ms, 120_000);
        h.update(&SessionState::default(), 0, 120_100);
        assert!(h.samples.is_empty());
        assert_eq!(h.latest.ms, 0);
    }
}
