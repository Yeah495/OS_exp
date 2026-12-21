use std::fs::{File, read_dir};
use std::io::{Result, Write};

const TARGET_PATH: &str =
    "../user/target/riscv64gc-unknown-none-elf/release/";

fn main() {
    println!("cargo:rerun-if-changed=../user/src/");
    println!("cargo:rerun-if-changed={}", TARGET_PATH);

    insert_app_data().unwrap();
}

fn insert_app_data() -> Result<()> {
    let mut f = File::create("src/link_app.S")?;

    let mut apps = Vec::new();

    for entry in read_dir("../user/src/bin")? {
        let entry = entry?;

        let path = entry.path();

        if path.extension().and_then(|s| s.to_str())
            == Some("rs")
        {
            let name = path
                .file_stem()
                .unwrap()
                .to_str()
                .unwrap()
                .to_string();

            apps.push(name);
        }
    }

    apps.sort();

    assert!(!apps.is_empty(), "No user applications!");

    writeln!(f, "    .section .data")?;
    writeln!(f, "    .align 3")?;
    writeln!(f, "    .global _num_app")?;
    writeln!(f, "_num_app:")?;

    writeln!(f, "    .quad {}", apps.len())?;

    for i in 0..apps.len() {
        writeln!(f, "    .quad app_{}_start", i)?;
    }

    writeln!(
        f,
        "    .quad app_{}_end",
        apps.len() - 1,
    )?;

    //保存所有应用的名称
    writeln!(f, "    .global _app_names")?;
    writeln!(f, "_app_names:")?;

    for app in apps.iter() {
        writeln!(f, "    .string \"{}\"", app)?;
    }

    //嵌入所有应用的ELF文件
    for (i, app) in apps.iter().enumerate() {
        writeln!(f, "    .align 3")?;

        writeln!(f, "    .global app_{}_start", i)?;
        writeln!(f, "    .global app_{}_end", i)?;

        writeln!(f, "app_{}_start:", i)?;

        writeln!(
            f,
            "    .incbin \"{}{}\"",
            TARGET_PATH,
            app,
        )?;

        writeln!(f, "app_{}_end:", i)?;
    }

    Ok(())
}