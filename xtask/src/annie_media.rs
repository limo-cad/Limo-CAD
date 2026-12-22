//! Reproduce the archived example without granting browser replies a file path.
use anyhow::{ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use limo_cad_project_file::write_binary_file_new;
use serde_json::Value;
use std::{fs, path::Path, process::Command};

const ATLAS: &[u8] = include_bytes!("../../assets/annie/studio/2d/annie-atlas.json");

pub fn run(args: impl Iterator<Item = String>) -> Result<()> {
    let args: Vec<_> = args.collect();
    let [browser, directory] = args.as_slice() else {
        anyhow::bail!("usage: cargo xtask annie-media <absolute browser path> <new directory>");
    };
    let browser = Path::new(browser);
    let directory = Path::new(directory);
    ensure!(
        browser.is_absolute() && browser.is_file(),
        "Choose a browser executable"
    );
    ensure!(!directory.try_exists()?, "Choose a new output directory");
    let adapter =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/annie/tools/export-media.mjs");
    let output = Command::new("node")
        .arg(adapter)
        .arg(browser)
        .stderr(std::process::Stdio::inherit())
        .output()
        .context("Start the Node.js browser adapter")?;
    ensure!(output.status.success(), "Browser export failed");
    let data: Value = serde_json::from_slice(&output.stdout)?;
    ensure!(
        data["game"]["metadata"] == serde_json::from_slice::<Value>(ATLAS)?,
        "Rendered frames do not match the reviewed atlas"
    );

    // Check the entire set before creating anything. Only this table supplies
    // filenames. Never save browser-provided metadata or replace a prior run.
    let files = [
        ("annie-atlas.png", &data["game"]["image"]),
        ("box-width-before.png", &data["before"]),
        ("box-width-after.png", &data["after"]),
        ("box-width.gif", &data["gif"]),
        ("box-width.webm", &data["video"]),
        ("box-width.mp4", &data["mobile"]),
    ];
    let checked = files
        .into_iter()
        .map(|(name, value)| {
            Ok((
                name,
                decode(name, value).with_context(|| format!("Check {name}"))?,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    fs::create_dir(directory)?;
    for (name, bytes) in checked {
        write_binary_file_new(&directory.join(name), &bytes)?;
    }
    write_binary_file_new(&directory.join("annie-atlas.json"), ATLAS)?;
    println!("Wrote seven files to {}", directory.display());
    Ok(())
}

fn decode(name: &str, value: &Value) -> Result<Vec<u8>> {
    let (header, payload) = value
        .as_str()
        .and_then(|s| s.split_once(";base64,"))
        .context("Missing base64 media")?;
    let kind = header.split(';').next().unwrap_or_default();
    const MAX: usize = 8 * 1024 * 1024;
    ensure!(payload.len() <= MAX.div_ceil(3) * 4, "Media too large");
    let bytes = STANDARD.decode(payload)?;
    ensure!((256..=MAX).contains(&bytes.len()), "Unexpected media size");
    let valid = match (name, kind) {
        ("annie-atlas.png" | "box-width-before.png" | "box-width-after.png", "data:image/png") => {
            let (width, height): (u32, u32) = if name == "annie-atlas.png" {
                (1024, 512)
            } else {
                (960, 540)
            };
            bytes.starts_with(b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR")
                && bytes[16..20] == width.to_be_bytes()
                && bytes[20..24] == height.to_be_bytes()
        }
        ("box-width.gif", "data:image/gif") => {
            bytes.starts_with(b"GIF89a")
                && bytes[6..8] == 640u16.to_le_bytes()
                && bytes[8..10] == 360u16.to_le_bytes()
        }
        ("box-width.webm", "data:video/webm") => bytes.starts_with(b"\x1aE\xdf\xa3"),
        ("box-width.mp4", "data:video/mp4") => &bytes[4..8] == b"ftyp",
        _ => false,
    };
    ensure!(valid, "Unexpected media type, signature or dimensions");
    Ok(bytes)
}
