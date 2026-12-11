pub mod archive;
pub mod capture;
pub mod corpus;
pub mod enrichment;
pub mod models;
pub mod system;
pub mod types;

use crate::error::{Error, Result};
use crate::state::AppState;
use tauri::Manager;

/// Model work for an async command, run on the blocking pool. The providers
/// speak blocking HTTP, which must not run on the async runtime itself:
/// reqwest panics there in debug builds (a test message then asks forever) and
/// ties up a runtime worker for the whole call in release.
pub(crate) async fn off_runtime<T: Send + 'static>(
    app: tauri::AppHandle,
    work: impl FnOnce(&AppState) -> Result<T> + Send + 'static,
) -> Result<T> {
    tauri::async_runtime::spawn_blocking(move || work(&app.state::<AppState>()))
        .await
        .map_err(|e| Error::Other(format!("the model call did not finish: {e}")))?
}
