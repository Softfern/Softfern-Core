use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::{ConfigError, ConfigManager, ConfigSchema};

enum Command<T> {
    Save(T),
    Flush(mpsc::Sender<Result<(), ConfigError>>),
}

/// Writes configuration changes on a background thread after a quiet period.
///
/// Calling [`schedule`](Self::schedule) never touches the disk and never blocks
/// on I/O, so it is safe to call from an interactive event handler on every
/// slider movement or keystroke. The worker waits until no new value has
/// arrived for the configured delay, then writes only the most recent value.
/// Rapid changes therefore produce one atomic write instead of many.
///
/// The worker thread blocks on a channel while idle; it does not poll. Dropping
/// the saver writes any pending value and joins the thread, so no change is
/// lost on normal shutdown. Call [`flush`](Self::flush) to force a write
/// immediately, for example before a "Save and quit" action completes.
///
/// ```
/// use std::time::Duration;
/// use serde::{Deserialize, Serialize};
/// use softfern_config::{ConfigFormat, ConfigManager, ConfigSchema, DebouncedSaver};
///
/// #[derive(Clone, Default, Serialize, Deserialize)]
/// struct Settings {
///     zoom: f32,
/// }
///
/// impl ConfigSchema for Settings {}
///
/// # let directory = std::env::temp_dir().join("softfern-debounce-doc-example");
/// # std::fs::create_dir_all(&directory).unwrap();
/// # let format = if cfg!(feature = "json") {
/// #     ConfigFormat::Json
/// # } else {
/// #     ConfigFormat::Toml
/// # };
/// let manager = ConfigManager::new(
///     directory.join(format!("debounced.{}", format.extension())),
///     format,
///     Settings::default(),
/// );
/// let saver = DebouncedSaver::new(manager, Duration::from_millis(250)).unwrap();
///
/// for step in 0..10 {
///     saver.schedule(Settings { zoom: 1.0 + step as f32 / 10.0 });
/// }
/// saver.flush().unwrap();
/// ```
pub struct DebouncedSaver<T>
where
    T: Serialize + DeserializeOwned + Clone + ConfigSchema + Send + 'static,
{
    path: PathBuf,
    sender: Option<mpsc::Sender<Command<T>>>,
    worker: Option<JoinHandle<()>>,
    last_error: Arc<Mutex<Option<ConfigError>>>,
}

impl<T> DebouncedSaver<T>
where
    T: Serialize + DeserializeOwned + Clone + ConfigSchema + Send + 'static,
{
    /// Starts a background writer for `manager`.
    ///
    /// `delay` is the quiet period that must elapse after the last
    /// [`schedule`](Self::schedule) call before the value is written.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if the operating system refuses to start the
    /// worker thread.
    pub fn new(manager: ConfigManager<T>, delay: Duration) -> io::Result<Self> {
        let (sender, receiver) = mpsc::channel();
        let last_error = Arc::new(Mutex::new(None));
        let worker_errors = Arc::clone(&last_error);
        let path = manager.path().to_path_buf();

        let worker = thread::Builder::new()
            .name("softfern-config-writer".to_owned())
            .spawn(move || run_worker(&manager, delay, &receiver, &worker_errors))?;

        Ok(Self {
            path,
            sender: Some(sender),
            worker: Some(worker),
            last_error,
        })
    }

    /// Returns the path that will be written.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Queues `config` for writing after the quiet period.
    ///
    /// Replaces any value that has not been written yet. This method only
    /// sends a message to the worker and returns immediately.
    pub fn schedule(&self, config: T) {
        if let Some(sender) = &self.sender {
            // A failed send means the worker has already stopped, which only
            // happens during drop; there is nothing left to notify.
            let _ = sender.send(Command::Save(config));
        }
    }

    /// Writes the pending value now and waits for the result.
    ///
    /// # Errors
    ///
    /// Returns the validation or I/O error from the write, or an I/O error if
    /// the background worker is no longer running.
    pub fn flush(&self) -> Result<(), ConfigError> {
        let Some(sender) = &self.sender else {
            return Err(self.stopped_error());
        };
        let (reply, response) = mpsc::channel();
        if sender.send(Command::Flush(reply)).is_err() {
            return Err(self.stopped_error());
        }
        response
            .recv()
            .unwrap_or_else(|_| Err(self.stopped_error()))
    }

    /// Takes the most recent error from an automatic background write.
    ///
    /// Automatic writes happen without a caller waiting for them, so their
    /// failures are kept here and also reported through `tracing`.
    pub fn take_error(&self) -> Option<ConfigError> {
        self.last_error.lock().ok().and_then(|mut slot| slot.take())
    }

    fn stopped_error(&self) -> ConfigError {
        ConfigError::Write {
            path: self.path.clone(),
            source: io::Error::other("the background configuration writer has stopped"),
        }
    }
}

