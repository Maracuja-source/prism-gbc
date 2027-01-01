use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=controls.rc");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("controls.res");
    let kits = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap()).join("Windows Kits/10/bin");
    let rc = fs::read_dir(kits)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|dir| dir.path().join("x64/rc.exe"))
        .filter(|p| p.is_file())
        .max()
        .unwrap_or_else(|| PathBuf::from("rc.exe"));
    assert!(
        Command::new(rc)
            .args(["/nologo", "/fo"])
            .arg(&out)
            .arg("controls.rc")
            .status()
            .expect("Windows SDK rc.exe fehlt")
            .success()
    );
    println!("cargo:rustc-link-arg-bins={}", out.display());
}
