//! Step 0: Rust 기본 - 설치 및 실행 확인
//!
//! goose 학습을 위한 사전 준비입니다.
//! 이 프로젝트는 goose에 의존하지 않습니다.
//!
//! 실행: cargo run
//! 테스트: cargo test

fn main() {
    println!("=== Step 0: Rust 기본 확인 ===\n");
    println!("Rust 환경이 정상입니다!");
    println!("- cargo run: 실행 완료");
    println!("- 이제 Step 1 (Message & Conversation)으로 진행하세요.");
}

#[cfg(test)]
mod tests {
    #[test]
    fn step00_rust_works() {
        assert!(true, "Rust 테스트 환경 정상");
    }

    #[test]
    fn step00_basic_math() {
        assert_eq!(2 + 2, 4);
    }
}
