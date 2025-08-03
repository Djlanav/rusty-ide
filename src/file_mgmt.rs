use crossbeam::channel::{self, Receiver, Sender};

pub struct FileChannel {
    sender: Sender<String>,
    receiver: Receiver<String>,
}

impl FileChannel {
    pub fn new() -> Self {
        let (sender, receiver) = channel::unbounded();
        Self {
            sender,
            receiver,
        }
    }

    pub fn sender(&self) -> Sender<String> {
        return self.sender.clone();
    }

    pub fn receiver(&self) -> Receiver<String> {
        return self.receiver.clone();
    }
}

impl Default for FileChannel {
    fn default() -> Self {
        let (sender, receiver) = channel::unbounded();
        Self {
            sender,
            receiver,
        }
    }
}