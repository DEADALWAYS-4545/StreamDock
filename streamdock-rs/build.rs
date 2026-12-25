use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/streamdock.rc");
    println!("cargo:rerun-if-changed=assets/streamdock.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let rc_file = manifest_dir.join("assets").join("streamdock.rc");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let res_file = out_dir.join("streamdock.res");

    // Compile the Windows .ico resource into the binary using Windows SDK rc.exe.
    let status = Command::new("rc.exe")
        .args([
            "/nologo",
            "/fo",
            &res_file.to_string_lossy(),
            &rc_file.to_string_lossy(),
        ])
        .status();

    match status {
        Ok(s) if s.success() && res_file.exists() => {
            println!(
                "cargo:rustc-link-arg-bin=streamdock-rs={}",
                res_file.display()
            );
        }
        Ok(s) => {
            println!("cargo:warning=rc.exe exited with {s}; streamdock-rs.exe will use default icon");
        }
        Err(err) => {
            println!(
                "cargo:warning=rc.exe not found ({err}); run from MSVC vcvars64 to embed exe icon"
            );
        }
    }
}
