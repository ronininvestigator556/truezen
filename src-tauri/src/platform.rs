//! Keeping the machine awake during a session.
//!
//! A forty-minute meditation is forty minutes of no keyboard or mouse, which
//! is exactly what the idle timer is watching for. Without this the display
//! sleeps and, on most settings, the machine follows and the audio stops.

#[cfg(not(any(target_os = "ios", target_os = "android")))]
mod desktop {
    /// Holds a system wake assertion for as long as it exists.
    ///
    /// The display is deliberately allowed to sleep: a dark screen is welcome
    /// during a session, and only the *system* needs to stay up to keep the audio
    /// running.
    #[derive(Default)]
    pub struct StayAwake {
        handle: Option<keepawake::KeepAwake>,
        /// Why it could not be taken, if it could not. Surfaced rather than
        /// swallowed: a session that dies after ten minutes is baffling otherwise.
        pub last_error: Option<String>,
    }

    impl StayAwake {
        pub fn engage(&mut self) {
            if self.handle.is_some() {
                return;
            }
            match keepawake::Builder::default()
                .display(false)
                .idle(true)
                .reason("Playing a TrueZen session")
                .app_name("TrueZen")
                .app_reverse_domain("com.truezen.desktop")
                .create()
            {
                Ok(h) => {
                    self.handle = Some(h);
                    self.last_error = None;
                }
                Err(e) => self.last_error = Some(format!("could not keep the machine awake: {e}")),
            }
        }

        pub fn release(&mut self) {
            self.handle = None;
        }

        pub fn engaged(&self) -> bool {
            self.handle.is_some()
        }
    }
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub use desktop::StayAwake;

/// On a phone there is nothing to hold awake.
///
/// Audio keeps playing with the screen locked because the app declares the
/// `audio` background mode and sets its AVAudioSession category to playback —
/// not because the device is prevented from sleeping. Preventing that would
/// drain the battery through a session the user is asleep for.
#[cfg(any(target_os = "ios", target_os = "android"))]
#[derive(Default)]
pub struct StayAwake {
    /// Kept so the type matches its desktop counterpart; nothing sets it here.
    #[allow(dead_code)]
    pub last_error: Option<String>,
}

#[cfg(any(target_os = "ios", target_os = "android"))]
impl StayAwake {
    pub fn engage(&mut self) {}
    pub fn release(&mut self) {}
    pub fn engaged(&self) -> bool {
        false
    }
}

/// Put the audio session into playback mode.
///
/// This is what lets a session keep running with the screen locked and
/// survive the user switching apps, and it is the app's job: cpal sets the
/// buffer size and recovers from interruptions, but deliberately leaves the
/// category alone so it does not override whatever the host app wants.
///
/// Without it a meditation stops the moment the phone locks, which for this
/// app is the whole point gone.
#[cfg(target_os = "ios")]
pub fn configure_audio_session() -> Result<(), String> {
    use objc2_avf_audio::{AVAudioSession, AVAudioSessionCategoryPlayback};

    // SAFETY: sharedInstance returns the process-wide session singleton, and
    // the category constant is a static the framework owns.
    unsafe {
        let session = AVAudioSession::sharedInstance();

        let category = AVAudioSessionCategoryPlayback
            .ok_or("AVAudioSessionCategoryPlayback was unavailable")?;
        session
            .setCategory_error(category)
            .map_err(|e| format!("could not set the audio session category: {e}"))?;
        session
            .setActive_error(true)
            .map_err(|e| format!("could not activate the audio session: {e}"))?;
    }
    Ok(())
}

#[cfg(not(target_os = "ios"))]
pub fn configure_audio_session() -> Result<(), String> {
    Ok(())
}
