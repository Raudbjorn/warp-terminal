//! oh-my-warp settings group.
//!
//! Settings owned by the omw fork (not upstream). The `define_settings_group!`
//! macro gives us a singleton settings model that:
//! - persists to `~/.warp/preferences.toml` under the `omw.*` namespace,
//! - exposes a typed field per entry, and
//! - emits change events so Settings → Features can re-render on toggle.
//!
//! Keep entries `SyncToCloud::Never` — this is a local-only build and the omw
//! toggles must never leave the machine.

use settings::macros::define_settings_group;
use settings::{RespectUserSyncSetting, SupportedPlatforms, SyncToCloud};

define_settings_group!(OmwSettings, settings: [
    // Patch 0048: `warpkeep` wraps every shell in a durable session so running
    // processes survive a Warp crash/quit. Disable this if you want every
    // shell to behave like a vanilla PTY (processes die with the tab). The
    // legacy `OMW_WARPKEEP=0` env var is honored as a one-shot default at
    // startup; the toggle here is the user-facing control and is the
    // runtime source of truth — see `crate::terminal::local_tty::unix`.
    warpkeep_enabled: WarpkeepEnabled {
        type: bool,
        default: true,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Never,
        private: false,
        toml_path: "omw.warpkeep_enabled",
        description: "Wrap every shell in a durable `warpkeep` session for crash recovery.",
    },
    // Patch 0014: enable the JavaScript plugin host in the default build. The
    // patch already flips the `plugin_host` Cargo feature on, but a runtime
    // kill switch is useful for users who want zero plugin code running
    // (e.g. to audit which processes touch the host). Disabling this stops
    // plugin startup on the next launch — see `crate::plugin::mod`.
    plugin_host_enabled: PluginHostEnabled {
        type: bool,
        default: true,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Never,
        private: false,
        toml_path: "omw.plugin_host_enabled",
        description: "Run the JavaScript plugin host that loads ~/.warp/plugins.",
    },
]);
