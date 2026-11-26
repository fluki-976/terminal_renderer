use std::io::Read;
use std::sync::mpsc::RecvTimeoutError::Disconnected;
use std::sync::mpsc::{self, Receiver, RecvError, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const LISTEN_BUFFER_LEN: usize = 64;

pub(crate) struct Reader {
    /// Holds listen thread alive until dropped
    handle: JoinHandle<()>,
    /// Drop terminates handle thread
    to_thread: Sender<u8>,
}

impl Reader {
    /// input: expected STDIN which implements traits, but also allows testing using FILE type
    pub(crate) fn new(input: impl Read + Send + 'static, to_decoder: Sender<Vec<u8>>) -> Self {
        let (tx, rx) = channel();
        let handle = thread::spawn(move || {
            listen(input, to_decoder, rx);
        });

        Self { handle: handle, to_thread: tx }
    }
}

//impl Drop for Reader {
//    fn drop(&mut self) { 
//    }
//}

pub(crate) fn listen(mut input: impl Read, to_decoder: Sender<Vec<u8>>, keep_alive: Receiver<u8>) {
    let mut buffer = [0u8; LISTEN_BUFFER_LEN];
    loop {
        match input.read(&mut buffer) {
            Ok(0) => break,
            Err(_) => break,
            Ok(n) => {
                match keep_alive.recv_timeout(Duration::from_millis(50)) {
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Ok(_) | Err(_) => {},
                }

                let packet = buffer[0..n].to_vec();
                if to_decoder.send(packet).is_err() {
                    break; // Nothing listening
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::{self, Cursor, Write, pipe};
    use std::os::fd::FromRawFd;
    use std::ptr::{null, null_mut};
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
    use std::time::{Duration, Instant};

    /// Opens a pseudo-terminal pair as files (master, slave)
    /// Both of the pair must remain in scope else pty hangs
    fn open_pty_file_pair() -> (File, File) {
        let (mut master, mut slave) = (0, 0);
        let rc = unsafe { libc::openpty(&mut master, &mut slave, null_mut(), null(), null()) };
        assert_eq!(rc, 0, "openpty failed");
        unsafe { (File::from_raw_fd(master), File::from_raw_fd(slave)) }
    }

    /// Fails the test if the reader thread has not exited within 1 s
    fn wait_for_exit(handle: JoinHandle<()>) {
        let deadline = Instant::now() + Duration::from_secs(1);
        while !handle.is_finished() {
            assert!(Instant::now() < deadline, "reader thread never exited");
            thread::sleep(Duration::from_millis(1));
        }
        handle.join().unwrap(); // Fails if the thread panicked
    }

    /// Input whose every read fails
    struct FailingRead;

    impl Read for FailingRead {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("read failed"))
        }
    }

    /// Input whose first read is interrupted by a signal (EINTR)
    struct InterruptedOnce {
        interrupted: bool,
        data: &'static [u8],
    }

    impl Read for InterruptedOnce {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if !self.interrupted {
                self.interrupted = true;
                return Err(io::ErrorKind::Interrupted.into());
            }
            self.data.read(buf)
        }
    }

    #[test]
    fn reader_retries_read_interrupted_by_signal() {
        let (to_decoder, from_input): (Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        let input = InterruptedOnce { interrupted: false, data: b"abc" };
        let _reader = Reader::new(input, to_decoder);

        assert_eq!(from_input.recv_timeout(Duration::from_secs(1)), Ok(b"abc".to_vec()));
    }

    #[test]
    fn dropping_reader_stops_reading_input() {
        let (to_decoder, from_input): (Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        let (pipe_reader, mut pipe_writer) = pipe().unwrap();
        let reader = Reader::new(pipe_reader, to_decoder);

        drop(reader);
        let _ = pipe_writer.write_all(b"abc"); // Errors once the input is released
        assert_eq!(
            from_input.recv_timeout(Duration::from_secs(1)),
            Err(RecvTimeoutError::Disconnected)
        );
    }

    #[test]
    #[ignore = "pty in ICANON mode requiring 'new line' to pass data"]
    fn open_pty_file_pair_passes_full_lines() {
        let typed = b"test\n";
        let mut read = [0u8; LISTEN_BUFFER_LEN];

        let (mut master, mut slave) = open_pty_file_pair();
        master.write_all(typed).unwrap();

        let nbytes = slave.read(&mut read).unwrap();
        assert_eq!(&read[..nbytes], typed);
    }

    #[test]
    fn reader_forwards_bytes_untill_input_ends() {
        let (to_decoder, from_input): (Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        let typed = b"abc";
        /* [..] converts to slice with 'read' trait */
        let reader = Reader::new(&typed[..], to_decoder);
        assert_eq!(
            from_input.recv_timeout(Duration::from_secs(1)).unwrap(),
            typed
        );
        wait_for_exit(reader.handle);
    }

    #[test]
    fn reader_forwards_each_write_as_it_arrives() {
        let (to_decoder, from_input): (Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        let typed_a = b"abc";
        let typed_b = b"xyz";

        /* Pipe stays open while the writer lives, unlike a slice */
        let (pipe_reader, mut pipe_writer) = pipe().unwrap();
        let _reader = Reader::new(pipe_reader, to_decoder);

        pipe_writer.write_all(typed_a).unwrap();
        assert_eq!(
            from_input.recv_timeout(Duration::from_secs(1)).unwrap(),
            typed_a
        );

        pipe_writer.write_all(typed_b).unwrap();
        assert_eq!(
            from_input.recv_timeout(Duration::from_secs(1)).unwrap(),
            typed_b
        );
    }

    #[test]
    fn reader_thread_exits_when_input_closes() {
        let (to_decoder, _from_input): (Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        let (pipe_reader, pipe_writer) = pipe().unwrap();
        let reader = Reader::new(pipe_reader, to_decoder);

        drop(pipe_writer); // EOF: read returns Ok(0)
        wait_for_exit(reader.handle);
    }

    #[test]
    fn reader_thread_exits_on_read_error() {
        let (to_decoder, _from_input): (Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        let reader = Reader::new(FailingRead, to_decoder);
        wait_for_exit(reader.handle);
    }

    #[test]
    fn reader_thread_exits_when_receiver_dropped() {
        let (to_decoder, from_input): (Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        let (pipe_reader, mut pipe_writer) = pipe().unwrap();
        let reader = Reader::new(pipe_reader, to_decoder);

        drop(from_input);
        pipe_writer.write_all(b"abc").unwrap(); // Wakes read so the failed send is seen
        wait_for_exit(reader.handle); // Writer still open, so exit is not EOF
    }

    #[test]
    fn reader_forwards_input_longer_than_buffer() {
        let (to_decoder, from_input): (Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        let typed: Vec<u8> = (0..100).collect();
        let _reader = Reader::new(Cursor::new(typed.clone()), to_decoder);

        let mut received = Vec::new();
        while let Ok(packet) = from_input.recv_timeout(Duration::from_secs(1)) {
            received.extend(packet);
        }
        assert_eq!(received, typed);
    }

    /// Possible Hang when .read is waiting with no data
    /// Not great test but functions for now, prefer
    /// behaviour test through the Reader::new implementation
    #[test]
    fn listen_forwards_bytes_until_input_ends() {
        let (_tx, rx): (Sender<u8>, Receiver<u8>) = mpsc::channel();
        let (to_decoder, from_input): (Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        let typed = b"abc";
        /* [..] converts to slice with 'read' trait */
        listen(&typed[..], to_decoder, rx);
        assert_eq!(
            from_input.recv_timeout(Duration::from_secs(1)).unwrap(),
            typed
        );
    }
}
