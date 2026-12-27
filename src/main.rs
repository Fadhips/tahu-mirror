mod decoder;
mod gtk;
mod session;
mod transport;
use gtk::*;
use session::{Config, Phone};
use std::{
    ffi::CString,
    ptr::null_mut as null,
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc::{self, Receiver},
        Arc,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

fn c(t: &str) -> CString {
    CString::new(t.replace('\0', "")).unwrap()
}
unsafe fn add(parent: W, w: W, name: &str, expand: bool) -> W {
    gtk_widget_set_name(w, c(name).as_ptr());
    gtk_box_pack_start(parent, w, expand as i32, 1, 0);
    w
}
unsafe fn label(p: W, t: &str, name: &str) -> W {
    let w = add(p, gtk_label_new(c(t).as_ptr()), name, false);
    gtk_label_set_xalign(w, 0.);
    w
}
unsafe fn combo(p: W, items: &[&str]) -> W {
    let w = add(p, gtk_combo_box_text_new(), "choice", true);
    for item in items {
        gtk_combo_box_text_append_text(w, c(item).as_ptr())
    }
    gtk_combo_box_set_active(w, 0);
    w
}
struct Job {
    stop: Arc<AtomicBool>,
    handle: JoinHandle<Result<(), String>>,
    messages: Receiver<String>,
}
struct Panel {
    phone: W,
    preset: W,
    decoder: W,
    start: W,
    demo: W,
    status: W,
    scan: Receiver<Result<Vec<Phone>, String>>,
    phones: Vec<Phone>,
    scan_error: bool,
    scanning: Arc<AtomicBool>,
    job: Option<Job>,
}
impl Panel {
    unsafe fn note(&self, t: &str) {
        gtk_label_set_text(self.status, c(t).as_ptr())
    }
    fn selected(&self) -> Option<&Phone> {
        self.phones
            .get(unsafe { gtk_combo_box_get_active(self.phone) } as usize)
            .filter(|p| p.ready)
    }
    unsafe fn controls(&self) {
        let busy = self.job.is_some();
        for w in [self.phone, self.preset, self.decoder, self.demo] {
            gtk_widget_set_sensitive(w, (!busy) as i32)
        }
        gtk_widget_set_sensitive(self.start, (busy || self.selected().is_some()) as i32);
        gtk_button_set_label(
            self.start,
            if busy {
                c"Berhenti"
            } else {
                c"Mulai mirroring"
            }
            .as_ptr(),
        );
        gtk_widget_set_name(self.start, if busy { c"stop" } else { c"start" }.as_ptr());
    }
    unsafe fn refresh(&mut self) {
        if let Some(job) = &self.job {
            for msg in job.messages.try_iter() {
                self.note(&msg)
            }
            if job.handle.is_finished() {
                let j = self.job.take().unwrap();
                self.scanning.store(true, Relaxed);
                match j.handle.join() {
                    Ok(Ok(())) => self.note("Sesi selesai"),
                    _ if j.stop.load(Relaxed) => self.note("Sesi selesai"),
                    Ok(Err(e)) => self.note(&e),
                    _ => self.note("Sesi gagal. Coba mulai ulang."),
                }
                self.controls();
            }
        }
        for result in self.scan.try_iter().collect::<Vec<_>>() {
            let err = result.is_err();
            let phones = result.unwrap_or_default();
            if self.phones == phones && self.scan_error == err {
                continue;
            }
            let index = self
                .selected()
                .and_then(|p| phones.iter().position(|x| x.ready && p.serial == x.serial))
                .unwrap_or(0);
            self.phones = phones;
            self.scan_error = err;
            gtk_combo_box_text_remove_all(self.phone);
            if self.phones.is_empty() {
                gtk_combo_box_text_append_text(
                    self.phone,
                    if err {
                        c"ADB tidak tersedia"
                    } else {
                        c"Menunggu HP Android…"
                    }
                    .as_ptr(),
                );
            }
            for p in &self.phones {
                gtk_combo_box_text_append_text(self.phone, c(&p.label).as_ptr())
            }
            gtk_combo_box_set_active(self.phone, index as i32);
            if self.job.is_none() {
                self.note(if self.selected().is_some() {
                    "HP siap • buka game dan mulai mirroring"
                } else {
                    "Sambungkan kabel data dan izinkan USB debugging."
                })
            }
        }
        if self.job.is_none() {
            gtk_widget_set_sensitive(self.start, self.selected().is_some() as i32)
        }
    }
    unsafe fn launch(&mut self, demo: bool) {
        if let Some(job) = &self.job {
            job.stop.store(true, Relaxed);
            self.note("Menghentikan sesi…");
            return;
        }
        let serial = if demo {
            None
        } else if let Some(p) = self.selected() {
            Some(p.serial.clone())
        } else {
            return;
        };
        let cfg = Config {
            serial,
            fps: if gtk_combo_box_get_active(self.preset) == 0 {
                30
            } else {
                60
            },
            vaapi: gtk_combo_box_get_active(self.decoder) == 0,
        };
        let (tx, messages) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        self.scanning.store(false, Relaxed);
        self.job = Some(Job {
            stop,
            messages,
            handle: thread::spawn(move || session::run(cfg, flag, tx)),
        });
        self.note("Menyiapkan video dan audio…");
        self.controls();
    }
}
extern "C" fn clicked(w: W, data: W) {
    unsafe {
        let p = &mut *data.cast::<Panel>();
        p.launch(w == p.demo)
    }
}
extern "C" fn tick(data: W) -> i32 {
    unsafe { (*data.cast::<Panel>()).refresh() };
    1
}
extern "C" fn quit(_: W, _: W) {
    unsafe { gtk_main_quit() }
}
fn main() {
    unsafe {
        gtk_init(null(), null());
        let style = gtk_css_provider_new();
        gtk_css_provider_load_from_data(style, c(include_str!("style.css")).as_ptr(), -1, null());
        gtk_style_context_add_provider_for_screen(gdk_screen_get_default(), style, 800);
        gtk_window_set_default_icon_name(c"tahu-mirror".as_ptr());
        let window = gtk_window_new(0);
        gtk_window_set_title(window, c"Tahu Mirror".as_ptr());
        gtk_window_set_resizable(window, 0);
        gtk_window_set_position(window, 1);
        let body = gtk_box_new(1, 14);
        gtk_container_set_border_width(body, 24);
        gtk_container_add(window, body);
        let top = add(body, gtk_box_new(0, 16), "top", false);
        let title = add(top, gtk_label_new(c"Tahu Mirror".as_ptr()), "title", true);
        gtk_label_set_xalign(title, 0.);
        label(top, "USB   /   ANDROID", "badge");
        let status = label(
            body,
            "Sambungkan kabel data dan izinkan USB debugging.",
            "status",
        );
        gtk_label_set_line_wrap(status, 1);
        gtk_label_set_max_width_chars(status, 49);
        let card = add(body, gtk_box_new(1, 10), "card", false);
        label(card, "Perangkat", "caption");
        let phone = combo(card, &["Menunggu HP Android…"]);
        let row = add(card, gtk_box_new(0, 12), "row", false);
        let left = add(row, gtk_box_new(1, 7), "left", true);
        let right = add(row, gtk_box_new(1, 7), "right", true);
        label(left, "Preset video", "caption");
        label(right, "Dekoder", "caption");
        let preset = combo(left, &["720p  ·  30 FPS", "720p  ·  60 FPS"]);
        let decoder = combo(right, &["Intel VAAPI", "CPU"]);
        if !std::path::Path::new("/dev/dri/renderD128").exists() {
            gtk_combo_box_set_active(decoder, 1)
        }
        let actions = add(body, gtk_box_new(0, 12), "actions", false);
        let demo = add(
            actions,
            gtk_button_new_with_label(c"Uji tanpa HP".as_ptr()),
            "demo",
            false,
        );
        let start = add(
            actions,
            gtk_button_new_with_label(c"Mulai mirroring".as_ptr()),
            "start",
            true,
        );
        let guide = add(body, gtk_box_new(1, 7), "card", false);
        label(guide, "Sumber di Tahu Studio", "heading");
        label(guide, "Game / Jendela    →    Tahu Mirror - Game", "detail");
        label(guide, "Audio desktop      →    Tahu_Mirror_Game", "detail");
        label(
            body,
            "Audio internal memerlukan Android 11 atau lebih baru.",
            "foot",
        );
        let (tx, scan) = mpsc::channel();
        let scanning = Arc::new(AtomicBool::new(true));
        let enabled = scanning.clone();
        thread::spawn(move || {
            while !enabled.load(Relaxed) || tx.send(session::devices()).is_ok() {
                thread::sleep(Duration::from_secs(2))
            }
        });
        let mut p = Box::new(Panel {
            phone,
            preset,
            decoder,
            start,
            demo,
            status,
            scan,
            phones: vec![],
            scan_error: false,
            scanning,
            job: None,
        });
        p.controls();
        let data = (&mut *p as *mut Panel).cast();
        for button in [start, demo] {
            g_signal_connect_data(
                button,
                c"clicked".as_ptr(),
                clicked as *const (),
                data,
                null(),
                0,
            );
        }
        g_signal_connect_data(
            window,
            c"destroy".as_ptr(),
            quit as *const (),
            data,
            null(),
            0,
        );
        g_timeout_add(150, tick, data);
        gtk_widget_show_all(window);
        if std::env::args().any(|x| x == "--demo-60") {
            gtk_combo_box_set_active(p.preset, 1);
            p.launch(true)
        } else if std::env::args().any(|x| x == "--demo") {
            p.launch(true)
        }
        gtk_main();
        if let Some(j) = p.job {
            j.stop.store(true, Relaxed);
            let _ = j.handle.join();
        }
    }
}
