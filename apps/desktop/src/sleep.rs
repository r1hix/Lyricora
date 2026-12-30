/// Trait abstracting OS display-sleep inhibition so state transitions and Drop cleanup
/// are unit-tested deterministically across all platforms.
pub trait SleepBackend: Send {
    fn enable(&mut self) -> Result<(), String>;
    fn disable(&mut self) -> Result<(), String>;
}

/// Shell-owned display sleep prevention controller.
///
/// Deduplicates redundant OS calls and guarantees sleep inhibition is released on `Drop`.
pub struct SleepPreventer<B: SleepBackend = PlatformSleepBackend> {
    backend: B,
    enabled: bool,
}

impl SleepPreventer<PlatformSleepBackend> {
    pub fn new_platform() -> Self {
        Self::with_backend(PlatformSleepBackend::new())
    }
}

impl<B: SleepBackend> SleepPreventer<B> {
    pub fn with_backend(backend: B) -> Self {
        Self {
            backend,
            enabled: false,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enable: bool) -> Result<(), String> {
        if self.enabled == enable {
            return Ok(());
        }
        if enable {
            self.backend.enable()?;
            self.enabled = true;
        } else {
            self.backend.disable()?;
            self.enabled = false;
        }
        Ok(())
    }
}

impl<B: SleepBackend> Drop for SleepPreventer<B> {
    fn drop(&mut self) {
        if self.enabled {
            let _ = self.backend.disable();
            self.enabled = false;
        }
    }
}

/// Platform-specific sleep inhibition backend:
/// - Windows: `SetThreadExecutionState(ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED)`
/// - Linux: D-Bus `org.freedesktop.ScreenSaver` (`Inhibit` / `UnInhibit`)
/// - Other (macOS): no-op (macOS Swift shell uses `IOKit.pwr_mgt`)
pub struct PlatformSleepBackend {
    #[cfg(target_os = "linux")]
    linux: linux_impl::LinuxScreenSaverInhibitor,
}

impl PlatformSleepBackend {
    pub fn new() -> Self {
        Self {
            #[cfg(target_os = "linux")]
            linux: linux_impl::LinuxScreenSaverInhibitor::new(),
        }
    }
}

impl Default for PlatformSleepBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl SleepBackend for PlatformSleepBackend {
    fn enable(&mut self) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::System::Power::{
                SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED,
            };
            let prev = unsafe {
                SetThreadExecutionState(ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED)
            };
            if prev == 0 {
                return Err("SetThreadExecutionState failed to inhibit sleep".into());
            }
            return Ok(());
        }

        #[cfg(target_os = "linux")]
        {
            return self.linux.inhibit();
        }

        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            Ok(())
        }
    }

    fn disable(&mut self) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS};
            let prev = unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
            if prev == 0 {
                return Err("SetThreadExecutionState failed to release sleep inhibition".into());
            }
            return Ok(());
        }

        #[cfg(target_os = "linux")]
        {
            return self.linux.uninhibit();
        }

        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            Ok(())
        }
    }
}

#[cfg(target_os = "linux")]
mod linux_impl {
    use zbus::{Connection, Proxy};

    const SCREENSAVER_SERVICE: &str = "org.freedesktop.ScreenSaver";
    const SCREENSAVER_INTERFACE: &str = "org.freedesktop.ScreenSaver";
    const SCREENSAVER_PATHS: [&str; 2] = ["/org/freedesktop/ScreenSaver", "/ScreenSaver"];

    pub struct LinuxScreenSaverInhibitor {
        runtime: Option<tokio::runtime::Runtime>,
        cookie: Option<(String, u32)>,
    }

    impl LinuxScreenSaverInhibitor {
        pub fn new() -> Self {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .ok();
            Self {
                runtime,
                cookie: None,
            }
        }

        pub fn inhibit(&mut self) -> Result<(), String> {
            if self.cookie.is_some() {
                return Ok(());
            }
            let rt = self
                .runtime
                .as_ref()
                .ok_or_else(|| "Failed to build Tokio runtime for D-Bus sleep inhibition".to_string())?;

            let acquired = rt.block_on(async {
                let conn = Connection::session()
                    .await
                    .map_err(|e| format!("D-Bus session bus error: {e}"))?;

                let mut last_err = String::new();
                for path in SCREENSAVER_PATHS {
                    match Proxy::new(&conn, SCREENSAVER_SERVICE, path, SCREENSAVER_INTERFACE).await {
                        Ok(proxy) => {
                            match proxy
                                .call::<_, _, u32>(
                                    "Inhibit",
                                    &("Lyricora", "Displaying synced lyrics"),
                                )
                                .await
                            {
                                Ok(cookie) => return Ok((path.to_string(), cookie)),
                                Err(err) => last_err = err.to_string(),
                            }
                        }
                        Err(err) => last_err = err.to_string(),
                    }
                }
                Err(format!("org.freedesktop.ScreenSaver.Inhibit failed: {last_err}"))
            })?;

            self.cookie = Some(acquired);
            Ok(())
        }

        pub fn uninhibit(&mut self) -> Result<(), String> {
            let Some((path, cookie)) = self.cookie.take() else {
                return Ok(());
            };
            let rt = self
                .runtime
                .as_ref()
                .ok_or_else(|| "Missing Tokio runtime for D-Bus UnInhibit".to_string())?;

            rt.block_on(async move {
                let conn = Connection::session()
                    .await
                    .map_err(|e| format!("D-Bus session bus error: {e}"))?;
                let proxy = Proxy::new(
                    &conn,
                    SCREENSAVER_SERVICE,
                    path.as_str(),
                    SCREENSAVER_INTERFACE,
                )
                .await
                .map_err(|e| e.to_string())?;
                proxy
                    .call::<_, _, ()>("UnInhibit", &(cookie,))
                    .await
                    .map_err(|e| e.to_string())
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    #[derive(Default, Clone)]
    struct MockSleepBackend {
        calls: Arc<Mutex<Vec<&'static str>>>,
        fail_enable: bool,
    }

    impl SleepBackend for MockSleepBackend {
        fn enable(&mut self) -> Result<(), String> {
            self.calls.lock().unwrap().push("enable");
            if self.fail_enable {
                return Err("mock inhibit failure".into());
            }
            Ok(())
        }

        fn disable(&mut self) -> Result<(), String> {
            self.calls.lock().unwrap().push("disable");
            Ok(())
        }
    }

    #[test]
    fn deduplicates_transitions_and_releases_on_drop() {
        let mock = MockSleepBackend::default();
        let calls = mock.calls.clone();

        {
            let mut preventer = SleepPreventer::with_backend(mock);
            assert!(!preventer.is_enabled());

            // No-op when already disabled
            preventer.set_enabled(false).unwrap();
            assert!(calls.lock().unwrap().is_empty());

            // Enable once; repeated enable is deduplicated
            preventer.set_enabled(true).unwrap();
            preventer.set_enabled(true).unwrap();
            assert!(preventer.is_enabled());
            assert_eq!(*calls.lock().unwrap(), vec!["enable"]);
        }

        // Drop automatically releases inhibition
        assert_eq!(*calls.lock().unwrap(), vec!["enable", "disable"]);
    }

    #[test]
    fn failed_enable_keeps_state_disabled() {
        let mock = MockSleepBackend {
            calls: Arc::new(Mutex::new(Vec::new())),
            fail_enable: true,
        };
        let mut preventer = SleepPreventer::with_backend(mock);

        assert!(preventer.set_enabled(true).is_err());
        assert!(!preventer.is_enabled());
    }
}
