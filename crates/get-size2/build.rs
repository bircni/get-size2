//! Finds out which `core::sync::atomic` types the target provides.
//!
//! `core` defines an atomic type on every target which can load and store it atomically, but the
//! matching `cfg(target_has_atomic_load_store)` is unstable. The stable `cfg(target_has_atomic)`
//! additionally requires compare-and-swap, which targets like `thumbv6m` lack although they have
//! the 8, 16, 32 bit and pointer sized types. For every width the stable cfg does not cover, this
//! script asks the compiler whether the type exists, and enables `get_size2_atomic_<width>` if so.

use std::env;
use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// The widths of the atomic types, as named by `cfg(target_has_atomic)`, together with a type of
/// that width.
const WIDTHS: [(&str, &str); 5] = [
    ("8", "AtomicU8"),
    ("16", "AtomicU16"),
    ("32", "AtomicU32"),
    ("64", "AtomicU64"),
    ("ptr", "AtomicUsize"),
];

fn main() {
    println!("cargo::rerun-if-changed=build.rs");

    for (width, _type) in WIDTHS {
        println!("cargo::rustc-check-cfg=cfg(get_size2_atomic_{width})");
    }

    // Lists the widths with compare-and-swap, which need no probe.
    let with_cas = env::var("CARGO_CFG_TARGET_HAS_ATOMIC").unwrap_or_default();

    for (width, atomic) in WIDTHS {
        if with_cas.split(',').any(|cas| cas == width) || probe(atomic) {
            println!("cargo::rustc-cfg=get_size2_atomic_{width}");
        }
    }
}

/// Whether `core::sync::atomic::<atomic>` exists on the target.
///
/// Any failure to run the compiler counts as no: the type then merely lacks an implementation,
/// as it did before this probe existed.
fn probe(atomic: &str) -> bool {
    let (Some(rustc), Some(target), Some(out_dir)) = (
        env::var_os("RUSTC"),
        env::var_os("TARGET"),
        env::var_os("OUT_DIR"),
    ) else {
        return false;
    };

    // A wrapper, like `sccache`, gets the compiler as its first argument.
    let mut command = match env::var_os("RUSTC_WRAPPER").filter(|wrapper| !wrapper.is_empty()) {
        Some(wrapper) => {
            let mut command = Command::new(wrapper);
            command.arg(rustc);
            command
        }
        None => Command::new(rustc),
    };

    let flags = env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    command
        .args(["--crate-name", "get_size2_atomic_probe"])
        .args([
            "--crate-type",
            "lib",
            "--emit",
            "metadata",
            "--edition",
            "2021",
        ])
        .arg("--target")
        .arg(target)
        .arg("--out-dir")
        .arg(PathBuf::from(out_dir))
        .args(flags.split('\x1f').filter(|flag| !flag.is_empty()))
        .arg(OsString::from("-"))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    let Ok(mut child) = command.spawn() else {
        return false;
    };

    let source = format!("#![no_std]\npub use core::sync::atomic::{atomic};\n");
    let written = child
        .stdin
        .take()
        .is_some_and(|mut stdin| stdin.write_all(source.as_bytes()).is_ok());

    child.wait().is_ok_and(|status| status.success()) && written
}
