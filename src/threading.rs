use std::{error::Error, thread::{self, JoinHandle}};

pub fn spawn_named_thread<F>(name: &str, code: F) -> Result<JoinHandle<()>, Box<dyn Error>>
where 
    F: FnOnce() -> (),
    F: Send + 'static
{
    let handle = thread::Builder::new().name(name.to_string()).spawn(code)?;
    return Ok(handle);
}

pub fn side_panel_thread() {

}