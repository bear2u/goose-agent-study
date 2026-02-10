//! Step 1 테스트

use goose::conversation::message::Message;
use goose::conversation::Conversation;
use rmcp::model::Role;

#[test]
fn message_create_user() {
    let msg = Message::user().with_text("Hello");
    assert_eq!(msg.role, Role::User);
    assert_eq!(msg.as_concat_text(), "Hello");
}

#[test]
fn message_create_assistant() {
    let msg = Message::assistant().with_text("Hi there!");
    assert_eq!(msg.role, Role::Assistant);
    assert_eq!(msg.as_concat_text(), "Hi there!");
}

#[test]
fn conversation_basic() {
    let conv = Conversation::new_unvalidated(vec![
        Message::user().with_text("Hi"),
        Message::assistant().with_text("Hello!"),
    ]);
    assert_eq!(conv.len(), 2);
    assert_eq!(conv.messages()[0].as_concat_text(), "Hi");
    assert_eq!(conv.messages()[1].as_concat_text(), "Hello!");
}

#[test]
fn conversation_push() {
    let mut conv = Conversation::new_unvalidated(vec![Message::user().with_text("First")]);
    conv.push(Message::assistant().with_text("Second"));
    conv.push(Message::user().with_text("Third"));
    assert_eq!(conv.len(), 3);
}

#[test]
fn conversation_empty() {
    let conv = Conversation::empty();
    assert!(conv.is_empty());
    assert_eq!(conv.len(), 0);
}
