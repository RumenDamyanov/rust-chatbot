use crate::{
    Conversation, EchoModel, Error, Limits, Message, Model, Role, ScriptedModel, Window,
    openai_chat_body,
};

struct Fixed(&'static str);

impl Model for Fixed {
    fn complete(&self, _messages: &[Message]) -> Result<String, Error> {
        Ok(self.0.to_owned())
    }
}

#[test]
fn echo_and_script_answer() {
    let mut conversation =
        Conversation::new(Some("Be brief."), Limits { max_chars: 20 }, 4).unwrap();
    conversation.block("secret").unwrap();
    let echo = conversation.ask(&EchoModel, "Hello").unwrap();
    assert_eq!(echo, "Hello");
    let script = ScriptedModel::new(vec![("Hello".into(), "Hi".into())]).unwrap();
    assert_eq!(conversation.ask(&script, "Hello").unwrap(), "Hi");
    assert!(
        conversation
            .messages()
            .iter()
            .any(|message| message.role == Role::System)
    );
    assert_eq!(
        ScriptedModel::new(vec![("Nope".into(), "Hi".into())])
            .unwrap()
            .complete(conversation.messages()),
        Err(Error::UnknownPrompt)
    );
}

#[test]
fn trims_old_turns_and_rejects_a_blank_reply() {
    let mut conversation = Conversation::new(None, Limits::default(), 2).unwrap();
    conversation.ask(&Fixed("One"), "A").unwrap();
    conversation.ask(&Fixed("Two"), "B").unwrap();
    let contents: Vec<_> = conversation
        .messages()
        .iter()
        .map(|message| message.content.as_str())
        .collect();
    assert_eq!(contents, ["B", "Two"]);
    assert_eq!(
        conversation.ask(&Fixed("  "), "C"),
        Err(Error::Required("reply"))
    );
    assert_eq!(conversation.messages().len(), 2);
}

#[test]
fn checks_messages_and_counts_clients() {
    assert_eq!(
        Conversation::new(Some(" "), Limits::default(), 2),
        Err(Error::Required("message"))
    );
    assert_eq!(
        Conversation::new(None, Limits { max_chars: 0 }, 2),
        Err(Error::AllowanceZero)
    );
    assert_eq!(
        Conversation::new(None, Limits::default(), 0),
        Err(Error::AllowanceZero)
    );
    let mut conversation = Conversation::new(None, Limits { max_chars: 3 }, 2).unwrap();
    assert_eq!(conversation.block(" "), Err(Error::Required("phrase")));
    conversation.block("Bad").unwrap();
    assert_eq!(
        conversation.ask(&EchoModel, " "),
        Err(Error::Required("message"))
    );
    assert_eq!(conversation.ask(&EchoModel, "abcd"), Err(Error::TooLong(3)));
    assert_eq!(conversation.ask(&EchoModel, "bad"), Err(Error::Blocked));
    assert_eq!(
        Message::new(Role::Assistant, " "),
        Err(Error::Required("message"))
    );
    assert_eq!(
        EchoModel.complete(&[]),
        Err(Error::Required("user message"))
    );
    assert_eq!(ScriptedModel::new(vec![]), Err(Error::Required("reply")));
    assert_eq!(
        ScriptedModel::new(vec![(" ".into(), "Hi".into())]),
        Err(Error::Required("reply"))
    );
    assert_eq!(
        ScriptedModel::new(vec![("Hi".into(), " ".into())]),
        Err(Error::Required("reply"))
    );
    assert_eq!(
        ScriptedModel::new(vec![("Hi".into(), "There".into())])
            .unwrap()
            .complete(&[]),
        Err(Error::Required("user message"))
    );

    assert_eq!(Window::new(0), Err(Error::AllowanceZero));
    let mut window = Window::new(2).unwrap();
    assert_eq!(window.allow(" "), Err(Error::Required("client")));
    window.allow("ada").unwrap();
    window.allow("ada").unwrap();
    assert_eq!(window.allow("ada"), Err(Error::RateLimited("ada".into())));
    window.reset();
    window.allow("ada").unwrap();
    assert!(Error::Blocked.to_string().contains("blocked"));
    assert!(Error::UnknownPrompt.to_string().contains("scripted"));
}

#[test]
fn builds_an_openai_request_body() {
    let messages = vec![
        Message::new(Role::System, "Be brief.").unwrap(),
        Message::new(Role::User, "Hello \"world\" \\\n\r\u{1}").unwrap(),
        Message::new(Role::Assistant, "Hi").unwrap(),
    ];
    let body = openai_chat_body("gpt-test", &messages).unwrap();
    assert!(body.contains("\"role\":\"system\""));
    assert!(body.contains("\"role\":\"user\""));
    assert!(body.contains("\\\""));
    assert!(body.contains("\\\\"));
    assert!(body.contains("\\n"));
    assert!(body.contains("\\r"));
    assert!(body.contains("\\u0001"));
    assert_eq!(
        openai_chat_body(" ", &messages),
        Err(Error::Required("model"))
    );
    assert_eq!(
        openai_chat_body("gpt-test", &[]),
        Err(Error::Required("message"))
    );
}
