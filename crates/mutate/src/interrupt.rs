//! Ctrl-C and a request to terminate, turned into a fact the run looks at.
//!
//! By default either would end this process at once and leave the mutant in the file. The command
//! under test is a process of its own and still ends as it normally would.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use signal_hook::consts::{SIGINT, SIGTERM};

/// The signals after which the file is put back.
const WATCHED: [i32; 2] = [SIGINT, SIGTERM];

pub(crate) struct Interrupt(Arc<AtomicUsize>);

impl Interrupt {
    /// Watches from now until this process ends. Where the system refuses, the signals keep their
    /// usual effect, and `mutate restore` is the way back.
    pub(crate) fn watch() -> Self {
        let received = Arc::new(AtomicUsize::new(0));
        for signal in WATCHED {
            let _ = signal_hook::flag::register_usize(
                signal,
                Arc::clone(&received),
                signal.unsigned_abs() as usize,
            );
        }
        Interrupt(received)
    }

    pub(crate) fn received(&self) -> bool {
        self.0.load(Ordering::SeqCst) != 0
    }

    /// Ends this process as the signal would have, if one came. A shell runs the next step of a
    /// loop after a program that exits by itself on Ctrl-C, whatever its exit code, and stops after
    /// one that the signal ended.
    pub(crate) fn end_if_received(&self) {
        let received = self.0.load(Ordering::SeqCst);
        let Some(signal) = WATCHED
            .into_iter()
            .find(|signal| signal.unsigned_abs() as usize == received)
        else {
            return;
        };
        if cfg!(windows) {
            // The code Windows gives a program that Ctrl-C ended, STATUS_CONTROL_C_EXIT.
            std::process::exit(0xC000_013A_u32 as i32);
        }
        let _ = signal_hook::low_level::emulate_default_handler(signal);
        std::process::exit(1);
    }
}
