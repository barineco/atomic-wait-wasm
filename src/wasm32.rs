use core::sync::atomic::{AtomicU32, Ordering};

// WASM フォールバック: spin-wait 実装
//
// WebAssembly の memory.atomic.wait32/notify は core::arch::wasm32 経由で
// アクセス可能だが、2026年3月時点で Rust stable では unstable feature gate
// (#77839 stdarch_wasm_atomic_wait) の壁がある。
//
// spindle は wait/wake を Worker 間のスレッド同期に使用するが、
// wasm-bindgen-rayon が SharedArrayBuffer + Web Workers を提供する環境では
// spin-wait でも実用的に動作する（Worker 数が少ない + 短時間の同期のため）。
//
// nightly Rust が利用可能になれば memory.atomic.wait32 に切り替え可能。

#[inline]
pub fn wait(a: &AtomicU32, expected: u32) {
    // spin-wait: 値が変わるまでビジーループ
    let mut spins = 0u32;
    while a.load(Ordering::Acquire) == expected {
        core::hint::spin_loop();
        spins += 1;
        if spins > 1000 {
            // yield 相当: 長時間待機時は CPU を手放す
            // WASM には thread::yield_now() がないため spin_loop で代替
            spins = 0;
        }
    }
}

#[inline]
pub fn wake_one(_ptr: *const AtomicU32) {
    // spin-wait 方式では明示的な wake は不要
    // （待機側が値の変化を自律的に検出する）
}

#[inline]
pub fn wake_all(_ptr: *const AtomicU32) {
    // spin-wait 方式では明示的な wake は不要
}
