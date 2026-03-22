# atomic-wait-wasm

[atomic-wait](https://crates.io/crates/atomic-wait) v1.1.0 のフォーク。wasm32 バックエンドを追加。

## upstream との差分

- `src/wasm32.rs`: spin-wait フォールバック実装（`core::arch::wasm32` の atomic wait/notify が stable Rust 未対応のため）
- `src/lib.rs`: `#[cfg(target_arch = "wasm32")]` の platform 追加

## 用途

[faer](https://crates.io/crates/faer) の rayon feature が依存する spindle → atomic-wait チェーンを WASM で動作させるためのパッチ。

`stdarch_wasm_atomic_wait` が stable に入れば、spin-wait を native `memory.atomic.wait32/notify` に切り替え可能。
