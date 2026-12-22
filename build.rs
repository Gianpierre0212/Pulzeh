use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets/iconos/pulzeh.ico");
    println!("cargo:rerun-if-changed=assets/pulzeh.rc");
    if env::var("TARGET").is_ok_and(|s| s.ends_with("windows-msvc")) {
        let raiz = PathBuf::from(env::var_os("ProgramFiles(x86)").expect("Windows SDK"))
            .join("Windows Kits/10/bin");
        let rc = std::fs::read_dir(raiz)
            .into_iter()
            .flatten()
            .flatten()
            .map(|v| v.path().join("x64/rc.exe"))
            .filter(|v| v.exists())
            .max()
            .unwrap_or_else(|| "rc.exe".into());
        let res = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("pulzeh.res");
        let estado = Command::new(rc)
            .args(["/nologo", "/fo"])
            .arg(&res)
            .arg("assets/pulzeh.rc")
            .status()
            .expect("Se necesita el compilador de recursos del SDK de Windows");
        assert!(estado.success());
        println!("cargo:rustc-link-arg={}", res.display());
    }
}
