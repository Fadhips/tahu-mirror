#![allow(clippy::duplicated_attributes)]
#![allow(dead_code)]
// GTK 3 ABI for the small set of controls in the main window.
use std::ffi::c_void;
pub type W = *mut c_void;
pub type S = *const i8;
#[link(name = "libgtk-3.so.0", kind = "dylib", modifiers = "+verbatim")]
#[link(name = "libgdk-3.so.0", kind = "dylib", modifiers = "+verbatim")]
#[link(name = "libgobject-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
#[link(name = "libglib-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn gtk_init(a: W, b: W);
    pub fn gtk_main();
    pub fn gtk_main_quit();
    pub fn gtk_window_new(t: i32) -> W;
    pub fn gtk_window_set_default_icon_name(s: S);
    pub fn gtk_window_set_title(w: W, s: S);
    pub fn gtk_window_set_default_size(w: W, x: i32, y: i32);
    pub fn gtk_window_set_position(w: W, p: i32);
    pub fn gtk_window_iconify(w: W);
    pub fn gtk_container_add(w: W, c: W);
    pub fn gtk_container_set_border_width(w: W, n: u32);
    pub fn gtk_box_new(v: i32, s: i32) -> W;
    pub fn gtk_box_pack_start(w: W, c: W, e: i32, f: i32, p: u32);
    pub fn gtk_widget_set_name(w: W, s: S);
    pub fn gtk_widget_set_sensitive(w: W, b: i32);
    pub fn gtk_widget_show_all(w: W);
    pub fn gtk_label_new(s: S) -> W;
    pub fn gtk_label_set_xalign(w: W, x: f32);
    pub fn gtk_label_set_text(w: W, s: S);
    pub fn gtk_label_set_line_wrap(w: W, v: i32);
    pub fn gtk_label_set_max_width_chars(w: W, v: i32);
    pub fn gtk_entry_new() -> W;
    pub fn gtk_entry_set_visibility(w: W, b: i32);
    pub fn gtk_entry_set_placeholder_text(w: W, s: S);
    pub fn gtk_entry_get_text(w: W) -> S;
    pub fn gtk_entry_set_text(w: W, s: S);
    pub fn gtk_check_button_new_with_label(s: S) -> W;
    pub fn gtk_toggle_button_get_active(w: W) -> i32;
    pub fn gtk_button_new_with_label(s: S) -> W;
    pub fn gtk_combo_box_text_new() -> W;
    pub fn gtk_combo_box_text_append_text(w: W, s: S);
    pub fn gtk_combo_box_set_active(w: W, i: i32);
    pub fn gtk_combo_box_get_active(w: W) -> i32;
    pub fn gtk_css_provider_new() -> W;
    pub fn gtk_css_provider_load_from_data(p: W, s: S, n: isize, e: W) -> i32;
    pub fn gtk_style_context_add_provider_for_screen(w: W, p: W, n: u32);
    pub fn gdk_screen_get_default() -> W;
    pub fn g_signal_connect_data(w: W, s: S, f: *const (), data: W, d: W, t: i32) -> u64;
    pub fn g_timeout_add(ms: u32, f: extern "C" fn(W) -> i32, data: W) -> u32;
    pub fn gtk_widget_set_size_request(w: W, x: i32, y: i32);
    pub fn gtk_button_set_label(w: W, s: S);
    pub fn gtk_combo_box_text_remove_all(w: W);
    pub fn gtk_label_set_ellipsize(w: W, v: i32);
    pub fn gtk_window_set_resizable(w: W, b: i32);
}
