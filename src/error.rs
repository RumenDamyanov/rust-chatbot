/// Errors returned while checking or answering a message.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// A required text field was empty.
    #[error("{0} is required")]
    Required(&'static str),

    /// The message is longer than the configured limit.
    #[error("message is longer than {0} characters")]
    TooLong(usize),

    /// The message contains a blocked phrase.
    #[error("message contains a blocked phrase")]
    Blocked,

    /// The client has used its allowance for this window.
    #[error("client {0} has reached the message allowance")]
    RateLimited(String),

    /// A scripted model has no reply for the prompt.
    #[error("no scripted reply for the prompt")]
    UnknownPrompt,

    /// The model allowance must be at least one message.
    #[error("the message allowance must be at least 1")]
    AllowanceZero,
}
