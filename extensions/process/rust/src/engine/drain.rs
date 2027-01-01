//! Reading a program's output while it runs, and writing its input.

use std::io::{Read, Write};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use super::outcome::Capture;

/// A capture a reader thread fills and the watcher reads.
pub type Shared = Arc<Mutex<Capture>>;

/// Reads `stream` to its end on a thread of its own, keeping the first
/// `bound` bytes and counting the rest, so the writer never stalls.
pub fn drain(mut stream: impl Read + Send + 'static, bound: usize) -> (Shared, JoinHandle<()>) {
    let shared = Shared::default();
    let filled = shared.clone();
    let reader = std::thread::spawn(move || {
        let mut piece = vec![0; 64 * 1024];
        while let Ok(n) = stream.read(&mut piece) {
            if n == 0 {
                break;
            }
            keep(&filled, &piece[..n], bound);
        }
    });
    (shared, reader)
}

/// Adds a piece to a capture, keeping no more than `bound` bytes.
fn keep(shared: &Shared, piece: &[u8], bound: usize) {
    let mut capture = shared.lock().unwrap_or_else(PoisonError::into_inner);
    let room = bound.saturating_sub(capture.bytes.len());
    let kept = piece.len().min(room);
    capture.bytes.extend_from_slice(&piece[..kept]);
    capture.total += piece.len() as u64;
}

/// What a capture holds now.
pub fn snapshot(shared: &Shared) -> Capture {
    shared
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Writes `input`, bytes as they are, to the program's standard input on a thread of its
/// own and closes it. A program that stops reading ends the write.
pub fn feed(mut stream: impl Write + Send + 'static, input: Vec<u8>) -> JoinHandle<()> {
    std::thread::spawn(move || {
        let _ = stream.write_all(&input);
    })
}
