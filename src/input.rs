mod reader;
use reader::Reader;
mod decoder;
use decoder::Decoder;

use std::sync::mpsc::{self, Sender, Receiver};


/*
Input
  reader:  Reader       // owns the listen thread
  rx:      Receiver<Vec<u8>> // packets from the reader thread
  decoder: Decoder      // holds partial bytes between reads
  editor:  LineEditor   // buffer, cursor, ready lines, history
*/



///
// static input_enabled: bool = false;

pub(crate) struct Input {

    reader: Reader,
    /*
     * active line buffer
     * active cursor position
     * ready line buffer 
     * line history
     */ 

}

impl Input {
    // New Input, enable input_enabled, only 1 input enabled per program
    pub(crate) fn new() -> Self {
        let (to_decoder, from_reader): (Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        
        Input { 
            reader: Reader::new(std::io::stdin(), to_decoder),
        }


    }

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

}
