// A local, disposable ADB stand-in for the ignored X11 integration test.
use std::{env, io::Write, net::TcpListener, thread, time::Duration};
fn main() {
    let args: Vec<_> = env::args().collect();
    if args[1] == "devices" {
        println!("List of devices attached\nTEST device usb:1 model:Test");
        return;
    }
    assert_eq!(args[2], "TEST");
    match args[3].as_str() {
        "push" => assert!(std::fs::metadata(&args[4]).unwrap().len() > 100000),
        "forward" if args[4] == "tcp:0" => println!("{}", env::var("TEST_PORT").unwrap()),
        "forward" => assert_eq!(args[4], "--remove"),
        "shell" => {
            for arg in [
                "5.2",
                "send_stream_meta=false",
                "send_frame_meta=true",
                "video_codec_options=repeat-previous-frame-after:long=500000",
                "audio_codec=raw",
                "send_dummy_byte=true",
                "control=false",
                "max_fps=30",
            ] {
                assert!(args.iter().any(|s| s == arg));
            }
            let l =
                TcpListener::bind(format!("127.0.0.1:{}", env::var("TEST_PORT").unwrap())).unwrap();
            let (mut v, _) = l.accept().unwrap();
            v.write_all(&[0]).unwrap();
            let (mut a, _) = l.accept().unwrap();
            thread::spawn(move || {
                while a
                    .write_all(&[0; 8])
                    .and_then(|_| a.write_all(&1920u32.to_be_bytes()))
                    .and_then(|_| a.write_all(&[0x20; 1920]))
                    .is_ok()
                {
                    thread::sleep(Duration::from_millis(10))
                }
            });
            let data = std::fs::read(env::var("TEST_VIDEO").unwrap()).unwrap();
            let mut offsets: Vec<_> = data
                .windows(5)
                .enumerate()
                .filter_map(|(i, w)| (w == [0, 0, 0, 1, 9]).then_some(i))
                .collect();
            assert_eq!(offsets.first(), Some(&0));
            offsets.push(data.len());
            for (i, range) in offsets.windows(2).cycle().enumerate() {
                let frame = &data[range[0]..range[1]];
                if v.write_all(&(i as u64 * 33333).to_be_bytes())
                    .and_then(|_| v.write_all(&(frame.len() as u32).to_be_bytes()))
                    .and_then(|_| v.write_all(frame))
                    .is_err()
                {
                    return;
                }
                thread::sleep(Duration::from_millis(33));
            }
        }
        _ => panic!(),
    }
}
