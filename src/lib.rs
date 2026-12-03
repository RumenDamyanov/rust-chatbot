#![deny(missing_docs)]

//! Conversation state and a model trait.
//!
//! `rumenx-chatbot` keeps the messages, checks their size, and asks a model
//! for the next reply. It does not open a socket. An application supplies the
//! model, including one that calls a provider.

mod conversation;
mod error;
mod model;

pub use conversation::{Conversation, Limits, Window};
pub use error::Error;
pub use model::{EchoModel, Message, Model, Role, ScriptedModel, openai_chat_body};

#[cfg(test)]
mod tests;
