fn main() {
    tauri_build::build();
    
    // Add rpath for Swift runtime libraries (needed for screencapturekit)
    println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
}
