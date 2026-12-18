pub const BUILD_INFO: residuum_core::build_info::BuildInfo = residuum_core::build_info::BuildInfo {
    version: env!("BLAZE_VERSION"),
    commit: option_env!("BLAZE_GIT_COMMIT"),
};

pub mod daemon;
pub mod logging;
pub mod setup_wizard;
#[cfg(test)]
pub(crate) mod testing;
pub mod wiring;
