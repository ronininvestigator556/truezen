//! Guards on the hand-edited parts of the generated Xcode project.
//!
//! `gen/apple/project.yml` is tracked rather than regenerated because it
//! carries values the scaffold does not set. A regenerate that drops one of
//! them produces an app that builds, signs, installs and launches, and then
//! misbehaves on the device only — which is the most expensive kind of
//! breakage this project can have. These are cheap and catch it in CI.

const PROJECT_YML: &str = include_str!("../gen/apple/project.yml");

/// Background audio needs two things, and the category alone is the easy half
/// to get right: `platform::configure_audio_session` puts the session into
/// playback, but without the `audio` background mode iOS suspends the process
/// the moment the screen locks and the sound stops mid-session.
#[test]
fn declares_the_audio_background_mode() {
    let info = PROJECT_YML
        .split_once("UIBackgroundModes:")
        .expect("project.yml must declare UIBackgroundModes")
        .1;
    let value: String = info.lines().take(2).collect();
    assert!(
        value.contains("audio"),
        "UIBackgroundModes must list `audio`, found: {value:?}"
    );
}

/// Xcode 16+ otherwise splits a debug build into a stub plus a dylib that only
/// loads under a debugger, so the app dies on SIGTRAP when launched from the
/// Home screen.
#[test]
fn debug_dylib_stays_off() {
    assert!(
        PROJECT_YML.contains("ENABLE_DEBUG_DYLIB: false"),
        "ENABLE_DEBUG_DYLIB must stay false or Home-screen launches crash"
    );
}

/// cpal's iOS backend and the audio-session setup both reference AVAudioSession
/// symbols; without the framework the device link fails on undefined symbols.
#[test]
fn links_the_audio_frameworks() {
    for framework in ["AVFAudio.framework", "AudioToolbox.framework"] {
        assert!(
            PROJECT_YML.contains(framework),
            "{framework} must stay in the target's dependencies"
        );
    }
}
