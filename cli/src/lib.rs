pub mod install;
mod manifest;
pub mod project;
pub mod registry;
mod transaction;
mod transform;
mod bundle {
    include!(concat!(env!("OUT_DIR"), "/bundle.rs"));
}
