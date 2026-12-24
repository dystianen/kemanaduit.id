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
                tracing::error!("getUpdates failed: {e:#}");
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        }
    }
}
