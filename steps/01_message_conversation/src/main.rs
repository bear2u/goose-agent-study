//! Sample Step 1: Message & Conversation
//!
//! goose의 대화 메시지 구조를 학습하는 예제입니다.
//!
//! 실행: cargo run -p step01_message_conversation
//! 또는: cd sample/steps/01_message_conversation && cargo run
//!
//! 테스트: cargo test -p step01_message_conversation
//! 또는: cd sample/steps/01_message_conversation && cargo test

use goose::conversation::message::Message;
use goose::conversation::Conversation;
use rmcp::model::Role;

fn main() {
    println!("=== Step 1: Message & Conversation ===\n");

    // 1. User 메시지 생성
    let user_msg = Message::user().with_text("안녕하세요! goose를 공부하고 있어요.");
    println!("[User] {}", user_msg.as_concat_text());

    // 2. Assistant 메시지 생성
    let assistant_msg =
        Message::assistant().with_text("반갑습니다! Message와 Conversation 구조를 이해하시면 됩니다.");
    println!("[Assistant] {}\n", assistant_msg.as_concat_text());

    // 3. Conversation 생성 및 메시지 추가
    let mut conversation = Conversation::new_unvalidated(vec![
        user_msg.clone(),
        assistant_msg.clone(),
    ]);

    println!("Conversation 길이: {}", conversation.len());

    // 4. 추가 메시지 push
    let follow_up = Message::user().with_text(" Conversation의 push()도 테스트해볼게요.");
    conversation.push(follow_up);
    println!("push 후 길이: {}\n", conversation.len());

    // 5. 대화 내용 순회
    println!("--- 대화 내용 ---");
    for (i, msg) in conversation.iter().enumerate() {
        let role = match msg.role {
            Role::User => "User",
            Role::Assistant => "Assistant",
            Role::System => "System",
        };
        println!("  [{}] {}: {}", i + 1, role, msg.as_concat_text());
    }

    println!("\n=== 완료 ===");
}
