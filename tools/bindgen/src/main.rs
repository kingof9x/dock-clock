//! Regenerates `src/cmdpal.rs` from the Command Palette SDK's metadata file.
//!
//! Usage, from this folder:
//!   cargo run -- <path to Microsoft.CommandPalette.Extensions.winmd>
//!
//! The file ships in the Microsoft.CommandPalette.Extensions NuGet package, under `winmd`.
fn main() {
    let winmd = std::env::args()
        .nth(1)
        .expect("pass the path to the .winmd file");
    windows_bindgen::builder()
        .input(winmd)
        .input_default()
        .filters([
            "Microsoft.CommandPalette.Extensions",
            "Windows.Foundation.TypedEventHandler",
            "IClassFactory",
            "CoInitializeEx",
            "CoRegisterClassObject",
            "CoRevokeClassObject",
        ])
        .implements([
            "Microsoft.CommandPalette.Extensions",
            "Windows.Win32.IClassFactory",
        ])
        .full()
        .output(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/cmdpal.rs"))
        .write();
}
