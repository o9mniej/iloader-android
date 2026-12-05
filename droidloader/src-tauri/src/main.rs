#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Match upstream iLoader's TLS and isideload initialization.
    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("Failed to install rustls crypto provider");
    isideload::init().expect("Failed to initialize isideload error reporting");
    droidloader_lib::run();
}
