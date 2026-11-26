//! Zweck:    Autor, Versions- und Buildnummer des Programms.
//! Hardware: keine
//! Autor:    Johann Gerner

pub const AUTHOR: &str = "Johann Gerner";
/// Versionsnummer aus Cargo.toml
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Buildnummer aus der Datei BUILDNUMMER
pub const BUILD: &str = env!("GNSS_BUILD_NUMBER");
pub const REPOSITORY: &str = "https://github.com/Jgerner01/gnss-vermessung";
/// z. B. „0.3.0 (Build 1)“
pub const FULL: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    " (Build ",
    env!("GNSS_BUILD_NUMBER"),
    ")"
);
