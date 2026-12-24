use std::time::Duration;

use super::{client::HttpBotApi, webhook::process_update};
use crate::state::AppState;

pub async fn run(state: AppState, api: HttpBotApi) {
    if let Err(e) = api.delete_webhook().await {
        tracing::error!("deleteWebhook failed: {e:#}");
    }
    let mut offset = 0;
    loop {
        match api.get_updates(offset, 30).await {
            Ok(updates) => {
                for update in updates {
                    offset = offset.max(update.update_id + 1);
                    if let Err(e) = process_update(&state, update).await {
                        tracing::error!("telegram update failed: {e:#}");
                    }
                }
            }
            Err(e) => {
                log_get_updates_error(&e);
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        }
    }
}

/// Never logs serde text: it can quote user-supplied values from the update.
fn log_get_updates_error(e: &anyhow::Error) {
    match e
        .chain()
        .find_map(|c| c.downcast_ref::<serde_json::Error>())
    {
        Some(se) => tracing::error!(
            category = ?se.classify(),
            line = se.line(),
            column = se.column(),
            "getUpdates failed: unparseable response"
        ),
        None => tracing::error!("getUpdates failed: {e:#}"),
    }
}
