// Zweck:    Übergibt die Buildnummer an das Programm und bettet Versionsangaben in die EXE ein
// Hardware: keine
// Autor:    Johann Gerner

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=BUILDNUMMER");
    let build: u32 = include_str!("BUILDNUMMER")
        .trim()
        .parse()
        .expect("BUILDNUMMER muss eine positive ganze Zahl enthalten");
    assert!(build > 0, "BUILDNUMMER muss größer als null sein");
    println!("cargo:rustc-env=GNSS_BUILD_NUMBER={build}");
    println!("cargo:rerun-if-changed=icons/app.ico");
    #[cfg(windows)]
    {
        let version = format!("{}.{build}", env!("CARGO_PKG_VERSION"));
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("icons/app.ico")
            .set("ProductName", "GNSS-Vermessung")
            .set("FileDescription", "GNSS-Vermessung - RTK-Punktbestimmung")
            .set("CompanyName", "Johann Gerner")
            .set("LegalCopyright", "(c) 2026 Johann Gerner")
            .set("FileVersion", &version)
            .set("ProductVersion", &version);
        if let Err(error) = resource.compile() {
            // ohne Ressourcen-Compiler (rc.exe) entsteht die EXE trotzdem
            println!("cargo:warning=Versionsangaben konnten nicht eingebettet werden: {error}");
        }
    }
}
