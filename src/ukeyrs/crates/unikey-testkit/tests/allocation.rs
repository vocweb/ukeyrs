//! セッション作成後のキーループで割り当てが発生しないことを検証します。
//! Kiểm tra vòng lặp phím sau khi tạo phiên không phát sinh cấp phát.

use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

use unikey_core::{KeyInput, Session, TypingConfig};

static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static DEALLOCS: AtomicUsize = AtomicUsize::new(0);

struct CountingAllocator;

// テスト内だけで全ヒープ割り当てを数える計測用アロケータです。
// Allocator đo lường chỉ đếm mọi cấp phát heap trong kiểm thử này.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        // 安全性: layout は GlobalAlloc 契約に従い呼び出し元が検証します。
        // An toàn: layout được nơi gọi bảo đảm theo hợp đồng GlobalAlloc.
        unsafe { System.alloc(layout) }
    }

    // 安全性: ptr と layout は対応する割り当てから来ています。
    // An toàn: ptr và layout đến từ lần cấp phát tương ứng.
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        DEALLOCS.fetch_add(1, Ordering::Relaxed);
        // 安全性: ptr と layout は対応する割り当てから来ています。
        // An toàn: ptr và layout đến từ lần cấp phát tương ứng.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL_ALLOCATOR: CountingAllocator = CountingAllocator;

#[test]
fn key_loop_does_not_allocate_after_session_init() {
    let config = TypingConfig::default();
    let mut keys: Vec<KeyInput> = "dduocwj tieengs Vieejt! hoas hoaf aaa tieengs, quwas "
        .chars()
        .map(KeyInput::Char)
        .collect();
    keys.push(KeyInput::Backspace);
    keys.push(KeyInput::Backspace);
    let base_len = keys.len();
    keys.resize(base_len * 200, KeyInput::Char(' '));
    let mut session = Session::new(config);
    // 初回呼び出しの遅延初期化を計測前に済ませます。
    // Hoàn tất khởi tạo trễ của lời gọi đầu tiên trước khi đo.
    for key in keys.iter().take(20) {
        let out = session.process_key(*key);
        black_box(&out);
    }
    let mut output_len = 0_usize;
    ALLOCS.store(0, Ordering::SeqCst);
    DEALLOCS.store(0, Ordering::SeqCst);
    for key in &keys {
        let out = session.process_key(*key);
        output_len += out.text.len();
        black_box(&out);
    }
    let allocations = ALLOCS.load(Ordering::SeqCst);
    let deallocations = DEALLOCS.load(Ordering::SeqCst);
    assert_eq!(allocations, 0, "key loop must not allocate");
    assert_eq!(deallocations, 0, "key loop must not deallocate");
    assert!(output_len > 0);
}
