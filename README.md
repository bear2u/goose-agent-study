# Goose Agent Study - 학습용 가이드

goose 에이전트 프레임워크를 바닥부터 이해하기 위한 학습 자료입니다. 각 Step은 독립 실행 가능한 폴더입니다.

**Repository**: [bear2u/goose-agent-study](https://github.com/bear2u/goose-agent-study)

이 저장소는 [block/goose](https://github.com/block/goose)를 참조하여 학습합니다. Step 1~7은 goose 크레이트를 git 의존성으로 사용합니다.

---

## 목표

- goose의 핵심 컴포넌트를 **의존성 순서**대로 단계별 학습
- 각 Step 폴더에서 `cargo run`, `cargo test`로 직접 실행 및 검증
- 바닥부터 구현해보며 에이전트 아키텍처 이해

---

## 학습 계획 - 전체 흐름

```mermaid
flowchart TD
    subgraph prep [준비]
        Step0[Step 0: Rust 기본]
    end

    subgraph foundations [기초]
        Step1[Step 1: Message & Conversation]
        Step2[Step 2: Provider 트레이트]
    end

    subgraph core [핵심]
        Step3[Step 3: 단순 Chat Loop]
        Step4[Step 4: Tool 정의]
        Step5[Step 5: Tool 실행 + Agent Loop]
    end

    subgraph advanced [고급]
        Step6[Step 6: Recipe]
        Step7[Step 7: Extension]
    end

    Step0 --> Step1 --> Step2 --> Step3 --> Step4 --> Step5 --> Step6 --> Step7
```

| Step | 주제 | 학습 내용 | 소요 | goose 의존 |
|------|------|----------|------|------------|
| 0 | Rust 설치 및 실행 기본 | rustup, cargo run/test, 프로젝트 구조 | 20분 | 없음 |
| 1 | Message & Conversation | 대화 메시지 구조, Role, Content, Conversation | 30분 | 있음 |
| 2 | Provider 트레이트 | LLM 추상화, complete_with_model, Mock 구현 | 1시간 | 있음 |
| 3 | 단순 Chat Loop | system + user → LLM → 응답 (Ollama 등) | 1시간 | 있음 |
| 4 | Tool 정의 | rmcp Tool 스키마, 파라미터 정의 | 1시간 | 있음 |
| 5 | Tool 실행 + Agent Loop | 도구 호출 → 실행 → 결과 반환 루프 | 2시간 | 있음 |
| 6 | Recipe | YAML 파싱, 템플릿 치환, parameters | 1시간 | 있음 |
| 7 | Extension | 확장 등록, MCP 클라이언트 | 2시간 | 있음 |

---

## 폴더 구조

```
sample/
├── README.md          # 이 문서 (학습 계획 통합)
├── LEARNING_PATH.md   # Step별 상세 참조 (선택)
└── steps/
    ├── 00_rust_basics/            # Rust 기본 (goose 의존 없음)
    ├── 01_message_conversation/   # Message, Conversation
    ├── 02_provider_trait/
    ├── 03_simple_chat_loop/
    ├── 04_tool_schema/
    ├── 05_tool_execution/
    ├── 06_recipe/
    └── 07_extension/
```

각 Step 폴더는 독립 Rust 프로젝트입니다. 해당 폴더에서 `cargo run`, `cargo test` 실행 가능.

---

## 시작하기

### 1. 환경 준비

```bash
# goose 프로젝트 (Hermit 사용 시)
source bin/activate-hermit
cargo build
```

### 2. Step 0: Rust 기본 (선택)

Rust 설치 및 실행이 처음이라면 먼저 확인하세요.

```bash
cd sample/steps/00_rust_basics
cargo run
cargo test
```

### 3. Step 1부터 순차 진행

```bash
cd sample/steps/01_message_conversation
cargo run
cargo test
```

---

## 실행 명령 요약

| Step | 폴더에서 실행 | 루트에서 실행 |
|------|---------------|----------------|
| 0 | `cd sample/steps/00_rust_basics && cargo run` | `cargo run -p step00_rust_basics` |
| 1 | `cd sample/steps/01_message_conversation && cargo run` | `cargo run -p step01_message_conversation` |
| 2 | `cd sample/steps/02_provider_trait && cargo run` | `cargo run -p step02_provider_trait` |
| 3 | `cd sample/steps/03_simple_chat_loop && cargo run` | `cargo run -p step03_simple_chat_loop` |
| 4 | `cd sample/steps/04_tool_schema && cargo run` | `cargo run -p step04_tool_schema` |
| 5 | `cd sample/steps/05_tool_execution && cargo run` | `cargo run -p step05_tool_execution` |
| 6 | `cd sample/steps/06_recipe && cargo run` | `cargo run -p step06_recipe` |
| 7 | `cd sample/steps/07_extension && cargo run` | `cargo run -p step07_extension` |

테스트: `cargo test` (폴더 내) 또는 `cargo test -p step0X_xxx` (루트)

---

## Step별 상세 계획

### Step 0: Rust 설치 및 실행 기본

**목표**: Step 1 이후 학습을 위한 환경 확인

**내용**:
- Rust 설치 (rustup)
- `cargo run`, `cargo test` 실행
- Cargo.toml, src/main.rs 구조

**특징**: goose에 의존하지 않음. 순수 Rust만 사용.

**참조**: `sample/steps/00_rust_basics/README.md`

---

### Step 1: Message & Conversation

**목표**: goose의 대화 데이터 구조 이해

**핵심 개념**:
- `Role`: User, Assistant, System
- `MessageContent`: Text, ToolRequest, ToolResponse 등
- `Conversation`: Vec<Message> 래퍼, push, messages()

**참조 소스**:
- `crates/goose/src/conversation/message.rs`
- `crates/goose/src/conversation/mod.rs`

**참조**: `sample/steps/01_message_conversation/README.md`

---

### Step 2: Provider 트레이트

**목표**: LLM API 추상화, complete_with_model

**핵심 개념**:
- Provider trait 정의
- complete_with_model 시그니처
- Mock/Test Provider 구현

**참조 소스**:
- `crates/goose/src/providers/base.rs`
- `crates/goose/src/providers/testprovider.rs`

---

### Step 3: 단순 Chat Loop

**목표**: system + user → LLM → 응답

**핵심 개념**:
- Provider를 이용한 단일 턴 대화
- Ollama 등 로컬 LLM (API 키 불필요)

**참조 소스**:
- `crates/goose/src/providers/ollama.rs`

---

### Step 4: Tool 정의

**목표**: rmcp Tool 스키마, 파라미터 정의

**핵심 개념**:
- Tool 구조체
- 스키마 정의 및 파라미터

---

### Step 5: Tool 실행 + Agent Loop

**목표**: 도구 호출 → 실행 → 결과 반환 루프

**핵심 개념**:
- dispatch_tool_call
- tool_result를 conversation에 반영
- 루프 종료 조건 (max_turns, tool 호출 없음)

**참조 소스**:
- `crates/goose/src/agents/agent.rs` (reply_internal, dispatch_tool_call)

---

### Step 6: Recipe

**목표**: YAML 파싱, 템플릿 치환, parameters

**핵심 개념**:
- Recipe 구조체 (title, instructions, prompt, extensions)
- minijinja 템플릿 치환
- parameters 및 default 값

**참조 소스**:
- `crates/goose/src/recipe/mod.rs`
- `crates/goose/src/recipe/template_recipe.rs`

---

### Step 7: Extension

**목표**: 확장 등록, MCP 클라이언트

**핵심 개념**:
- ExtensionConfig
- MCP stdio/HTTP 클라이언트
- 도구 노출 및 호출

**참조 소스**:
- `crates/goose/src/agents/extension.rs`
- `crates/goose-mcp/`

---

## 더 자세한 참조

- 각 Step 폴더의 `README.md`: 해당 단계 상세 설명
- `LEARNING_PATH.md`: Step별 참조 소스 경로 및 요약
