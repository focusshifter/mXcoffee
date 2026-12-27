use super::{graph::draw_graph, theme::SkinColor, Skin, UiData};
use crate::vlw::VlwFont;
use core::fmt::Write;
use embedded_graphics::{
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{Circle, Line, PrimitiveStyle, Rectangle, RoundedRectangle, Triangle},
};
use heapless::String;

const INK: SkinColor = SkinColor::new(8, 8, 4);
const IVORY: SkinColor = SkinColor::new(255, 249, 224);
const CUP_GRAMS: f32 = 60.;
const MAX_BAR: i32 = 12;

fn rect<T: DrawTarget<Color = Rgb565>>(
    t: &mut T,
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    c: SkinColor,
) -> Result<(), T::Error> {
    t.fill_solid(&Rectangle::new(Point::new(x, y), Size::new(w, h)), c.render)
}

fn machine<T: DrawTarget<Color = Rgb565>>(
    t: &mut T,
    d: &UiData<'_>,
    skin: &Skin,
) -> Result<(), T::Error> {
    let orange = skin.theme.graph_pressure;
    let fill = |c: SkinColor| PrimitiveStyle::with_fill(c.render);
    let p = Point::new;
    // Portafilter, handle and the cross-section of the basket.
    rect(t, 110, 9, 100, 15, INK)?;
    rect(t, 207, 14, 26, 8, INK)?;
    Line::new(p(234, 18), p(296, 13))
        .into_styled(PrimitiveStyle::with_stroke(INK.render, 18))
        .draw(t)?;
    for center in [p(234, 18), p(296, 13)] {
        Circle::with_center(center, 18)
            .into_styled(fill(INK))
            .draw(t)?;
    }
    for (inset, color) in [(0, INK), (4, IVORY)] {
        let half = 39 - inset;
        rect(
            t,
            160 - half,
            24,
            (2 * half + 1) as u32,
            24 - inset as u32,
            color,
        )?;
        for row in 0..12 {
            let w = half - row * 2;
            rect(t, 160 - w, 48 - inset + row, (2 * w + 1) as u32, 1, color)?;
        }
        for x in [144, 176] {
            rect(
                t,
                x - 8 + inset,
                50 - inset,
                (17 - 2 * inset) as u32,
                13,
                color,
            )?;
            Circle::with_center(p(x, 62 - inset), (17 - 2 * inset) as u32)
                .into_styled(fill(color))
                .draw(t)?;
        }
    }
    let compression = if d.pressure_connected {
        i32::from(d.last_pressure).clamp(0, MAX_BAR * 1000) / 2000
    } else {
        0
    };
    let puck = 29 + compression;
    rect(t, 130, puck, 61, (46 - puck) as u32, orange)?;
    for row in 0..2 {
        for i in 0..8 {
            Circle::with_center(p(134 + i * 7 + row * 3, 43 - row * 5), 3)
                .into_styled(fill(INK))
                .draw(t)?;
        }
    }
    // Draw the handle behind the cup. Each scanline narrows toward the foot.
    Circle::with_center(p(187, 108), 27)
        .into_styled(PrimitiveStyle::with_stroke(IVORY.render, 6))
        .draw(t)?;
    let grams = if d.scale_connected {
        d.shot_weight.clamp(0., CUP_GRAMS)
    } else {
        0.
    };
    let surface = 132 - (grams * 31. / CUP_GRAMS).round() as i32;
    for y in 95..138 {
        let dy = (y - 109).max(0);
        let w = 29 - dy * dy / 46;
        rect(t, 160 - w, y, (w * 2 + 1) as u32, 1, IVORY)?;
        if (surface..132).contains(&y) {
            rect(t, 165 - w, y, (2 * w - 9) as u32, 1, orange)?;
        }
    }
    if d.scale_connected && d.flow_rate > 0. {
        let width = (d.flow_rate * 2.).round().clamp(1., 6.) as u32;
        for x in [144, 176] {
            Line::new(p(x, 70), p(x, surface))
                .into_styled(PrimitiveStyle::with_stroke(orange.render, width))
                .draw(t)?;
        }
    }
    Ok(())
}

