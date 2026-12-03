use crate::error::Error;
use crate::model::{Message, Model, Role};

/// Limits checked before a message is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Maximum characters in one user message.
    pub max_chars: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self { max_chars: 4_000 }
    }
}

/// A conversation and the checks around it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conversation {
    messages: Vec<Message>,
    limits: Limits,
    blocked: Vec<String>,
    max_turns: usize,
}

impl Conversation {
    /// Start a conversation.
    ///
    /// `max_turns` is the number of user and assistant messages kept after the
    /// optional system message. It must be at least 1.
    pub fn new(system: Option<&str>, limits: Limits, max_turns: usize) -> Result<Self, Error> {
        if limits.max_chars == 0 || max_turns == 0 {
            return Err(Error::AllowanceZero);
        }
        let mut messages = Vec::new();
        if let Some(system) = system {
            messages.push(Message::new(Role::System, system)?);
        }
        Ok(Self {
            messages,
            limits,
            blocked: Vec::new(),
            max_turns,
        })
    }

    /// Block a phrase. Matching ignores case.
    pub fn block(&mut self, phrase: &str) -> Result<&mut Self, Error> {
        let phrase = phrase.trim();
        if phrase.is_empty() {
            return Err(Error::Required("phrase"));
        }
        self.blocked.push(phrase.to_lowercase());
        Ok(self)
    }

    /// Stored messages, including the system message.
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// Check the text, store it, ask the model, and store the reply.
    pub fn ask(&mut self, model: &impl Model, input: &str) -> Result<String, Error> {
        self.check(input)?;
        self.messages.push(Message::new(Role::User, input)?);
        let reply = model.complete(&self.messages)?;
        if reply.trim().is_empty() {
            self.messages.pop();
            return Err(Error::Required("reply"));
        }
        self.messages
            .push(Message::new(Role::Assistant, reply.clone())?);
        self.trim();
        Ok(reply)
    }

    fn check(&self, input: &str) -> Result<(), Error> {
        if input.trim().is_empty() {
            return Err(Error::Required("message"));
        }
        if input.chars().count() > self.limits.max_chars {
            return Err(Error::TooLong(self.limits.max_chars));
        }
        let lower = input.to_lowercase();
        if self.blocked.iter().any(|phrase| lower.contains(phrase)) {
            return Err(Error::Blocked);
        }
        Ok(())
    }

    fn trim(&mut self) {
        let system = if self
            .messages
            .first()
            .is_some_and(|message| message.role == Role::System)
        {
            1
        } else {
            0
        };
        let turns = self.messages.len().saturating_sub(system);
        if turns > self.max_turns {
            let remove = turns - self.max_turns;
            self.messages.drain(system..system + remove);
        }
    }
}

/// A count of messages allowed for each client until [`Window::reset`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    allowance: u32,
    used: Vec<(String, u32)>,
}

impl Window {
    /// Allow each client this many messages.
    pub fn new(allowance: u32) -> Result<Self, Error> {
        if allowance == 0 {
            return Err(Error::AllowanceZero);
        }
        Ok(Self {
            allowance,
            used: Vec::new(),
        })
    }

    /// Record one message for a client.
    pub fn allow(&mut self, client: &str) -> Result<(), Error> {
        let client = client.trim();
        if client.is_empty() {
            return Err(Error::Required("client"));
        }
        if let Some((_, count)) = self.used.iter_mut().find(|(name, _)| name == client) {
            if *count >= self.allowance {
                return Err(Error::RateLimited(client.to_owned()));
            }
            *count += 1;
            return Ok(());
        }
        self.used.push((client.to_owned(), 1));
        Ok(())
    }

    /// Start the counts again.
    pub fn reset(&mut self) {
        self.used.clear();
    }
}
