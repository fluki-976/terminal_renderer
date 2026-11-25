
mod no_echo;
mod reader;
pub(crate) use no_echo::NoEcho;

/*
Input
  reader:  Reader       // owns thread + Receiver<Vec<u8>>
  decoder: Decoder      // holds partial bytes between reads
  editor:  LineEditor   // buffer, cursor, ready lines, history
*/



///
// static input_enabled: bool = false;

pub(crate) struct Input {

    /*
     * active line buffer
     * active cursor position
     * ready line buffer 
     * line history
     */ 

}

impl Input {
    // New Input, enable input_enabled, only 1 input enabled per program

    // new thread for stdin poll
    
    // handle stdin value
    //  Arrows
    //  del,backspace
    //  etc...

    // get active line
    // scroll_line_history
}



// TODO: move to reader tests
#[cfg(test)]
mod tests {

    use super::*;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::ptr::{null, null_mut};

    /// Opens a pseudo-terminal pair as (master, slave)
    /// Both of the pair must remain in scope else pty hangs
    fn open_pty() -> (OwnedFd, OwnedFd) {
        let (mut master, mut slave) = (0, 0);
        let rc = unsafe { libc::openpty(&mut master, &mut slave, null_mut(), null(), null()) };
        assert_eq!(rc, 0, "openpty failed");
        unsafe { (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) }
    }

    #[test]
    fn input_buffers_stdin() {
        let (master, slave) = open_pty();
        // setup Input with fd
        // pass stdin to pseudo 
        // wait for async
        // read chars staged


        // Only as references to know how to write tests
        //let guard = NoEcho::enable(slave.as_raw_fd()).unwrap();
        // Keys typed while the program runs, left for the shell if not discarded
        //let typed = b"touch /tmp/leaked\n";
        //unsafe { libc::write(master.as_raw_fd(), typed.as_ptr().cast(), typed.len()) };
        //std::thread::sleep(std::time::Duration::from_millis(50)); // pty delivers async

    }

    #[test]
    fn input_stages_stdin_after_enter_key() {
    let (master, slave) = open_pty();
        // setup Input with fd
        // pass stdin with `new line' to pseudo 
        // wait for async
        // read chars staged


    }

}
