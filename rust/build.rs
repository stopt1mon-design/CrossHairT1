// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
// Recursos del .exe (icono, manifiesto y datos de versión), los mismos de res/ que usa la versión en C++.
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../res/icon.ico");
    println!("cargo:rerun-if-changed=../res/app.manifest");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("..").join("res");
    let esc = |p: PathBuf| p.to_string_lossy().replace('\\', "/");
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let nums: Vec<&str> = version.split(['.', '-']).take(3).collect();
    let num = format!("{},{},{},0", nums[0], nums[1], nums[2]);
    let rc = format!(
        r#"#pragma code_page(65001)
1 ICON "{icon}"
1 24 "{manifest}"

1 VERSIONINFO
FILEVERSION {num}
PRODUCTVERSION {num}
FILEFLAGSMASK 0x3f
FILEFLAGS 0
FILEOS 0x40004
FILETYPE 1
FILESUBTYPE 0
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "0C0A04B0"
        BEGIN
            VALUE "CompanyName", "stopt1mon-design"
            VALUE "Comments", "Codigo abierto (MIT): https://github.com/stopt1mon-design/CrossHairT1"
            VALUE "FileDescription", "Crosshair T1 - mira superpuesta"
            VALUE "FileVersion", "{version}"
            VALUE "InternalName", "CrosshairT1"
            VALUE "LegalCopyright", "Copyright (c) 2026 stopt1mon-design. Licencia MIT"
            VALUE "OriginalFilename", "CrosshairT1.exe"
            VALUE "ProductName", "Crosshair T1"
            VALUE "ProductVersion", "{version}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0C0A, 1200
    END
END
"#,
        icon = esc(root.join("icon.ico")),
        manifest = esc(root.join("app.manifest")),
    );
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("app.rc");
    fs::write(&out, rc).unwrap();
    embed_resource::compile(&out, embed_resource::NONE).manifest_required().unwrap();
}
