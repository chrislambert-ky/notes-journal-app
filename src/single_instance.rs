use sha2::{Digest, Sha256};
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE,
    INFINITE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, MessageBoxW, ASFW_ANY, MB_ICONERROR, MB_OK,
};

pub enum Instance {
    Primary(InstanceGuard),
    Reopened,
}

pub struct InstanceGuard {
    mutex: usize,
    event: usize,
    stopping: Arc<AtomicBool>,
    listener: Option<JoinHandle<()>>,
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

pub fn acquire(folder: &Path) -> io::Result<Instance> {
    let canonical = std::fs::canonicalize(folder)?;
    let identity = canonical.to_string_lossy().to_lowercase();
    let hash = format!("{:x}", Sha256::digest(identity.as_bytes()));
    let mutex_name = wide(&format!("Local\\NotesJournal-{hash}-mutex"));
    let event_name = wide(&format!("Local\\NotesJournal-{hash}-reopen"));

    let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, mutex_name.as_ptr()) };
    if mutex.is_null() {
        return Err(io::Error::last_os_error());
    }
    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if already_exists {
        unsafe { CloseHandle(mutex) };
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let event = unsafe { OpenEventW(EVENT_MODIFY_STATE, 0, event_name.as_ptr()) };
            if !event.is_null() {
                if unsafe { AllowSetForegroundWindow(ASFW_ANY) } == 0 {
                    eprintln!(
                        "Could not grant foreground permission to Notes Journal: {}",
                        io::Error::last_os_error()
                    );
                }
                let result = unsafe { SetEvent(event) };
                let error = if result == 0 {
                    Some(io::Error::last_os_error())
                } else {
                    None
                };
                unsafe { CloseHandle(event) };
                return match error {
                    Some(error) => Err(error),
                    None => Ok(Instance::Reopened),
                };
            }
            let error = io::Error::last_os_error();
            if error.kind() != io::ErrorKind::NotFound || Instant::now() >= deadline {
                return Err(io::Error::new(
                    error.kind(),
                    format!("Could not contact the running Notes Journal instance: {error}"),
                ));
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, event_name.as_ptr()) };
    if event.is_null() {
        let error = io::Error::last_os_error();
        unsafe { CloseHandle(mutex) };
        return Err(error);
    }
    Ok(Instance::Primary(InstanceGuard {
        mutex: mutex as usize,
        event: event as usize,
        stopping: Arc::new(AtomicBool::new(false)),
        listener: None,
    }))
}

impl InstanceGuard {
    pub fn listen(&mut self, reopen: impl Fn() + Send + 'static) -> io::Result<()> {
        let event = self.event;
        let stopping = self.stopping.clone();
        self.listener = Some(
            thread::Builder::new()
                .name("notes-journal-reopen".into())
                .spawn(move || loop {
                    let result = unsafe { WaitForSingleObject(event as _, INFINITE) };
                    if result != WAIT_OBJECT_0 {
                        eprintln!(
                            "Could not wait for another Notes Journal launch: {}",
                            io::Error::last_os_error()
                        );
                        break;
                    }
                    if stopping.load(Ordering::Acquire) {
                        break;
                    }
                    reopen();
                })?,
        );
        Ok(())
    }
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        self.stopping.store(true, Ordering::Release);
        if self.listener.is_some() && unsafe { SetEvent(self.event as _) } == 0 {
            eprintln!(
                "Could not stop the Notes Journal instance listener: {}",
                io::Error::last_os_error()
            );
        } else if let Some(listener) = self.listener.take() {
            if listener.join().is_err() {
                eprintln!("The Notes Journal instance listener stopped unexpectedly.");
            }
        }
        unsafe {
            CloseHandle(self.event as _);
            CloseHandle(self.mutex as _);
        }
    }
}

pub fn show_startup_error(error: &dyn std::fmt::Display) {
    let message = wide(&format!("Could not start Notes Journal safely: {error}"));
    let title = wide("Notes Journal");
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            message.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn same_folder_reopens_primary_and_other_folders_remain_independent() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        let Instance::Primary(mut primary) = acquire(first.path()).unwrap() else {
            panic!("first instance was not primary");
        };
        let (sender, receiver) = mpsc::channel();
        primary.listen(move || sender.send(()).unwrap()).unwrap();

        assert!(matches!(acquire(first.path()).unwrap(), Instance::Reopened));
        receiver.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(matches!(
            acquire(second.path()).unwrap(),
            Instance::Primary(_)
        ));

        drop(primary);
        assert!(matches!(
            acquire(first.path()).unwrap(),
            Instance::Primary(_)
        ));
    }

    #[test]
    fn reopen_request_before_listener_starts_is_delivered() {
        let directory = tempfile::tempdir().unwrap();
        let Instance::Primary(mut primary) = acquire(directory.path()).unwrap() else {
            panic!("first instance was not primary");
        };
        assert!(matches!(
            acquire(directory.path()).unwrap(),
            Instance::Reopened
        ));
        let (sender, receiver) = mpsc::channel();
        primary.listen(move || sender.send(()).unwrap()).unwrap();
        receiver.recv_timeout(Duration::from_secs(2)).unwrap();
    }
}