impl<T> Drop for DebouncedSaver<T>
where
    T: Serialize + DeserializeOwned + Clone + ConfigSchema + Send + 'static,
{
    fn drop(&mut self) {
        // Dropping the sender disconnects the channel; the worker then writes
        // any pending value and exits.
        self.sender.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn run_worker<T>(
    manager: &ConfigManager<T>,
    delay: Duration,
    receiver: &mpsc::Receiver<Command<T>>,
    errors: &Mutex<Option<ConfigError>>,
) where
    T: Serialize + DeserializeOwned + Clone + ConfigSchema,
{
    let mut pending: Option<T> = None;
    let mut deadline = Instant::now();

    loop {
        let command = if pending.is_some() {
            let wait = deadline.saturating_duration_since(Instant::now());
            match receiver.recv_timeout(wait) {
                Ok(command) => Some(command),
                Err(RecvTimeoutError::Timeout) => {
                    if let Err(error) = write_pending(manager, &mut pending) {
                        tracing::error!(
                            path = %manager.path().display(),
                            error = %error,
                            "background configuration write failed"
                        );
                        if let Ok(mut slot) = errors.lock() {
                            *slot = Some(error);
                        }
                    }
                    None
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match receiver.recv() {
                Ok(command) => Some(command),
                Err(_) => break,
            }
        };

        match command {
            None => {}
            Some(Command::Save(config)) => {
                pending = Some(config);
                deadline = Instant::now() + delay;
            }
            Some(Command::Flush(reply)) => {
                let result = write_pending(manager, &mut pending);
                let _ = reply.send(result);
            }
        }
    }

    if let Err(error) = write_pending(manager, &mut pending) {
        tracing::error!(
            path = %manager.path().display(),
            error = %error,
            "final background configuration write failed"
        );
    }
}

fn write_pending<T>(manager: &ConfigManager<T>, pending: &mut Option<T>) -> Result<(), ConfigError>
where
    T: Serialize + DeserializeOwned + Clone + ConfigSchema,
{
    match pending.take() {
        Some(config) => manager.save(&config),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use serde::{Deserialize, Serialize};

    use super::DebouncedSaver;
    use crate::{ConfigFormat, ConfigManager, ConfigSchema};

    #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
    struct Settings {
        zoom: u32,
    }

    impl ConfigSchema for Settings {}

    fn format() -> ConfigFormat {
        if cfg!(feature = "json") {
            ConfigFormat::Json
        } else {
            ConfigFormat::Toml
        }
    }

    fn manager(directory: &std::path::Path) -> ConfigManager<Settings> {
        ConfigManager::new(
            directory.join(format!("settings.{}", format().extension())),
            format(),
            Settings::default(),
        )
    }

    #[test]
    fn flush_writes_only_the_latest_value() {
        let directory = tempfile::tempdir().unwrap();
        let manager = manager(directory.path());
        let saver = DebouncedSaver::new(manager.clone(), Duration::from_secs(60)).unwrap();

        for zoom in 1..=5 {
            saver.schedule(Settings { zoom });
        }
        saver.flush().unwrap();

        assert_eq!(manager.load().unwrap().config.zoom, 5);
        assert!(saver.take_error().is_none());
    }

    #[test]
    fn dropping_the_saver_writes_the_pending_value() {
        let directory = tempfile::tempdir().unwrap();
        let manager = manager(directory.path());
        let saver = DebouncedSaver::new(manager.clone(), Duration::from_secs(60)).unwrap();

        saver.schedule(Settings { zoom: 9 });
        drop(saver);

        assert_eq!(manager.load().unwrap().config.zoom, 9);
    }

    #[test]
    fn write_happens_after_the_quiet_period_without_flush() {
        let directory = tempfile::tempdir().unwrap();
        let manager = manager(directory.path());
        let saver = DebouncedSaver::new(manager.clone(), Duration::from_millis(20)).unwrap();

        saver.schedule(Settings { zoom: 4 });

        let deadline = Instant::now() + Duration::from_secs(5);
        while !manager.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(manager.load().unwrap().config.zoom, 4);
    }

    #[test]
    fn invalid_value_is_reported_without_touching_the_file() {
        #[derive(Clone, Debug, Serialize, Deserialize)]
        struct Strict {
            zoom: u32,
        }

        impl ConfigSchema for Strict {
            fn validate(&self) -> Result<(), crate::ConfigValidationError> {
                if self.zoom == 0 {
                    return Err(crate::ConfigValidationError::new("zoom must be positive"));
                }
                Ok(())
            }
        }

        let directory = tempfile::tempdir().unwrap();
        let manager = ConfigManager::new(
            directory
                .path()
                .join(format!("strict.{}", format().extension())),
            format(),
            Strict { zoom: 1 },
        );
        let saver = DebouncedSaver::new(manager.clone(), Duration::from_secs(60)).unwrap();

        saver.schedule(Strict { zoom: 0 });
        let error = saver.flush().unwrap_err();

        assert!(error.to_string().contains("zoom must be positive"));
        assert!(!manager.exists());
    }
}
