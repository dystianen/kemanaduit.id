/// Telegram Bot API abstraction. Methods are added in Task 12.
pub trait BotApi: Send + Sync {}

/// Bot implementation that does nothing; used until the real client exists and in tests.
pub struct NoopBotApi;

impl BotApi for NoopBotApi {}
