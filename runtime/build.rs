//! Generates the runtime's bindings for the `init` world.
//!
//! `init` is an `async func` in `wit/init.wit` so that the `wasm32-wasip3`
//! runtime (built with the `async` feature) can wait on WASIp3 I/O during
//! pre-initialization.  Every component exports `init`, though, and hosts
//! without the component model async feature reject components with `async
//! func` types.  So the `wasm32-wasip2` runtime binds it as a plain `func`.

use {
    anyhow::{Context, Result},
    std::{env, fs, path::Path},
    wit_bindgen_core::{
        Files, WorldGenerator,
        wit_parser::{FunctionKind, Resolve, WorldItem, WorldKey},
    },
};

fn main() -> Result<()> {
    println!("cargo:rerun-if-changed=../wit");

    let mut resolve = Resolve::default();
    let (package, _) = resolve.push_path("../wit")?;
    let world = resolve.select_world(&[package], Some("init"))?;

    if env::var_os("CARGO_FEATURE_ASYNC").is_none() {
        let Some(WorldItem::Interface { id, .. }) = resolve.worlds[world]
            .exports
            .get(&WorldKey::Name("exports".into()))
        else {
            anyhow::bail!("expected the `init` world to export an `exports` interface");
        };
        let init = resolve.interfaces[*id]
            .functions
            .get_mut("init")
            .context("expected the `exports` interface to define `init`")?;
        if let FunctionKind::AsyncFreestanding = init.kind {
            init.kind = FunctionKind::Freestanding;
        }
    }

    let mut files = Files::default();
    wit_bindgen_rust::Opts {
        generate_all: true,
        ..Default::default()
    }
    .build()
    .generate(&mut resolve, world, &mut files)?;

    let out_dir = env::var("OUT_DIR")?;
    for (name, contents) in files.iter() {
        fs::write(Path::new(&out_dir).join(name), contents)?;
    }

    Ok(())
}
