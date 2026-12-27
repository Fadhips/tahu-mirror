// FFmpeg 6.1 ABI on Mint 22.2 amd64. All pointers stay on the rendering thread.
#[allow(
    dead_code,
    non_upper_case_globals,
    non_camel_case_types,
    non_snake_case,
    clippy::all
)]
#[path = "av.rs"]
mod av;
use av::*;
use sdl2::{
    pixels::PixelFormatEnum,
    rect::Rect,
    render::{ScaleMode, Texture, TextureCreator, WindowCanvas},
    sys,
    video::WindowContext,
};
use std::ptr::{null, null_mut};

#[link(name = "libavcodec.so.60", kind = "dylib", modifiers = "+verbatim")]
extern "C" {}
#[link(name = "libavutil.so.58", kind = "dylib", modifiers = "+verbatim")]
extern "C" {}

unsafe extern "C" fn choose_vaapi(
    _: *mut AVCodecContext,
    mut f: *const AVPixelFormat,
) -> AVPixelFormat {
    while *f != AV_PIX_FMT_NONE {
        if *f == AV_PIX_FMT_VAAPI {
            return *f;
        }
        f = f.add(1);
    }
    AV_PIX_FMT_NONE
}

pub struct Decoder {
    ctx: *mut AVCodecContext,
    packet: *mut AVPacket,
    frame: *mut AVFrame,
    download: *mut AVFrame,
}
impl Drop for Decoder {
    fn drop(&mut self) {
        unsafe {
            av_packet_free(&mut self.packet);
            av_frame_free(&mut self.frame);
            av_frame_free(&mut self.download);
            avcodec_free_context(&mut self.ctx);
        }
    }
}
impl Decoder {
    pub fn new(hw: bool) -> Result<Self, String> {
        unsafe {
            let codec = avcodec_find_decoder_by_name(c"h264".as_ptr());
            if codec.is_null() {
                return Err("Dekoder H.264 tidak tersedia".into());
            }
            let d = Self {
                ctx: avcodec_alloc_context3(codec),
                packet: av_packet_alloc(),
                frame: av_frame_alloc(),
                download: av_frame_alloc(),
            };
            if d.ctx.is_null() || d.packet.is_null() || d.frame.is_null() || d.download.is_null() {
                return Err("Memori dekoder tidak cukup".into());
            }
            (*d.ctx).flags |= AV_CODEC_FLAG_LOW_DELAY as i32;
            (*d.ctx).thread_count = if hw { 1 } else { 2 };
            if hw {
                if av_hwdevice_ctx_create(
                    &mut (*d.ctx).hw_device_ctx,
                    AV_HWDEVICE_TYPE_VAAPI,
                    c"/dev/dri/renderD128".as_ptr(),
                    null_mut(),
                    0,
                ) < 0
                {
                    return Err("Intel VAAPI tidak tersedia. Pilih CPU.".into());
                }
                (*d.ctx).get_format = Some(choose_vaapi);
            }
            if avcodec_open2(d.ctx, codec, null_mut()) < 0 {
                return Err("Gagal membuka dekoder".into());
            }
            Ok(d)
        }
    }
    pub fn render<'a>(
        &mut self,
        packet: &[u8],
        creator: &'a TextureCreator<WindowContext>,
        texture: &mut Option<Texture<'a>>,
        canvas: &mut WindowCanvas,
    ) -> Result<u32, String> {
        // av_new_packet adds the zero padding required by the H.264 bitstream reader.
        unsafe {
            if av_new_packet(
                self.packet,
                i32::try_from(packet.len()).map_err(|_| "Paket terlalu besar")?,
            ) < 0
            {
                return Err("Alokasi paket gagal".into());
            }
            std::ptr::copy_nonoverlapping(packet.as_ptr(), (*self.packet).data, packet.len());
            let sent = avcodec_send_packet(self.ctx, self.packet);
            av_packet_unref(self.packet);
            if sent < 0 {
                return Err("Gagal mendekode H.264. Coba dekoder CPU.".into());
            }
            let mut n = 0;
            loop {
                let rc = avcodec_receive_frame(self.ctx, self.frame);
                if rc == -11 {
                    return Ok(n);
                } // AVERROR(EAGAIN) on Linux
                if rc < 0 {
                    return Err("Video Android tidak valid".into());
                }
                let src = &*self.frame;
                let f = if src.format == AV_PIX_FMT_VAAPI {
                    let dst = &*self.download;
                    if dst.width != src.width || dst.height != src.height {
                        av_frame_unref(self.download)
                    }
                    if av_hwframe_transfer_data(self.download, self.frame, 0) < 0 {
                        return Err("Transfer VAAPI gagal. Pilih CPU.".into());
                    }
                    &*self.download
                } else {
                    src
                };
                let (w, h) = (f.width as u32, f.height as u32);
                let format = match f.format {
                    AV_PIX_FMT_NV12 => PixelFormatEnum::NV12,
                    AV_PIX_FMT_YUV420P => PixelFormatEnum::IYUV,
                    _ => return Err("Format warna tidak didukung".into()),
                };
                if texture.as_ref().is_none_or(|t| {
                    let q = t.query();
                    (q.width, q.height, q.format) != (w, h, format)
                }) {
                    let mut t = creator
                        .create_texture_streaming(format, w, h)
                        .map_err(|e| e.to_string())?;
                    t.set_scale_mode(ScaleMode::Linear);
                    *texture = Some(t);
                }
                let t = texture.as_ref().unwrap();
                // SDL consumes the decoded planes synchronously with their native strides.
                let p = f.data;
                let l = f.linesize;
                let rc = if format == PixelFormatEnum::NV12 {
                    sys::SDL_UpdateNVTexture(t.raw(), null(), p[0], l[0], p[1], l[1])
                } else {
                    sys::SDL_UpdateYUVTexture(t.raw(), null(), p[0], l[0], p[1], l[1], p[2], l[2])
                };
                if rc < 0 {
                    return Err(sdl2::get_error());
                }
                canvas.clear();
                canvas.copy(t, None, fit(w, h))?;
                canvas.present();
                n += 1;
            }
        }
    }
}

fn fit(w: u32, h: u32) -> Rect {
    let scale = (1280.0 / w as f64).min(720.0 / h as f64);
    let (x, y) = (
        (w as f64 * scale).round() as u32,
        (h as f64 * scale).round() as u32,
    );
    Rect::new(((1280 - x) / 2) as i32, ((720 - y) / 2) as i32, x, y)
}
#[test]
fn aspect_ratio() {
    assert_eq!(fit(1280, 576), Rect::new(0, 72, 1280, 576));
    assert_eq!(fit(576, 1280), Rect::new(478, 0, 324, 720));
    assert_eq!(fit(1280, 720), Rect::new(0, 0, 1280, 720));
}
