# Step 0: Rust 설치 및 실행 기본

Step 1(Message & Conversation)을 하기 전에 필요한 Rust 기본 이해입니다.

## 학습 목표

- Rust 설치 확인
- `cargo run`, `cargo test` 실행 방법
- 프로젝트 구조 기본 이해

## 1. Rust 설치

### macOS / Linux

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

설치 후 터미널을 재시작하거나:

```bash
source $HOME/.cargo/env
```

### goose 프로젝트 (Hermit 사용 시)

```bash
source bin/activate-hermit
```

## 2. 설치 확인

```bash
rustc --version   # Rust 컴파일러
cargo --version  # Cargo 패키지 매니저
```

## 3. 실행

```bash
# 방법 1: step 폴더에서
cd sample/steps/00_rust_basics
cargo run
cargo test

# 방법 2: 프로젝트 루트에서
cargo run -p step00_rust_basics
cargo test -p step00_rust_basics
```

## 4. Cargo 기본 명령

| 명령 | 설명 |
|------|------|
| `cargo build` | 빌드 (실행 파일 생성) |
| `cargo run` | 빌드 후 실행 |
| `cargo test` | 테스트 실행 |
| `cargo check` | 컴파일만 (바이너리 생성 안 함, 빠름) |

## 5. 프로젝트 구조

```
00_rust_basics/
├── Cargo.toml      # 패키지 설정, 의존성
├── src/
│   └── main.rs     # 진입점
└── tests/          # 통합 테스트 (선택)
```

## 체크리스트

- [ ] `rustc --version`, `cargo --version` 정상 출력
- [ ] `cargo run` 실행 성공
- [ ] `cargo test` 실행 성공

## 다음 단계

Step 1 (Message & Conversation)으로 진행하세요.
