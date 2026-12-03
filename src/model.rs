use crate::error::Error;

/// Who sent a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Instructions for the model.
    System,
    /// A person.
    User,
    /// The model.
    Assistant,
}

impl Role {
    fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
            Self::Assistant => "assistant",
        }
    }
}

/// One turn in a conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// Who sent it.
    pub role: Role,
    /// The text.
    pub content: String,
}

impl Message {
    /// Create a message. Blank text is rejected.
    pub fn new(role: Role, content: impl Into<String>) -> Result<Self, Error> {
        let content = content.into();
        if content.trim().is_empty() {
            return Err(Error::Required("message"));
        }
        Ok(Self { role, content })
    }
}

/// Something that can answer a list of messages.
pub trait Model {
    /// Return the next assistant message.
    fn complete(&self, messages: &[Message]) -> Result<String, Error>;
}

/// A model that repeats the latest user message.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EchoModel;

impl Model for EchoModel {
    fn complete(&self, messages: &[Message]) -> Result<String, Error> {
        messages
            .iter()
            .rev()
            .find(|message| message.role == Role::User)
            .map(|message| message.content.clone())
            .ok_or(Error::Required("user message"))
    }
}

/// A model with exact replies for exact user prompts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptedModel {
    replies: Vec<(String, String)>,
}

impl ScriptedModel {
    /// Create a model from prompt and reply pairs.
    pub fn new(replies: Vec<(String, String)>) -> Result<Self, Error> {
        if replies.is_empty() {
            return Err(Error::Required("reply"));
        }
        for (prompt, reply) in &replies {
            if prompt.trim().is_empty() || reply.trim().is_empty() {
                return Err(Error::Required("reply"));
            }
        }
        Ok(Self { replies })
    }
}

impl Model for ScriptedModel {
    fn complete(&self, messages: &[Message]) -> Result<String, Error> {
        let prompt = messages
            .iter()
            .rev()
            .find(|message| message.role == Role::User)
            .ok_or(Error::Required("user message"))?;
        self.replies
            .iter()
            .find(|(expected, _)| expected == &prompt.content)
            .map(|(_, reply)| reply.clone())
            .ok_or(Error::UnknownPrompt)
    }
}

/// Build an OpenAI-compatible chat request body.
///
/// The application sends the JSON. This crate does not.
pub fn openai_chat_body(model: &str, messages: &[Message]) -> Result<String, Error> {
    if model.trim().is_empty() {
        return Err(Error::Required("model"));
    }
    if messages.is_empty() {
        return Err(Error::Required("message"));
    }
    let mut body = format!("{{\"model\":{},\"messages\":[", json_string(model));
    for (index, message) in messages.iter().enumerate() {
        if index > 0 {
            body.push(',');
        }
        body.push_str("{\"role\":");
        body.push_str(&json_string(message.role.as_str()));
        body.push_str(",\"content\":");
        body.push_str(&json_string(&message.content));
        body.push('}');
    }
    body.push_str("]}");
    Ok(body)
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(ch))),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}
