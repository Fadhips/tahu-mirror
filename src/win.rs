// Windows controller and capture window run separately so capture never includes the controls.
use crate::{
    session::{self, Phone, Resources},
    transport,
};
use ab_glyph::{point, Font, FontArc, ScaleFont};
use openh264::{decoder::Decoder, formats::YUVSource};
use sdl2::{
    audio::{AudioCallback, AudioSpecDesired},
    event::{Event, WindowEvent},
    keyboard::Keycode,
    mouse::MouseButton,
    pixels::{Color, PixelFormatEnum},
    rect::Rect,
    render::{BlendMode, WindowCanvas},
};
use std::{
    collections::VecDeque,
    env,
    io::{self, BufRead, Read, Write},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc, Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
type Result<T> = std::result::Result<T, String>;
fn err(e: impl ToString) -> String {
    e.to_string()
}
const MINT: Color = Color::RGB(119, 229, 205);
const GOLD: Color = Color::RGB(255, 202, 112);
const INK: Color = Color::RGB(16, 20, 30);
const LIGHT: Color = Color::RGB(234, 240, 252);
const GREY: Color = Color::RGB(170, 185, 205);
const TILE: Color = Color::RGB(37, 46, 64);

fn text(
    c: &mut WindowCanvas,
    font: &FontArc,
    x: i32,
    y: i32,
    size: f32,
    color: Color,
    msg: &str,
) -> Result<()> {
    let f = font.as_scaled(size);
    let mut pen = 0.;
    for ch in msg.chars() {
        let g = f.scaled_glyph(ch);
        let advance = f.h_advance(g.id);
        if pen + advance > (510 - x) as f32 {
            break;
        }
        let mut glyph = g;
        glyph.position = point(pen, f.ascent());
        if let Some(outline) = font.outline_glyph(glyph) {
            let b = outline.px_bounds();
            outline.draw(|dx, dy, a| {
                c.set_draw_color(Color::RGBA(color.r, color.g, color.b, (a * 255.) as u8));
                let _ = c.draw_point((
                    x + b.min.x as i32 + dx as i32,
                    y + b.min.y as i32 + dy as i32,
                ));
            });
        }
        pen += advance;
    }
    Ok(())
}
fn tile(
    c: &mut WindowCanvas,
    font: &FontArc,
    r: Rect,
    bg: Color,
    fg: Color,
    label: &str,
) -> Result<()> {
    c.set_draw_color(bg);
    c.fill_rect(r)?;
    text(c, font, r.x + 14, r.y + 12, 21., fg, label)
}
struct Panel {
    phones: Vec<Phone>,
    index: usize,
    fps: u32,
    outputs: Vec<String>,
    out: usize,
    note: String,
    active: Option<Child>,
    no_adb: bool,
}
impl Panel {
    fn draw(&self, c: &mut WindowCanvas, f: &FontArc) -> Result<()> {
        c.set_draw_color(INK);
        c.clear();
        text(c, f, 26, 18, 42., LIGHT, "Tahu Mirror")?;
        text(c, f, 362, 33, 17., MINT, "WINDOWS   /   USB")?;
        text(c, f, 28, 77, 19., MINT, &self.note)?;
        text(
            c,
            f,
            28,
            120,
            18.,
            GREY,
            "Perangkat Android     /     klik untuk beralih",
        )?;
        let phone = if self.no_adb {
            "Unduh Platform Tools untuk Windows  ↗"
        } else {
            self.phones
                .get(self.index)
                .map(|p| p.label.as_str())
                .unwrap_or("Menunggu HP Android…")
        };
        tile(c, f, Rect::new(26, 146, 484, 48), TILE, LIGHT, phone)?;
        for (fps, x) in [(30, 26), (60, 274)] {
            let selected = self.fps == fps;
            tile(
                c,
                f,
                Rect::new(x, 211, 236, 48),
                if selected { MINT } else { TILE },
                if selected { INK } else { LIGHT },
                &format!("720p    /    {fps} FPS"),
            )?;
        }
        text(
            c,
            f,
            28,
            281,
            18.,
            GREY,
            "Output audio game     /     klik untuk beralih",
        )?;
        tile(
            c,
            f,
            Rect::new(26, 308, 484, 48),
            TILE,
            LIGHT,
            &self.outputs[self.out],
        )?;
        let busy = self.active.is_some();
        tile(
            c,
            f,
            Rect::new(26, 381, 176, 48),
            TILE,
            if busy { GREY } else { LIGHT },
            "Uji tanpa HP",
        )?;
        let ready = busy || self.phones.get(self.index).is_some_and(|p| p.ready);
        tile(
            c,
            f,
            Rect::new(216, 381, 294, 48),
            if ready { GOLD } else { TILE },
            if ready { INK } else { GREY },
            if busy { "Berhenti" } else { "Mulai mirroring" },
        )?;
        text(
            c,
            f,
            28,
            456,
            18.,
            GREY,
            "Sumber jendela    /    Tahu Mirror - Game",
        )?;
        text(
            c,
            f,
            28,
            482,
            18.,
            GREY,
            "Audio aplikasi      /    tahu-mirror.exe",
        )?;
        c.present();
        Ok(())
    }
    fn launch(&mut self, demo: bool, tx: mpsc::Sender<String>) -> Result<()> {
        let serial = if demo {
            "--demo"
        } else if let Some(p) = self.phones.get(self.index).filter(|p| p.ready) {
            &p.serial
        } else {
            return Ok(());
        };
        let mut child = Command::new(env::current_exe().map_err(err)?)
            .args([
                "--session",
                serial,
                &self.fps.to_string(),
                if self.out == 0 {
                    ""
                } else {
                    &self.outputs[self.out]
                },
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(err)?;
        let stream = child.stdout.take().unwrap();
        thread::spawn(move || {
            for line in io::BufReader::new(stream)
                .lines()
                .map_while(std::result::Result::ok)
            {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        self.note = "Menyiapkan video dan audio…".into();
        self.active = Some(child);
        Ok(())
    }
    fn stop(&mut self) {
        if let Some(p) = self.active.as_mut() {
            drop(p.stdin.take());
            self.note = "Menghentikan sesi…".into();
        }
    }
}
impl Drop for Panel {
    fn drop(&mut self) {
        self.stop();
        if let Some(mut p) = self.active.take() {
            let _ = p.wait();
        }
    }
}
pub fn run() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    if args.get(1).is_some_and(|x| x == "--session") && args.len() == 5 {
        if let Err(e) = stream(&args[2], args[3].parse().unwrap_or(30), &args[4]) {
            println!("Gagal • {e}")
        }
        return Ok(());
    }
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    let fontdir =
        std::path::PathBuf::from(env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into()))
            .join("Fonts");
    let font = ["segoeui.ttf", "arial.ttf", "tahoma.ttf", "DejaVuSans.ttf"]
        .iter()
        .find_map(|name| FontArc::try_from_vec(std::fs::read(fontdir.join(name)).ok()?).ok())
        .ok_or("Font Windows tidak ditemukan")?;
    let mut c = video
        .window("Tahu Mirror", 536, 528)
        .position_centered()
        .build()
        .map_err(err)?
        .into_canvas()
        .software()
        .build()
        .map_err(err)?;
    c.set_blend_mode(BlendMode::Blend);
    let mut events = sdl.event_pump()?;
    let mut outputs = vec!["Default Windows".into()];
    if let Ok(a) = sdl.audio() {
        for i in 0..a.num_audio_playback_devices().unwrap_or(0) {
            if let Ok(name) = a.audio_playback_device_name(i) {
                outputs.push(name)
            }
        }
    }
    let mut p = Panel {
        phones: vec![],
        index: 0,
        fps: if args.iter().any(|v| v == "--demo-60") {
            60
        } else {
            30
        },
        outputs,
        out: 0,
        note: "Mencari HP Android…".into(),
        active: None,
        no_adb: false,
    };
    let (tx, rx) = mpsc::channel();
    let (send, scan) = mpsc::channel();
    let mut scanning = false;
    let mut next = Instant::now();
    if args.iter().any(|v| v == "--demo" || v == "--demo-60") {
        p.launch(true, tx.clone())?
    }
    let mut dirty = true;
    loop {
        if p.active.is_none() && !scanning && Instant::now() >= next {
            scanning = true;
            let send = send.clone();
            thread::spawn(move || {
                let _ = send.send(session::devices());
            });
        }
        if let Ok(result) = scan.try_recv() {
            scanning = false;
            next = Instant::now() + Duration::from_secs(2);
            let missing = result.is_err();
            let phones = result.unwrap_or_default();
            if p.active.is_none()
                && (p.no_adb != missing || p.phones != phones || p.note == "Mencari HP Android…")
            {
                p.index = 0;
                p.phones = phones;
                p.no_adb = missing;
                p.note = if missing {
                    "ADB belum siap. Klik tombol perangkat di bawah."
                } else if p.phones.is_empty() {
                    "Hubungkan kabel data dan izinkan USB debugging."
                } else {
                    "Pilih perangkat dan preset video."
                }
                .into();
                dirty = true;
            }
        }
        for msg in rx.try_iter() {
            p.note = msg;
            dirty = true;
        }
        if let Some(child) = p.active.as_mut() {
            if child.try_wait().map_err(err)?.is_some() {
                p.active = None;
                dirty = true;
                if !p.note.starts_with("Gagal") {
                    p.note = "Sesi selesai".into()
                }
            }
        }
        if dirty {
            p.draw(&mut c, &font)?;
            dirty = false
        }
        match events.wait_event_timeout(100) {
            Some(Event::Quit { .. }) => break,
            Some(Event::Window {
                win_event: WindowEvent::Exposed,
                ..
            }) => dirty = true,
            Some(Event::MouseButtonUp {
                mouse_btn: MouseButton::Left,
                x,
                y,
                ..
            }) if (26..510).contains(&x) => {
                dirty = true;
                if p.active.is_some() {
                    if (381..429).contains(&y) && x >= 216 {
                        p.stop()
                    }
                    continue;
                }
                match y {
                    146..=193 if p.no_adb => {
                        let _ = sdl2::url::open_url(
                            "https://developer.android.com/tools/releases/platform-tools",
                        );
                    }
                    146..=193 if !p.phones.is_empty() => p.index = (p.index + 1) % p.phones.len(),
                    211..=258 => p.fps = if x < 268 { 30 } else { 60 },
                    308..=355 => p.out = (p.out + 1) % p.outputs.len(),
                    381..=428 if x < 202 => p.launch(true, tx.clone())?,
                    381..=428 if x >= 216 => p.launch(false, tx.clone())?,
                    _ => {}
                }
            }
            _ => {}
        }
    }
    Ok(())
}

#[derive(Clone, Default)]
struct Pcm(Arc<Mutex<VecDeque<i16>>>);
impl Write for Pcm {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let mut q = self.0.lock().unwrap();
        q.extend(b.as_chunks::<2>().0.iter().copied().map(i16::from_le_bytes));
        // Bound playback delay if the selected output stalls.
        let extra = q.len().saturating_sub(4800);
        q.drain(..extra);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl AudioCallback for Pcm {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        let mut q = self.0.lock().unwrap();
        for s in out {
            *s = q.pop_front().unwrap_or(0)
        }
    }
}
fn stream(serial: &str, fps: u32, output: &str) -> Result<()> {
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    thread::spawn(move || {
        let _ = io::stdin().read(&mut [0]);
        flag.store(true, Relaxed)
    });
    let mut resources = Resources::default();
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    let receiving = Arc::new(AtomicBool::new(false));
    let pcm = Pcm::default();
    let sink = pcm.clone();
    let audio = sdl
        .audio()
        .and_then(|a| {
            a.open_playback(
                if output.is_empty() {
                    None
                } else {
                    Some(output)
                },
                &AudioSpecDesired {
                    freq: Some(48000),
                    channels: Some(2),
                    samples: Some(512),
                },
                move |_| pcm,
            )
        })
        .ok();
    if let Some(d) = &audio {
        d.resume()
    }
    let demo = serial == "--demo";
    let packets = if demo {
        let path = env::current_exe().map_err(err)?.with_file_name("demo.h264");
        let sample = std::fs::read(path).map_err(err)?;
        if sample.is_empty() {
            return Err("Berkas demo kosong".into());
        }
        struct Loop(io::Cursor<Vec<u8>>);
        impl Read for Loop {
            fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
                if self.0.position() as usize == self.0.get_ref().len() {
                    self.0.set_position(0)
                }
                self.0.read(out)
            }
        }
        transport::demo(Loop(io::Cursor::new(sample)))
    } else {
        let (v, a) = resources.source(serial, fps, &stop)?;
        a.set_read_timeout(Some(Duration::from_secs(5)))
            .map_err(err)?;
        transport::audio(
            io::BufReader::new(a),
            audio.as_ref().map(|_| sink),
            receiving.clone(),
        );
        transport::video(v)
    };
    let mut decoder = Decoder::new().map_err(err)?;
    let mut canvas = video
        .window("Tahu Mirror - Game", 1280, 720)
        .position_centered()
        .resizable()
        .build()
        .map_err(err)?
        .into_canvas()
        .build()
        .map_err(err)?;
    canvas.set_draw_color(Color::BLACK);
    canvas.set_logical_size(1280, 720).map_err(err)?;
    let creator = canvas.texture_creator();
    let mut tex = None;
    let mut dims = (0, 0);
    let mut events = sdl.event_pump()?;
    let mut start = Instant::now();
    let mut due = start;
    let mut count = 0;
    while !stop.load(Relaxed) {
        if events.poll_iter().any(|e| {
            matches!(
                e,
                Event::Quit { .. }
                    | Event::KeyDown {
                        keycode: Some(Keycode::Escape),
                        ..
                    }
            )
        }) {
            break;
        }
        let bytes = match packets.recv_timeout(Duration::from_millis(40)) {
            Ok(frame) => frame,
            Err(mpsc::RecvTimeoutError::Timeout) if start.elapsed().as_secs() < 12 => continue,
            Err(_) => return Err("Video terputus. Periksa USB.".into()),
        };
        if demo {
            thread::sleep(due.saturating_duration_since(Instant::now()));
            due += Duration::from_secs_f64(1. / fps as f64);
        }
        if let Some(yuv) = decoder.decode(&bytes).map_err(err)? {
            let (w, h) = yuv.dimensions();
            if dims != (w, h) {
                let mut t = creator
                    .create_texture_streaming(PixelFormatEnum::IYUV, w as u32, h as u32)
                    .map_err(err)?;
                t.set_scale_mode(sdl2::render::ScaleMode::Linear);
                tex = Some(t);
                dims = (w, h);
            }
            let t = tex.as_mut().ok_or("Dimensi video tidak valid")?;
            let (y, u, v) = yuv.strides();
            t.update_yuv(None, yuv.y(), y, yuv.u(), u, yuv.v(), v)
                .map_err(err)?;
            let scale = (1280. / w as f64).min(720. / h as f64);
            let (w, h) = (
                (w as f64 * scale).round() as u32,
                (h as f64 * scale).round() as u32,
            );
            canvas.clear();
            canvas.copy(
                t,
                None,
                Rect::new((1280 - w) as i32 / 2, (720 - h) as i32 / 2, w, h),
            )?;
            canvas.present();
            count += 1;
        }
        if start.elapsed().as_secs() >= 1 {
            let audio = if demo {
                "Uji video"
            } else if receiving.load(Relaxed) {
                "Audio game aktif"
            } else {
                "Tanpa audio"
            };
            println!(
                "Aktif    /    {:.0} FPS    /    {audio}",
                count as f64 / start.elapsed().as_secs_f64()
            );
            start = Instant::now();
            count = 0;
        }
    }
    Ok(())
}