fn marks<T: DrawTarget<Color = Rgb565>>(t: &mut T, skin: &Skin) -> Result<(), T::Error> {
    let p = Point::new;
    let orange = skin.theme.graph_pressure;
    let stroke = |c: SkinColor| PrimitiveStyle::with_stroke(c.render, 3);
    Circle::with_center(p(16, 59), 21)
        .into_styled(stroke(INK))
        .draw(t)?;
    rect(t, 12, 44, 9, 3, INK)?;
    Line::new(p(16, 59), p(20, 53))
        .into_styled(stroke(INK))
        .draw(t)?;
    Circle::with_center(p(16, 111), 23)
        .into_styled(stroke(orange))
        .draw(t)?;
    rect(t, 3, 114, 27, 11, skin.theme.screen)?;
    for (x, y) in [(16, 103), (9, 106), (23, 106)] {
        Circle::with_center(p(x, y), 3)
            .into_styled(PrimitiveStyle::with_fill(orange.render))
            .draw(t)?;
    }
    Line::new(p(16, 112), p(21, 107))
        .into_styled(stroke(orange))
        .draw(t)?;
    Circle::with_center(p(16, 112), 6)
        .into_styled(PrimitiveStyle::with_fill(orange.render))
        .draw(t)?;
    for (x, y) in [(214, 62), (224, 62), (219, 51)] {
        let black = PrimitiveStyle::with_fill(INK.render);
        Triangle::new(p(x, y - 8), p(x - 4, y), p(x + 4, y))
            .into_styled(black)
            .draw(t)?;
        Circle::with_center(p(x, y), 9).into_styled(black).draw(t)?;
    }
    RoundedRectangle::with_equal_corners(
        Rectangle::new(p(209, 97), Size::new(19, 22)),
        Size::new(3, 3),
    )
    .into_styled(stroke(INK))
    .draw(t)?;
    for y in [102, 108, 114] {
        rect(t, 210, y, 6, 2, INK)?;
    }
    Ok(())
}

