use std::sync::Arc;

use crossbeam::channel::{self, Receiver, Sender};
use log::*;

pub enum ThreadCommand {
    Start(Arc<str>),
    Stop(Arc<str>),
    Update(Arc<str>),
}

impl ThreadCommand {
    pub fn unwrap(self) -> Arc<str> {
        match self {
            Self::Start(id) => id.clone(),
            Self::Stop(id) => id.clone(),
            Self::Update(id) => id.clone(),
        }
    }
}

pub struct CommandChannel {
    sender: Sender<ThreadCommand>,
    receiver: Receiver<ThreadCommand>,
}

impl CommandChannel {
    pub fn new() -> Self {
        let (sender, receiver) = channel::unbounded();
        Self {
            sender,
            receiver
        }
    }

    pub fn issue(&self, cmd: ThreadCommand) {
        if let Err(e) = self.sender.send(cmd) {
            error!("Failed to send command to thread with error: {}", e);

            let id = e.0;
            error!("Target thread ID: {}", id.unwrap());
        }
    }

    pub fn sender(&self) -> Sender<ThreadCommand> {
        return self.sender.clone();
    }

    pub fn receiver(&self) -> Receiver<ThreadCommand> {
        return self.receiver.clone();
    }
}

impl Default for CommandChannel {
    fn default() -> Self {
        let (sender, receiver) = channel::unbounded();
        Self {
            sender,
            receiver
        }
    }
}