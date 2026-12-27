use std::{
    io::{self, Read},
    sync::mpsc::{sync_channel, Receiver},
    thread,
};
const LIMIT: usize = 8 * 1024 * 1024;
const CONFIG: u64 = 1 << 62;
fn packet(input: &mut impl Read, buf: &mut Vec<u8>, limit: usize) -> io::Result<bool> {
    let mut header = [0; 12];
    input.read_exact(&mut header)?;
    let flags = u64::from_be_bytes(header[..8].try_into().unwrap());
    let len = u32::from_be_bytes(header[8..].try_into().unwrap()) as usize;
    let start = buf.len();
    if len == 0 || len > limit - start {
        return Err(io::ErrorKind::InvalidData.into());
    }
    buf.resize(start + len, 0);
    input.read_exact(&mut buf[start..])?;
    Ok(flags & CONFIG != 0)
}
// The 5.2 protocol sends SPS/PPS separately, immediately before the key frame.
pub fn video(mut input: impl Read + Send + 'static) -> Receiver<Vec<u8>> {
    let (tx, rx) = sync_channel(1);
    thread::spawn(move || {
        let mut buf = Vec::new();
        while let Ok(config) = packet(&mut input, &mut buf, LIMIT) {
            if !config && tx.send(std::mem::take(&mut buf)).is_err() {
                break;
            }
        }
    });
    rx
}
pub fn audio(
    mut input: impl Read + Send + 'static,
    mut sink: Option<impl io::Write + Send + 'static>,
    flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    use std::sync::atomic::Ordering::Relaxed;
    thread::spawn(move || {
        let mut buf = Vec::with_capacity(8192);
        while packet(&mut input, &mut buf, 256 * 1024).is_ok() {
            if let Some(out) = sink.as_mut() {
                if out.write_all(&buf).is_err() {
                    sink = None
                }
            }
            flag.store(sink.is_some(), Relaxed);
            buf.clear();
        }
        flag.store(false, Relaxed);
    });
}
// Demo x264 inserts an access unit delimiter before each picture.
pub fn demo(mut input: impl Read + Send + 'static) -> Receiver<Vec<u8>> {
    let (tx, rx) = sync_channel(1);
    thread::spawn(move || {
        let mut pending = Vec::new();
        let mut chunk = [0; 16384];
        while let Ok(n) = input.read(&mut chunk) {
            if n == 0 || pending.len() > LIMIT {
                break;
            }
            let mut start = pending.len().saturating_sub(4).max(1);
            pending.extend_from_slice(&chunk[..n]);
            while let Some(i) = pending[start..]
                .windows(5)
                .position(|w| w == [0, 0, 0, 1, 9])
            {
                let next = pending.split_off(start + i);
                if tx.send(pending).is_err() {
                    return;
                }
                pending = next;
                start = 1;
            }
        }
    });
    rx
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn join_config() {
        let mut input = Vec::new();
        for flag in [CONFIG, 1 << 61, 0u64] {
            input.extend(flag.to_be_bytes());
            input.extend(1u32.to_be_bytes());
            input.push(42);
        }
        let rx = video(io::Cursor::new(input));
        assert_eq!(rx.recv().unwrap(), [42, 42]);
        assert_eq!(rx.recv().unwrap(), [42]);
        assert!(rx.recv().is_err());
    }
    #[test]
    fn reject_oversize() {
        let mut buf = Vec::new();
        assert!(packet(&mut &[255; 12][..], &mut buf, LIMIT).is_err());
        assert!(buf.is_empty());
    }
}
