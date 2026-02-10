# Step 1: Message & Conversation

## 학습 목표

- goose의 대화 메시지 구조(Message, MessageContent) 이해
- Conversation의 역할과 사용법 파악
- Role(User/Assistant/System) 구분

## 참조 소스

| 파일 | 내용 |
|------|------|
| [crates/goose/src/conversation/message.rs](../../../crates/goose/src/conversation/message.rs) | Message, MessageContent, Role |
| [crates/goose/src/conversation/mod.rs](../../../crates/goose/src/conversation/mod.rs) | Conversation 타입 |

## 실행

```bash
# 방법 1: step 폴더에서 실행
cd sample/steps/01_message_conversation
cargo run
cargo test

# 방법 2: 프로젝트 루트에서 실행
cargo run -p step01_message_conversation
cargo test -p step01_message_conversation
```

## 체크리스트

- [ ] Message::user(), Message::assistant() 로 메시지 생성
- [ ] with_text()로 텍스트 내용 추가
- [ ] Conversation::new_unvalidated()로 대화 생성
- [ ] conversation.push()로 메시지 추가
- [ ] as_concat_text()로 메시지 텍스트 추출

## 다음 단계

Step 2 (Provider 트레이트)로 진행하세요.
