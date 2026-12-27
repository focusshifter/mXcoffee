//! Emit one 30 fps demo cycle as raw RGB565LE frames on stdout.
use embedded_graphics::pixelcolor::{IntoStorage, Rgb565, RgbColor};
use mxcoffee::{
    demo::{loop_shot_ms, simulated_pressure_mbar, SimulatedScale, CYCLE_MS},
    fast_framebuffer::FastFrameBuffer,
    session::SessionState,
    ui::{draw_main_screen, UiData, GRAPH_WINDOW_MS, HEIGHT, HISTORY_LEN, WIDTH},
};
use std::io::{self, BufWriter, Write};

fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    let mut pixels = vec![Rgb565::BLACK; (WIDTH * HEIGHT) as usize];
    let mut bytes = vec![0; 2 * pixels.len()];
    let mut bean_history = mxcoffee::ui::BeanHistory::default();
    let mut session = SessionState::default();
    let mut scale = SimulatedScale::default();
    let mut pressure = [0; HISTORY_LEN];
    let mut weight = [0; HISTORY_LEN];
    let times = core::array::from_fn::<_, HISTORY_LEN, _>(|i| {
        (GRAPH_WINDOW_MS as usize * i).div_ceil(HISTORY_LEN) as u32
    });
    let mut last_history = 0;
    for frame in 0..CYCLE_MS * 30 / 1000 {
        let now = frame * 1000 / 30;
        let shot = loop_shot_ms(now);
        let sample = simulated_pressure_mbar(shot);
        session.update_pressure(sample, now);
        session.update_scale(true, scale.update(shot), now);
        if now - last_history >= u64::from(GRAPH_WINDOW_MS) / HISTORY_LEN as u64 {
            last_history = now;
            pressure.rotate_left(1);
            weight.rotate_left(1);
            pressure[HISTORY_LEN - 1] = sample;
            weight[HISTORY_LEN - 1] = (session.shot_weight * 10.) as i16;
        }
        bean_history.update(&session, sample, now);
        draw_main_screen(
            &mut FastFrameBuffer::new(&mut pixels, WIDTH as usize, HEIGHT as usize),
            UiData {
                bean_history: Some(&bean_history),
                pressure_history: &pressure,
                weight_history_tenths: &weight,
                history_times_ms: &times,
                last_pressure: sample,
                max_sensor_pressure: 20_000,
                shot_weight: session.shot_weight,
                flow_rate: session.flow_rate,
                bluetooth_on: true,
                scale_connected: true,
                scale_name: "SimScale",
                shot_time_tenths: session.current_shot_duration_ms(now) / 100,
                pressure_hex: "SIM SIM SIM",
                pressure_connected: true,
                debug_mode: false,
                last_refresh_ms: now,
                last_activity_ms: 0,
                now_ms: now,
                auto_off_timeout_ms: u64::MAX,
                timer_running: session.timer_running,
                frame_indicator: None,
                antialias_graph: true,
            },
        )
        .unwrap();
        for (dst, pixel) in bytes.chunks_exact_mut(2).zip(&pixels) {
            dst.copy_from_slice(&pixel.into_storage().to_le_bytes());
        }
        out.write_all(&bytes)?;
    }
    out.flush()
}