pub(super) fn draw<T: DrawTarget<Color = Rgb565>>(
    t: &mut T,
    d: &UiData<'_>,
    skin: &Skin,
) -> Result<(), T::Error> {
    let bg = skin.theme.screen;
    let orange = skin.theme.graph_pressure;
    let small = VlwFont::new(include_bytes!("../../assets/fonts/RobotoCondensed-14.vlw")).unwrap();
    let compact =
        VlwFont::new(include_bytes!("../../assets/fonts/RobotoCondensed-35.vlw")).unwrap();
    let bold = VlwFont::new(include_bytes!("../../assets/fonts/Roboto-Bold-39.vlw")).unwrap();
    let label = |t: &mut T, text: &str, x, y, c: SkinColor| {
        small.draw(t, text, Point::new(x, y), c.source, bg.source)
    };
    t.clear(bg.render)?;
    machine(t, d, skin)?;
    marks(t, skin)?;
    let state = if d.pressure_hex.starts_with("SIM") {
        "DEMO"
    } else if d.timer_running {
        "LIVE"
    } else if d.shot_time_tenths > 0 && !d.pressure_connected {
        "PAUSED"
    } else if d.shot_time_tenths > 0 {
        "DONE"
    } else if d.pressure_connected {
        "READY"
    } else {
        "IDLE"
    };
    Circle::with_center(Point::new(12, 16), 9)
        .into_styled(PrimitiveStyle::with_fill(if d.timer_running {
            orange.render
        } else {
            INK.render
        }))
        .draw(t)?;
    label(t, state, 22, 8, INK)?;
    if d.bluetooth_on {
        for (a, b) in [
            ((78, 12), (86, 20)),
            ((86, 20), (81, 24)),
            ((81, 24), (81, 8)),
            ((81, 8), (86, 12)),
            ((86, 12), (78, 20)),
        ] {
            Line::new(a.into(), b.into())
                .into_styled(PrimitiveStyle::with_stroke(INK.render, 2))
                .draw(t)?;
        }
    }
    for (value, unit, right, y, space) in [
        (Some(d.shot_time_tenths as f32 / 10.), "s", 105, 43, 75),
        (
            d.pressure_connected
                .then_some(d.last_pressure as f32 / 1000.),
            "bar",
            98,
            94,
            68,
        ),
        (d.scale_connected.then_some(d.flow_rate), "g/s", 291, 43, 60),
        (d.scale_connected.then_some(d.shot_weight), "g", 306, 94, 75),
    ] {
        let mut text = String::<16>::new();
        if let Some(v) = value {
            write!(text, "{v:.1}").ok();
            if compact.measure(&text).unwrap_or(100) > space {
                text.clear();
                write!(text, "{v:.0}").ok();
            }
        } else {
            text.push_str("--").unwrap();
        }
        let font = if bold.measure(&text).unwrap_or(100) <= space {
            &bold
        } else if compact.measure(&text).unwrap_or(100) <= space {
            &compact
        } else {
            &small
        };
        font.draw_right(
            t,
            &text,
            right,
            y + 29 - font.height(),
            INK.source,
            bg.source,
        )?;
        label(t, unit, right + 3, y + 14, INK)?;
    }
    if d.debug_mode {
        super::dashboard::draw_debug_overlay(t, d, skin)?;
        label(
            t,
            if d.pressure_connected {
                d.pressure_hex
            } else {
                "Sensor offline"
            },
            12,
            193,
            INK,
        )?;
        return label(
            t,
            if d.bluetooth_on {
                "Bluetooth on"
            } else {
                "Bluetooth off"
            },
            12,
            214,
            INK,
        );
    }
    if !d.pressure_connected && !d.scale_connected {
        label(t, "Connect pressure sensor to Port A", 63, 166, INK)?;
        return label(
            t,
            if d.bluetooth_on {
                "Waiting for scale"
            } else {
                "Bluetooth off"
            },
            112,
            190,
            INK,
        );
    }
    let plot = skin.layout.graph.plot;
    let base = plot.y + plot.height as i32 - 1;
    let end = plot.x + plot.width as i32;
    rect(t, 24, 147, 13, 5, orange)?;
    label(
        t,
        if d.pressure_connected {
            "PRESSURE"
        } else {
            "SENSOR OFF"
        },
        42,
        141,
        INK,
    )?;
    rect(t, 226, 147, 13, 5, INK)?;
    label(
        t,
        if d.scale_connected {
            "YIELD"
        } else {
            "SCALE OFF"
        },
        244,
        141,
        INK,
    )?;
    rect(t, plot.x, plot.y, 2, plot.height, orange)?;
    rect(t, end, plot.y, 2, plot.height, INK)?;
    rect(t, plot.x, base, plot.width, 2, INK)?;
    for (i, (bar, g)) in [
        ("12", "60"),
        ("9", "45"),
        ("6", "30"),
        ("3", "15"),
        ("0", "0"),
    ]
    .into_iter()
    .enumerate()
    {
        let y = plot.y + i as i32 * (base - plot.y) / 4;
        small.draw_right(t, bar, 18, y - 8, orange.source, bg.source)?;
        label(t, g, 301, y - 8, INK)?;
        rect(t, 20, y, 4, 1, orange)?;
        rect(t, end + 2, y, 4, 1, INK)?;
    }
    for (i, text) in ["-30s", "-25", "-20", "-15", "-10", "-5", "now"]
        .into_iter()
        .enumerate()
    {
        let x = plot.x + i as i32 * plot.width as i32 / 6;
        rect(t, x, base + 2, 1, 4, INK)?;
        label(t, text, x - small.measure(text).unwrap() / 2, 222, INK)?;
    }
    for (connected, values, max, c) in [
        (
            d.pressure_connected,
            d.pressure_history,
            MAX_BAR * 1000,
            orange,
        ),
        (
            d.scale_connected,
            d.weight_history_tenths,
            (CUP_GRAMS * 10.) as i32,
            INK,
        ),
    ] {
        if connected {
            draw_graph(
                t,
                values,
                d.history_times_ms,
                max,
                c.render,
                d.antialias_graph,
                skin,
            )?;
            if let Some(&last) = values.last() {
                let y = base - i32::from(last).clamp(0, max) * (base - plot.y) / max;
                Circle::with_center(Point::new(end - 1, y), 5)
                    .into_styled(PrimitiveStyle::with_fill(c.render))
                    .draw(t)?;
            }
        }
    }
    Ok(())
}
