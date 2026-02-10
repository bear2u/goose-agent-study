# Goose 학습 경로 - 참조 소스 요약

README.md에 전체 계획이 통합되어 있습니다. 이 문서는 각 Step의 **참조 소스 경로**를 빠르게 찾기 위한 요약입니다.

---

## Step 0: Rust 기본

- goose 의존 없음
- `sample/steps/00_rust_basics/`

---

## Step 1: Message & Conversation

| 참조 | 경로 |
|------|------|
| Message, MessageContent, Role | `crates/goose/src/conversation/message.rs` |
| Conversation | `crates/goose/src/conversation/mod.rs` |

---

## Step 2: Provider 트레이트

| 참조 | 경로 |
|------|------|
| Provider trait | `crates/goose/src/providers/base.rs` |
| Mock 구현 | `crates/goose/src/providers/testprovider.rs` |

---

## Step 3: 단순 Chat Loop

| 참조 | 경로 |
|------|------|
| Ollama (로컬 LLM) | `crates/goose/src/providers/ollama.rs` |

---

## Step 4: Tool 정의

| 참조 | 경로 |
|------|------|
| rmcp Tool | `rmcp` crate, goose-mcp developer 도구 |

---

## Step 5: Tool 실행 + Agent Loop

| 참조 | 경로 |
|------|------|
| Agent 루프 | `crates/goose/src/agents/agent.rs` |
| reply_internal, dispatch_tool_call | 위 파일 내 |

---

## Step 6: Recipe

| 참조 | 경로 |
|------|------|
| Recipe 구조체 | `crates/goose/src/recipe/mod.rs` |
| 템플릿 치환 | `crates/goose/src/recipe/template_recipe.rs` |

---

## Step 7: Extension

| 참조 | 경로 |
|------|------|
| Extension 정의 | `crates/goose/src/agents/extension.rs` |
| MCP 확장 | `crates/goose-mcp/` |
