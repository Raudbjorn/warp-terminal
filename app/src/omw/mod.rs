//! oh-my-warp (omw) — settings, helpers, and UI surfaces owned by the omw
//! fork (none of this ships with upstream Warp). Anything in this module is
//! additive: upstream files are never edited in place, so the omw patch
//! series can rebase onto new upstream releases without conflict.

pub mod settings;
pub use settings::OmwSettings;
