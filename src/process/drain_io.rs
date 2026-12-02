//! Stream reads that can be woken when their `Drain` is dropped.

use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// A stream `Drain` knows how to read, with the platform handle it needs for a shutdown-aware
/// read where one exists.
pub(crate) trait DrainRead: Read {
    fn interruptible(&self) -> bool {
        false
    }

    #[cfg(unix)]
    fn make_nonblocking(&self) -> bool {
        false
    }

    #[cfg(unix)]
    fn poll_readiness(&self, _wake: &unix::Waiter) -> Option<rustix::io::Result<unix::Readiness>> {
        None
    }
}

fn append(kept: &Mutex<Vec<u8>>, bytes: &[u8], cap: usize) -> bool {
    let Ok(mut kept) = kept.lock() else {
        return false;
    };
    kept.extend_from_slice(bytes);
    if kept.len() > cap.saturating_mul(2) {
        let extra = kept.len() - cap;
        kept.drain(..extra);
    }
    true
}

/// Reads `stream` to its end, or until `stop` when the stream has no interruptible handle.
pub(super) fn drain<R: DrainRead>(
    mut stream: R,
    wake: Option<platform::Waiter>,
    stop: Arc<AtomicBool>,
    kept: Arc<Mutex<Vec<u8>>>,
    cap: usize,
) {
    if let Some(wake) = wake
        && platform::drain(&mut stream, wake, &stop, &kept, cap)
    {
        return;
    }
    let mut buf = [0u8; 8192];
    loop {
        let n = match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        if stop.load(Ordering::Relaxed) || !append(&kept, &buf[..n], cap) {
            break;
        }
    }
}

#[cfg(unix)]
use unix as platform;

pub(super) use platform::{Stopper, channel};

#[cfg(unix)]
pub(crate) mod unix {
    use super::{DrainRead, append};
    use rustix::event::{PollFd, PollFlags, poll};
    use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
    use rustix::io::Errno;
    use std::io::{PipeReader, PipeWriter, Write};
    use std::os::fd::AsFd;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};

    pub(crate) enum Readiness {
        Stream,
        Stop,
    }

    pub(crate) struct Stopper {
        writer: PipeWriter,
    }

    impl Stopper {
        pub(crate) fn signal(&mut self) {
            let _ = self.writer.write_all(&[1]);
        }
    }

    pub(crate) type Waiter = PipeReader;

    fn nonblocking<Fd: AsFd>(fd: Fd) -> bool {
        let Ok(flags) = fcntl_getfl(&fd) else {
            return false;
        };
        fcntl_setfl(fd, flags | OFlags::NONBLOCK).is_ok()
    }

    pub(crate) fn channel() -> Option<(Stopper, Waiter)> {
        let (reader, writer) = std::io::pipe().ok()?;
        if !nonblocking(&reader) || !nonblocking(&writer) {
            return None;
        }
        Some((Stopper { writer }, reader))
    }

    fn poll_readiness<S: AsFd>(stream: &S, wake: &Waiter) -> rustix::io::Result<Readiness> {
        loop {
            let mut fds = [
                PollFd::new(stream, PollFlags::IN),
                PollFd::new(wake, PollFlags::IN),
            ];
            match poll(&mut fds, None) {
                Ok(_) => {
                    if !fds[1].revents().is_empty() {
                        return Ok(Readiness::Stop);
                    }
                    return Ok(Readiness::Stream);
                }
                Err(Errno::INTR) => continue,
                Err(e) => return Err(e),
            }
        }
    }

    pub(super) fn drain<R: DrainRead>(
        stream: &mut R,
        wake: Waiter,
        stop: &AtomicBool,
        kept: &Mutex<Vec<u8>>,
        cap: usize,
    ) -> bool {
        if !stream.make_nonblocking() {
            return false;
        }
        let mut buf = [0u8; 8192];
        loop {
            if stop.load(Ordering::Relaxed) {
                return true;
            }
            match stream.poll_readiness(&wake) {
                Some(Ok(Readiness::Stream)) => {}
                Some(Ok(Readiness::Stop)) => return true,
                Some(Err(Errno::AGAIN | Errno::INTR)) => {
                    // Temporary resource exhaustion is not end of stream. The short sleep keeps
                    // shutdown stop-aware because the top of this loop checks the flag next.
                    std::thread::sleep(std::time::Duration::from_millis(1));
                    continue;
                }
                Some(Err(_)) => return true,
                None => return false,
            }
            let n = match stream.read(&mut buf) {
                Ok(0) => return true,
                Ok(n) => n,
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::Interrupted | std::io::ErrorKind::WouldBlock
                    ) =>
                {
                    continue;
                }
                Err(_) => return true,
            };
            if stop.load(Ordering::Relaxed) || !append(kept, &buf[..n], cap) {
                return true;
            }
        }
    }

    pub(super) fn impl_nonblocking<S: AsFd>(stream: &S) -> bool {
        nonblocking(stream)
    }

    pub(super) fn impl_poll_readiness<S: AsFd>(
        stream: &S,
        wake: &Waiter,
    ) -> rustix::io::Result<Readiness> {
        poll_readiness(stream, wake)
    }
}

#[cfg(unix)]
macro_rules! interruptible_child_stream {
    ($ty:ty) => {
        impl DrainRead for $ty {
            fn interruptible(&self) -> bool {
                true
            }

            fn make_nonblocking(&self) -> bool {
                unix::impl_nonblocking(self)
            }

            fn poll_readiness(
                &self,
                wake: &unix::Waiter,
            ) -> Option<rustix::io::Result<unix::Readiness>> {
                Some(unix::impl_poll_readiness(self, wake))
            }
        }
    };
}

#[cfg(unix)]
interruptible_child_stream!(std::process::ChildStdout);
#[cfg(unix)]
interruptible_child_stream!(std::process::ChildStderr);

#[cfg(unix)]
impl DrainRead for std::io::PipeReader {
    fn interruptible(&self) -> bool {
        true
    }

    fn make_nonblocking(&self) -> bool {
        unix::impl_nonblocking(self)
    }

    fn poll_readiness(&self, wake: &unix::Waiter) -> Option<rustix::io::Result<unix::Readiness>> {
        Some(unix::impl_poll_readiness(self, wake))
    }
}

#[cfg(not(unix))]
mod platform {
    use super::DrainRead;
    use std::sync::Mutex;
    use std::sync::atomic::AtomicBool;

    pub(crate) enum Stopper {}

    impl Stopper {
        pub(crate) fn signal(&mut self) {
            match *self {}
        }
    }

    pub(crate) enum Waiter {}

    pub(crate) fn channel() -> Option<(Stopper, Waiter)> {
        None
    }

    pub(super) fn drain<R: DrainRead>(
        _stream: &mut R,
        wake: Waiter,
        _stop: &AtomicBool,
        _kept: &Mutex<Vec<u8>>,
        _cap: usize,
    ) -> bool {
        match wake {}
    }
}

#[cfg(not(unix))]
impl DrainRead for std::process::ChildStdout {}
#[cfg(not(unix))]
impl DrainRead for std::process::ChildStderr {}
#[cfg(not(unix))]
impl DrainRead for std::io::PipeReader {}
