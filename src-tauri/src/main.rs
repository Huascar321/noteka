#[cfg(all(
    target_os = "macos",
    debug_assertions,
    not(any(feature = "native-smoke", feature = "native-perf"))
))]
mod dev_bundle;

fn main() {
    #[cfg(all(
        target_os = "macos",
        debug_assertions,
        not(any(feature = "native-smoke", feature = "native-perf"))
    ))]
    if let Err(error) = dev_bundle::relaunch_if_unbundled() {
        eprintln!("Could not prepare Noteka's macOS development app: {error}");
        std::process::exit(1);
    }
    #[cfg(all(
        target_os = "macos",
        debug_assertions,
        not(any(feature = "native-smoke", feature = "native-perf"))
    ))]
    dev_bundle::watch_supervisor();
    noteka_desktop::run();
    #[cfg(all(
        target_os = "macos",
        debug_assertions,
        not(any(feature = "native-smoke", feature = "native-perf"))
    ))]
    dev_bundle::cleanup();
}
