#[cfg(not(windows))]
use crate::{decoder::Decoder, transport};
#[cfg(not(windows))]
use sdl2::{event::Event, keyboard::Keycode};
use std::{
    env,
    io::{Error, Read},
    net::TcpStream,
    path::PathBuf,
    process::{Child, Command},
    sync::atomic::{AtomicBool, Ordering::Relaxed},
    thread,
    time::{Duration, Instant},
};
#[cfg(not(windows))]
use std::{
    process::Stdio,
    sync::{mpsc::Sender, Arc},
};
type Result<T> = std::result::Result<T, String>;
const SERVER: &str = "scrcpy-server-v5.2";
#[cfg(all(not(test), not(windows)))]
const SINK: &str = "tahu_mirror";
#[cfg(all(test, not(windows)))]
const SINK: &str = "tahu_mirror_test";
#[cfg(windows)]
fn adb() -> Command {
    use std::os::windows::process::CommandExt;
    let dir = env::current_exe()
        .unwrap_or_default()
        .parent()
        .unwrap_or(std::path::Path::new("."))
        .to_owned();
    let sdk = PathBuf::from(env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("Android/Sdk/platform-tools/adb.exe");
    let bin = env::var_os("ADB")
        .map(PathBuf::from)
        .or_else(|| {
            [dir.join("platform-tools/adb.exe"), dir.join("adb.exe"), sdk]
                .into_iter()
                .find(|p| p.is_file())
        })
        .unwrap_or_else(|| PathBuf::from("adb.exe"));
    let mut cmd = Command::new(bin);
    cmd.creation_flags(0x08000000);
    cmd
}
#[cfg(not(windows))]
fn adb() -> Command {
    let sdk = PathBuf::from(env::var_os("HOME").unwrap_or_default())
        .join("Android/Sdk/platform-tools/adb");
    Command::new(env::var_os("ADB").unwrap_or_else(|| {
        if sdk.is_file() {
            sdk.into_os_string()
        } else {
            "adb".into()
        }
    }))
}
fn output(c: &mut Command) -> Result<String> {
    let r = c
        .output()
        .map_err(|e| format!("{:?} • {e}", c.get_program()))?;
    if !r.status.success() {
        return Err(format!(
            "{:?} • {}",
            c.get_program(),
            String::from_utf8_lossy(&r.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&r.stdout).trim().into())
}
#[derive(Clone, PartialEq, Debug)]
pub struct Phone {
    pub serial: String,
    pub label: String,
    pub ready: bool,
}
fn parse(raw: &str) -> Vec<Phone> {
    let mut items = Vec::new();
    for line in raw.lines().skip(1) {
        let mut it = line.split_whitespace();
        let (Some(id), Some(state)) = (it.next(), it.next()) else {
            continue;
        };
        if id.starts_with("emulator-") || id.contains(':') || id.contains("_adb-tls-") {
            continue;
        }
        let detail = match state {
            "device" => line
                .split_whitespace()
                .find_map(|x| x.strip_prefix("model:"))
                .unwrap_or("Android")
                .replace('_', " "),
            "unauthorized" => "Izinkan USB debugging di HP".into(),
            "offline" => "Offline • sambungkan ulang".into(),
            _ => "Periksa izin USB".into(),
        };
        items.push(Phone {
            serial: id.into(),
            label: format!("{detail}  ·  {id}"),
            ready: state == "device",
        });
    }
    items.sort_by_key(|p| !p.ready);
    items
}
pub fn devices() -> Result<Vec<Phone>> {
    output(adb().args(["devices", "-l"])).map(|s| parse(&s))
}
fn io(e: Error) -> String {
    e.to_string()
}
fn sleep(ms: u64) {
    thread::sleep(Duration::from_millis(ms))
}

#[derive(Default)]
pub(crate) struct Resources {
    children: Vec<Child>,
    sockets: Vec<TcpStream>,
    forward: Option<(String, String)>,
    #[cfg(not(windows))]
    module: Option<String>,
}
impl Drop for Resources {
    fn drop(&mut self) {
        for stream in &self.sockets {
            let _ = stream.shutdown(std::net::Shutdown::Both);
        }
        for c in &mut self.children {
            let _ = c.kill();
        }
        for c in &mut self.children {
            let _ = c.wait();
        }
        #[cfg(not(windows))]
        if let Some(id) = &self.module {
            let _ = output(Command::new("pactl").args(["unload-module", id]));
        }
        if let Some((serial, port)) = &self.forward {
            let _ = output(adb().args(["-s", serial, "forward", "--remove", port]));
        }
    }
}
impl Resources {
    fn spawn(&mut self, c: &mut Command) -> Result<&mut Child> {
        self.children.push(
            c.spawn()
                .map_err(|e| format!("{:?} • {e}", c.get_program()))?,
        );
        Ok(self.children.last_mut().unwrap())
    }
    pub(crate) fn source(
        &mut self,
        serial: &str,
        fps: u32,
        stop: &AtomicBool,
    ) -> Result<(TcpStream, TcpStream)> {
        #[cfg(windows)]
        let path = env::current_exe().map_err(io)?.with_file_name(SERVER);
        #[cfg(not(windows))]
        let path = env::current_exe()
            .map_err(io)?
            .parent()
            .unwrap()
            .join("../share/tahu-mirror")
            .join(SERVER);
        #[cfg(windows)]
        if !path.is_file() {
            return Err("Ekstrak semua berkas ZIP, termasuk scrcpy-server-v5.2.".into());
        }
        #[cfg(not(windows))]
        let path = if path.is_file() {
            path
        } else {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("vendor")
                .join(SERVER)
        };
        let id = format!("{:08x}", std::process::id());
        let remote = format!("/data/local/tmp/tahu-{id}.jar");
        output(adb().args(["-s", serial, "push"]).arg(path).arg(&remote))?;
        let port = output(adb().args([
            "-s",
            serial,
            "forward",
            "tcp:0",
            &format!("localabstract:scrcpy_{id}"),
        ]))?
        .parse::<u16>()
        .map_err(|_| "Port ADB tidak valid")?;
        self.forward = Some((serial.into(), format!("tcp:{port}")));
        let bitrate = if fps == 30 { "4000000" } else { "7000000" };
        let server = self.spawn(adb().args([
            "-s",
            serial,
            "shell",
            &format!("CLASSPATH={remote}"),
            "app_process",
            "/",
            "com.genymobile.scrcpy.Server",
            "5.2",
            &format!("scid={id}"),
            "tunnel_forward=true",
            "control=false",
            "send_device_meta=false",
            "send_stream_meta=false",
            "send_frame_meta=true",
            // Only repeat an unchanged surface after 500 ms. Live frames keep their cap.
            "video_codec_options=repeat-previous-frame-after:long=500000",
            "send_dummy_byte=true",
            "video_codec=h264",
            "max_size=1280",
            &format!("max_fps={fps}"),
            &format!("video_bit_rate={bitrate}"),
            "audio=true",
            "audio_codec=raw",
            "audio_source=output",
        ]))?;
        let addr = ("127.0.0.1", port);
        let start = Instant::now();
        loop {
            if stop.load(Relaxed)
                || start.elapsed().as_secs() > 10
                || server.try_wait().map_err(io)?.is_some()
            {
                return Err("Server Android gagal tersambung. Buka kunci dan periksa USB.".into());
            }
            if let Ok(mut video) = TcpStream::connect(addr) {
                video
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .map_err(io)?;
                let mut dummy = [1];
                if video.read_exact(&mut dummy).is_ok() && dummy == [0] {
                    video.set_read_timeout(None).map_err(io)?;
                    let audio = TcpStream::connect(addr).map_err(io)?;
                    self.sockets = vec![
                        video.try_clone().map_err(io)?,
                        audio.try_clone().map_err(io)?,
                    ];
                    return Ok((video, audio));
                }
            }
            sleep(100)
        }
    }
    #[cfg(not(windows))]
    fn demo(&mut self, fps: u32) -> Result<(std::process::ChildStdout, Stdio)> {
        let video = self
            .spawn(
                ffmpeg()
                    .args([
                        "-re",
                        "-f",
                        "lavfi",
                        "-i",
                        &format!("testsrc2=size=1280x720:rate={fps}"),
                        "-c:v",
                        "libx264",
                        "-x264-params",
                        "aud=1",
                        "-preset",
                        "ultrafast",
                        "-tune",
                        "zerolatency",
                        "-f",
                        "h264",
                        "-",
                    ])
                    .stdout(Stdio::piped()),
            )?
            .stdout
            .take()
            .unwrap();
        let audio = self
            .spawn(
                ffmpeg()
                    .args([
                        "-re",
                        "-f",
                        "lavfi",
                        "-i",
                        "sine=frequency=440:sample_rate=48000",
                        "-af",
                        "volume=0.2",
                        "-ac",
                        "2",
                        "-f",
                        "s16le",
                        "-",
                    ])
                    .stdout(Stdio::piped()),
            )?
            .stdout
            .take()
            .unwrap();
        Ok((video, audio.into()))
    }
    #[cfg(not(windows))]
    fn audio(&mut self, input: Stdio) -> Result<usize> {
        if output(Command::new("pactl").args(["list", "short", "sinks"]))?
            .lines()
            .any(|l| l.split_whitespace().nth(1) == Some(SINK))
        {
            return Err("Kanal sudah dipakai".into());
        }
        self.module = Some(output(Command::new("pactl").args([
            "load-module",
            "module-null-sink",
            &format!("sink_name={SINK}"),
            "rate=48000",
            "channels=2",
            if cfg!(test) {
                "sink_properties=device.description=Tahu_Mirror_Test"
            } else {
                "sink_properties=device.description=Tahu_Mirror_Game"
            },
        ]))?);
        self.spawn(
            Command::new("pacat")
                .args([
                    "--playback",
                    &format!("--device={SINK}"),
                    if cfg!(test) {
                        "--client-name=Tahu Mirror Test"
                    } else {
                        "--client-name=Tahu Mirror"
                    },
                    "--raw",
                    "--format=s16le",
                    "--rate=48000",
                    "--channels=2",
                    "--latency-msec=25",
                ])
                .stdin(input),
        )?;
        Ok(self.children.len() - 1)
    }
}
#[cfg(not(windows))]
fn ffmpeg() -> Command {
    let mut c = Command::new("ffmpeg");
    c.args(["-hide_banner", "-loglevel", "error", "-nostdin"]);
    c
}
#[cfg(not(windows))]
pub struct Config {
    pub serial: Option<String>,
    pub fps: u32,
    pub vaapi: bool,
}
#[cfg(not(windows))]
pub fn run(cfg: Config, stop: Arc<AtomicBool>, tx: Sender<String>) -> Result<()> {
    let mut res = Resources::default();
    let demo = cfg.serial.is_none();
    let receiving = Arc::new(AtomicBool::new(demo));
    let (video, mut sound) = if let Some(id) = cfg.serial {
        let (video, stream) = res.source(&id, cfg.fps, &stop)?;
        let sound = res.audio(Stdio::piped()).map_err(|e| eprintln!("{e}")).ok();
        let sink = sound.and_then(|i| res.children[i].stdin.take());
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .map_err(io)?;
        transport::audio(std::io::BufReader::new(stream), sink, receiving.clone());
        (transport::video(video), sound)
    } else {
        let (video, audio) = res.demo(cfg.fps)?;
        (
            transport::demo(video),
            res.audio(audio).map_err(|e| eprintln!("{e}")).ok(),
        )
    };
    let mut decoder = Decoder::new(cfg.vaapi)?;
    let sdl = sdl2::init()?;
    let subsystem = sdl.video()?;
    let window = subsystem
        .window("Tahu Mirror - Game", 1280, 720)
        .position_centered()
        .resizable()
        .build()
        .map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    canvas
        .set_logical_size(1280, 720)
        .map_err(|e| e.to_string())?;
    let creator = canvas.texture_creator();
    let mut texture = None;
    let mut events = sdl.event_pump()?;
    let mut last = Instant::now();
    let mut count = 0;
    let mut started = false;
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
        match video.recv_timeout(Duration::from_millis(50)) {
            Ok(packet) => {
                count += decoder.render(&packet, &creator, &mut texture, &mut canvas)?;
                started |= count > 0;
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => return Err("Video terputus. Periksa USB.".into()),
        }
        if !started && last.elapsed().as_secs() > 12 {
            return Err("Belum ada video. Coba dekoder CPU.".into());
        }
        if started && last.elapsed().as_secs() >= 1 {
            if let Some(i) = sound {
                if res.children[i].try_wait().map_err(io)?.is_some() {
                    sound = None
                }
            }
            let audio = if sound.is_some() && receiving.load(Relaxed) {
                "Audio game aktif"
            } else {
                "Audio tidak tersedia"
            };
            let _ = tx.send(format!(
                "{}   •   {:.0} FPS   •   {audio}",
                if demo { "Uji" } else { "Aktif" },
                count as f32 / last.elapsed().as_secs_f32()
            ));
            last = Instant::now();
            count = 0;
        }
    }
    Ok(())
}
#[test]
fn usb() {
    let d=parse("List of devices attached\na unauthorized usb:1\nb device usb:2 model:Redmi_Note\n192.168.1.1:5555 device\nemulator-5554 device\n");
    assert_eq!(d.len(), 2);
    assert_eq!(d[0].serial, "b");
    assert!(!d[1].ready);
}

#[cfg(not(windows))]
#[test]
#[ignore = "requires X11, PipeWire and FFmpeg, run make test-usb"]
fn simulated_usb() {
    assert!(env::var("ADB").unwrap().ends_with("/fake-adb"));
    assert_eq!(devices().unwrap()[0].serial, "TEST");
    let (tx, rx) = std::sync::mpsc::channel();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let job = thread::spawn(move || {
        run(
            Config {
                serial: Some("TEST".into()),
                fps: 30,
                vaapi: env::var_os("TEST_VAAPI").is_some(),
            },
            flag,
            tx,
        )
    });
    let msg = rx.recv_timeout(Duration::from_secs(12));
    stop.store(true, Relaxed);
    job.join().unwrap().unwrap();
    let info = msg.unwrap();
    println!("{info}");
    assert!(info.contains("Audio game aktif"));
    assert!(
        !output(Command::new("pactl").args(["list", "short", "sinks"]))
            .unwrap()
            .contains(SINK)
    );
}
