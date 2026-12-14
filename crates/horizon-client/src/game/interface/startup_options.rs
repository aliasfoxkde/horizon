//! The game-owned, side-effect-free startup validation boundary.
use super::*;

impl Options {
    /// The complete game-owned command-line boundary, before leases or native hooks.
    /// A bad command line is a [`launch_api::UsageError`] (exit code 2, no crash report).
    pub(crate) fn validate(launch: LaunchArguments) -> Result<Option<Self>> {
        let Some(mut o) = Self::from_launch(launch)
            .map_err(|e| launch_api::UsageError(format!("launch options: {e}")))?
        else {
            return Ok(None);
        };
        // Paths given on the command line stay relative to where the game was started.
        // The browser has no working directory: its root is the only base.
        #[cfg(target_arch = "wasm32")]
        if o.game_dir.is_some() {
            let root = std::path::Path::new("/");
            o.control = o.control.map(|path| root.join(path));
            o.resources = root.join(&o.resources);
            o.report = o.report.map(|path| root.join(path));
        }
        #[cfg(not(target_arch = "wasm32"))]
        if o.game_dir.is_some() {
            o.control = o.control.map(std::path::absolute).transpose()?;
            o.resources = std::path::absolute(&o.resources)?;
            o.report = o.report.map(std::path::absolute).transpose()?;
        }
        // Refused here, before the account's file is used up or anything loads.
        if let Some(path) = &o.control {
            horizon_client::control::check_path(path).map_err(|e| {
                launch_api::UsageError(format!("--control-socket {}: {e}", path.display()))
            })?;
        }
        Ok(Some(o))
    }
}
