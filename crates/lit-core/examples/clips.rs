//! Prints every voice clip as JSON, for `scripts/voice`.

fn main() {
    let clips = lit_core::voice::clips();
    println!("{}", serde_json::to_string(&clips).expect("plain text"));
}
