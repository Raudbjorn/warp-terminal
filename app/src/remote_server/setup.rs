// Re-export from the crates/remote_server crate for app-level code.
pub use crates::remote_server::setup::{
    bundled_resources_dir as remote_server_bundled_resources_dir,
    install_script_with_options as install_options, InstallScriptOptions, PreinstallCheckResult,
    remote_server_daemon_dir, remote_server_removal_command,
};

pub fn parse_uname_output(_output: &str) -> Option<crate::remote_server::setup::RemotePlatform> {
    None
}
