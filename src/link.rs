use anyhow::Result;

use crate::Library;

pub fn link_libraries(libraries: &[Library]) -> Result<Vec<u8>> {
    let mut linker = wit_component::Linker::default();
    linker.use_built_in_libdl(true).encoder().validate(true);

    for Library {
        name,
        module,
        dl_openable,
    } in libraries
    {
        linker.library(name, module, *dl_openable)?;
    }

    linker.encode().map_err(|e| anyhow::anyhow!(e))
}
