fn main() {
    println!("cargo:rerun-if-changed=assets/branding/pikoviewer.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/branding/pikoviewer.ico");
        res.set("ProductName", "PikoViewer");
        res.set("FileDescription", "PikoViewer");
        res.set("OriginalFilename", "PikoViewer.exe");
        res.set("LegalCopyright", "Copyright 2026 PikoViewer contributors");
        if let Err(e) = res.compile() {
            println!("cargo:warning=failed to embed Windows exe icon: {e}");
        }
    }
}
