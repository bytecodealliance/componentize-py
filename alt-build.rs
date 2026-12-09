//! This is an alternative `build.rs` file used only for publishing.
//!
//! When building from source, we use the normal `build.rs`, which generates a
//! bunch of artifacts as `.zst` files which are baked into the final binary.
//! However, the `libcomponentize_py_runtime_*.so.zst` files cannot be built as
//! part of a published crate due to the way Cargo works.  Therefore, the crate
//! we publish includes pre-build `.zst` files, which has the side effect of
//! making the build a lot faster.

#![deny(warnings)]

use std::{env, fs, path::PathBuf};

static TARGETS: &[&str] = &["wasip2", "wasip3"];

fn main() {
    let repo_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    let libraries = [
        "libc++.so.zst",
        "libc++abi.so.zst",
        "libunwind.so.zst",
        "libc.so.zst",
        "threads/libc.so.zst",
        "libcomponentize_py_runtime.so.zst",
        "libpython3.15.so.zst",
        "libwasi-emulated-getpid.so.zst",
        "libwasi-emulated-mman.so.zst",
        "libwasi-emulated-process-clocks.so.zst",
        "libwasi-emulated-signal.so.zst",
    ];

    for file in libraries {
        for target in TARGETS {
            copy(
                repo_dir.join(target).join(file),
                out_dir.join(target).join(file),
            );
        }
    }

    let tarballs = ["bundled.tar.zst", "python-lib.tar.zst"];

    for file in tarballs {
        copy(repo_dir.join(file), out_dir.join(file));
    }

    // TODO: how can we detect `cargo test` and only run this in that case (or
    // more specifically, run it so it generates an empty file)?
    componentize_py_test_generator::generate().unwrap()
}

fn copy(src: PathBuf, dst: PathBuf) -> u64 {
    fs::create_dir_all(dst.parent().unwrap()).unwrap();
    fs::copy(&src, &dst).unwrap_or_else(|e| {
        panic!(
            "unable to copy `{}` to `{}`: {e:?}",
            src.display(),
            dst.display()
        )
    })
}
