use std::{env, path::PathBuf, process::Command};
fn main() {
    if env::var("CARGO_PKG_VERSION").as_deref() == Ok("3.3.0") {
        panic!("PULZEH 3.3.0 retirada por una alerta de Defender. Ver docs/INFORME-33.md");
    }
    println!("cargo:rerun-if-changed=assets/iconos/pulzeh.ico");
    println!("cargo:rerun-if-changed=assets/pulzeh.rc");
    println!("cargo:rerun-if-changed=assets/identidad.txt");
    let datos = std::fs::read_to_string("assets/identidad.txt").expect("Identidad del producto");
    let mut campos = datos.lines();
    let nombre = campos.next().expect("Nombre").trim();
    let descripcion = campos.next().expect("Descripción").trim();
    for valor in [nombre, descripcion] {
        assert!(
            !valor.is_empty()
                && valor
                    .chars()
                    .all(|c| c.is_alphanumeric() || " -._".contains(c)),
            "Identidad no válida"
        );
    }
    println!("cargo:rustc-env=MARCA={nombre}");
    println!("cargo:rustc-env=DESCRIPCION={descripcion}");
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
        let recursos = res.with_extension("rc");
        let version = env::var("CARGO_PKG_VERSION").unwrap();
        let plantilla = std::fs::read_to_string("assets/pulzeh.rc")
            .unwrap()
            .replace("@NOMBRE@", nombre)
            .replace("@DESCRIPCION@", descripcion)
            .replace("@VERSION@", &version)
            .replace("@NUMEROS@", &version.replace('.', ","));
        std::fs::write(&recursos, plantilla).unwrap();
        let estado = Command::new(rc)
            .args(["/nologo", "/fo"])
            .arg(&res)
            .arg(&recursos)
            .status()
            .expect("Se necesita el compilador de recursos del SDK de Windows");
        assert!(estado.success());
        println!("cargo:rustc-link-arg={}", res.display());
    }
}
