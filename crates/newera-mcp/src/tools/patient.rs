//! Reading a file the user named, without holding everything else up.
//!
//! On macOS, the first read of a file in iCloud Drive, Desktop, Documents or
//! Downloads waits for the person to answer a system prompt. A tool that
//! read such a file while it held the project locked kept every other tool,
//! and the window, waiting with it: one `edit_background` left the server
//! silent for half an hour, with no hint that a prompt was on the screen.
//! Files are read here before the project is locked, and a read that takes
//! longer than [`WAIT`] answers that it is waiting and why, instead of
//! timing out the client. The read goes on behind it, so calling again once
//! the prompt is answered finds the file.

use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

/// How long a tool waits for a file before saying it is still waiting.
#[cfg(not(target_arch = "wasm32"))]
const WAIT: Duration = Duration::from_secs(10);

/// `read(path)`, or after [`WAIT`] an answer that it is still waiting.
// The browser build reads inline and only borrows `path`.
#[cfg_attr(target_arch = "wasm32", allow(clippy::needless_pass_by_value))]
pub(super) fn read_file<T: Send + 'static>(
    path: PathBuf,
    read: impl FnOnce(&Path) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    #[cfg(target_arch = "wasm32")]
    {
        read(&path)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        read_within(path, WAIT, read)
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_within<T: Send + 'static>(
    path: PathBuf,
    wait: Duration,
    read: impl FnOnce(&Path) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let shown = path.clone();
    std::thread::Builder::new()
        .name("file read".into())
        .spawn(move || {
            let _ = tx.send(read(&path));
        })
        .map_err(|e| format!("cannot read {}: {e}", shown.display()))?;
    match rx.recv_timeout(wait) {
        Ok(result) => result,
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Err(still_waiting(&shown, wait)),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            Err(format!("cannot read {}: the read stopped", shown.display()))
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// What a read that has not finished says: nothing was changed, the likely
/// reason, and what to do.
fn still_waiting(path: &Path, wait: Duration) -> String {
    let text = path.to_string_lossy();
    let cloud = text.contains("Library/Mobile Documents") || text.contains("Library/CloudStorage");
    let why = if cloud {
        "it is in iCloud Drive or another cloud folder: macOS is asking, in a prompt on the \
         screen, whether the editor may read it, or it is still downloading"
    } else {
        "the system may be asking for permission to read it (macOS asks once for Desktop, \
         Documents, Downloads and iCloud Drive), or the disk is slow"
    };
    format!(
        "reading {} is still waiting after {} s, so nothing was changed: {why}. Once it is \
         answered, call again; the other tools keep working meanwhile.",
        path.display(),
        wait.as_secs()
    )
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn a_read_that_waits_says_so_and_why() {
        let slow = |_: &Path| {
            std::thread::sleep(Duration::from_millis(300));
            Ok(())
        };
        let icloud =
            PathBuf::from("/Users/a/Library/Mobile Documents/com~apple~CloudDocs/planta.png");
        let err = read_within(icloud, Duration::from_millis(20), slow).unwrap_err();
        assert!(err.contains("still waiting"), "{err}");
        assert!(err.contains("nothing was changed"), "{err}");
        assert!(err.contains("iCloud"), "{err}");
        let err = read_within(
            PathBuf::from("/tmp/planta.png"),
            Duration::from_millis(20),
            slow,
        )
        .unwrap_err();
        assert!(err.contains("permission"), "{err}");
    }

    #[test]
    fn a_quick_read_answers_as_it_is() {
        assert_eq!(read_within(PathBuf::from("x"), WAIT, |_| Ok(7)), Ok(7));
        assert_eq!(
            read_within(PathBuf::from("x"), WAIT, |_| Err::<(), _>("no".into())),
            Err("no".into())
        );
    }
}
