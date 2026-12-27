pub mod install;
mod manifest;
pub mod project;
pub mod registry;
mod transaction;
mod transform;
mod bundle {
    include!(concat!(env!("OUT_DIR"), "/bundle.rs"));
}

// Source installs and the standalone binary must carry the same notices for
// embedded components. Only the executable links the installer dependencies.
fn source_notices() -> impl Iterator<Item = (&'static str, &'static [u8])> {
    bundle::FILES.iter().copied().filter(|(path, _)| {
        path.starts_with("LICENSE")
            || path.starts_with("licenses/")
            || (path.starts_with("assets/") && path.ends_with(".txt"))
    })
}

/// Print all terms supplied with the executable, even outside a Cargo project.
pub fn write_licenses(mut out: impl std::io::Write) -> std::io::Result<()> {
    out.write_all(include_bytes!("../THIRD_PARTY_NOTICES.txt"))?;
    for (path, bytes) in source_notices() {
        writeln!(out, "\n{path}\n")?;
        out.write_all(bytes)?;
    }
    Ok(())
}
