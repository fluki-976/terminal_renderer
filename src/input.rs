mod reader;
use reader::Reader;
mod decoder;
use decoder::Decoder; // private use
pub(crate) use decoder::Key; // exposed for other modules

use std::{sync::mpsc::{self, Receiver, Sender}, time::Duration};



/*
Input
  reader:  Reader       // owns the listen thread
  rx:      Receiver<Vec<u8>> // packets from the reader thread
  decoder: Decoder      // holds partial bytes between reads
*/



///
// static input_enabled: bool = false;

pub(crate) struct Input {

    reader: Reader,
    from_reader: Receiver<Vec<u8>>,
    decoder: Decoder,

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
            from_reader: from_reader,
            decoder: Decoder::new(),
        }
    }

    pub(crate) fn read_keys(&mut self) -> Vec<decoder::Key>{
        let stream = match self.from_reader.recv_timeout(Duration::from_millis(25)) {
            Ok(bytes) => bytes,
            Err(_) => { Vec::new() },
        };
        self.decoder.feed(&stream)
    }
}

impl Default for Input {
    fn default() -> Self {
        Input::new()
    }
}



#[cfg(test)]
mod tests {
    use super::*;

}
