//! コアと C ABI のレイテンシ・割り当て数を計測します。
//! Đo độ trễ và số lần cấp phát của lõi và C ABI.

use std::alloc::{GlobalAlloc, Layout, System};
use std::fs;
use std::hint::black_box;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use unikey_core::{Charset, KeyInput, MAX_MACROS, MacroTable, Session, TypingConfig, TypingMethod};

static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static DEALLOCS: AtomicUsize = AtomicUsize::new(0);

struct CountingAllocator;

// 全ヒープ割り当てを数えるため、標準アロケータへ委譲する計測用実装です。
// Triển khai đo lường ủy quyền cho allocator chuẩn để đếm mọi cấp phát heap.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        // 安全性: layout は呼び出し元が GlobalAlloc 契約で有効にしています。
        // An toàn: layout hợp lệ theo hợp đồng GlobalAlloc của nơi gọi.
        unsafe { System.alloc(layout) }
    }

    // 安全性: layout は GlobalAlloc 契約に従い呼び出し元が検証します。
    // An toàn: layout được nơi gọi bảo đảm theo hợp đồng GlobalAlloc.
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        // 安全性: layout は呼び出し元が GlobalAlloc 契約で有効にしています。
        // An toàn: layout hợp lệ theo hợp đồng GlobalAlloc của nơi gọi.
        unsafe { System.alloc_zeroed(layout) }
    }

    // 安全性: ptr と layout は対応する割り当てから来ています。
    // An toàn: ptr và layout đến từ lần cấp phát tương ứng.
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        DEALLOCS.fetch_add(1, Ordering::Relaxed);
        // 安全性: ptr と layout は対応する割り当てから来ています。
        // An toàn: ptr và layout đến từ lần cấp phát tương ứng.
        unsafe { System.dealloc(ptr, layout) }
    }

    // 安全性: ptr, layout と new_size は GlobalAlloc 契約を満たします。
    // An toàn: ptr, layout và new_size thỏa hợp đồng GlobalAlloc.
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        DEALLOCS.fetch_add(1, Ordering::Relaxed);
        // 安全性: ptr, layout と new_size は呼び出し元の GlobalAlloc 契約を満たします。
        // An toàn: ptr, layout và new_size thỏa hợp đồng GlobalAlloc của nơi gọi.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL_ALLOCATOR: CountingAllocator = CountingAllocator;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FfiConfig {
    struct_size: u32,
    schema_version: u32,
    method: u32,
    modern_style: u32,
    free_marking: u32,
    spell_check: u32,
    auto_restore: u32,
    viet_key: u32,
    charset: u32,
    revision: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FfiHandle {
    opaque: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FfiOutcome {
    outcome: u32,
    flags: u32,
    limit_reason: u32,
    reserved: u32,
}

// 安全性: シンボルは unikey-ffi が C ABI v1 として公開し、レイアウトは C ハーネスで検証済みです。
// An toàn: ký hiệu do unikey-ffi xuất theo C ABI v1, bố cục được bộ kiểm thử C xác nhận.
unsafe extern "C" {
    safe fn unikey_session_create(config: *const FfiConfig, out_handle: *mut FfiHandle) -> i32;
    safe fn unikey_session_destroy(handle: FfiHandle) -> i32;
    safe fn unikey_session_reset(handle: FfiHandle) -> i32;
    safe fn unikey_session_process_char(
        handle: FfiHandle,
        codepoint: u32,
        out_outcome: *mut FfiOutcome,
    ) -> i32;
    safe fn unikey_session_process_backspace(
        handle: FfiHandle,
        out_outcome: *mut FfiOutcome,
    ) -> i32;
}

fn ffi_config(method: TypingMethod) -> FfiConfig {
    FfiConfig {
        struct_size: core::mem::size_of::<FfiConfig>() as u32,
        schema_version: 1,
        method: method.as_abi(),
        modern_style: 1,
        free_marking: 1,
        spell_check: 1,
        auto_restore: 0,
        viet_key: 1,
        charset: 1,
        revision: 1,
    }
}

fn build_script(vni: bool) -> Vec<KeyInput> {
    let words: &[&str] = match vni {
        false => &[
            "dduocwj ",
            "tieengs ",
            "Vieejt! ",
            "hoas ",
            "hoaf ",
            "aaa ",
            "quwas ",
            "truowngf ",
            "khuyus ",
            "tieengs",
        ],
        true => &[
            "d9u0c75 ",
            "tie6ng1 ",
            "Vie6t5! ",
            "hoa1 ",
            "hoa2 ",
            "tie6ng1123 ",
            "qu7a1 ",
            "truo7ng2 ",
            "khuy3 ",
            "tie6ng1",
        ],
    };
    let mut tokens = Vec::with_capacity(80_000);
    let mut repeat = 0_usize;
    while tokens.len() < 50_000 {
        for (index, word) in words.iter().enumerate() {
            for ch in word.chars() {
                tokens.push(KeyInput::Char(ch));
            }
            if index == 1 {
                tokens.push(KeyInput::Backspace);
                tokens.push(KeyInput::Backspace);
                for ch in "engs ".chars() {
                    tokens.push(KeyInput::Char(ch));
                }
            }
            if index == 9 {
                tokens.push(KeyInput::Char('!'));
                tokens.push(KeyInput::Backspace);
                tokens.push(KeyInput::Char(' '));
            }
        }
        repeat += 1;
        if repeat > 2000 {
            break;
        }
    }
    tokens
}

fn percentile(sorted: &[u64], pct: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let index = (sorted.len() as u128 * pct as u128)
        .div_ceil(100)
        .saturating_sub(1)
        .min(sorted.len() as u128 - 1) as usize;
    sorted[index]
}

struct Stat {
    keys: usize,
    p50: u64,
    p95: u64,
    p99: u64,
    max: u64,
    mean: f64,
    allocations: usize,
    deallocations: usize,
}

impl Stat {
    fn from_samples(mut samples: Vec<u64>, allocations: usize, deallocations: usize) -> Self {
        let keys = samples.len();
        samples.sort_unstable();
        let sum: u128 = samples.iter().map(|value| *value as u128).sum();
        Self {
            keys,
            p50: percentile(&samples, 50),
            p95: percentile(&samples, 95),
            p99: percentile(&samples, 99),
            max: samples.last().copied().unwrap_or(0),
            mean: if keys == 0 {
                0.0
            } else {
                sum as f64 / keys as f64
            },
            allocations,
            deallocations,
        }
    }

    fn us(value: u64) -> f64 {
        value as f64 / 1000.0
    }
}

/// 復元・旧文字集合・満杯の省略入力表を同時に使う最も重い構成です。
/// Cấu hình nặng nhất: tự khôi phục, bảng mã cũ và bảng gõ tắt đầy.
fn extended_session() -> Session {
    let mut session = Session::new(TypingConfig {
        charset: Charset::Viqr,
        auto_restore: true,
        ..TypingConfig::default()
    });
    let keys: Vec<String> = (0..MAX_MACROS).map(|index| format!("zz{index}")).collect();
    let table = MacroTable::new(keys.iter().map(|key| (key.as_str(), "Việt Nam")));
    session.set_macros(table.unwrap_or_default());
    session
}

fn measure_core(create: impl Fn() -> Session, keys: &[KeyInput]) -> Stat {
    // ウォームアップを計測前に済ませ、計測区間の割り当てを数えます。
    // Chạy làm nóng trước khi đo và đếm cấp phát trong đoạn đo.
    let mut warm = create();
    for key in keys.iter().take(200) {
        let out = warm.process_key(*key);
        black_box(&out);
    }
    drop(warm);
    let mut session = create();
    let mut samples = Vec::with_capacity(keys.len());
    ALLOCS.store(0, Ordering::SeqCst);
    DEALLOCS.store(0, Ordering::SeqCst);
    for key in keys {
        let started = Instant::now();
        let output = session.process_key(*key);
        let elapsed = started.elapsed().as_nanos() as u64;
        black_box(&output);
        samples.push(elapsed);
    }
    let allocations = ALLOCS.load(Ordering::SeqCst);
    let deallocations = DEALLOCS.load(Ordering::SeqCst);
    Stat::from_samples(samples, allocations, deallocations)
}

fn measure_ffi(config: FfiConfig, keys: &[KeyInput]) -> (Stat, i32) {
    let mut handle = FfiHandle::default();
    let create_status = unikey_session_create(&config, &mut handle);
    if create_status != 0 {
        return (Stat::from_samples(Vec::new(), 0, 0), create_status);
    }
    let mut samples = Vec::with_capacity(keys.len());
    let mut outcome = FfiOutcome::default();
    // C ABI の初回呼び出しで遅延初期化されるランタイム要素を初期化済みにします。
    // Khởi tạo sẵn phần tử runtime được khởi tạo trễ ở lời gọi C ABI đầu tiên.
    let _ = unikey_session_process_char(handle, 'a' as u32, &mut outcome);
    let _ = unikey_session_reset(handle);
    ALLOCS.store(0, Ordering::SeqCst);
    DEALLOCS.store(0, Ordering::SeqCst);
    let mut last_status = 0_i32;
    for key in keys {
        let started = Instant::now();
        let status = match key {
            KeyInput::Char(ch) => unikey_session_process_char(handle, *ch as u32, &mut outcome),
            KeyInput::Backspace => unikey_session_process_backspace(handle, &mut outcome),
        };
        let elapsed = started.elapsed().as_nanos() as u64;
        last_status = status;
        black_box(&outcome);
        samples.push(elapsed);
    }
    let allocations = ALLOCS.load(Ordering::SeqCst);
    let deallocations = DEALLOCS.load(Ordering::SeqCst);
    let destroy_status = unikey_session_destroy(handle);
    if destroy_status != 0 && last_status == 0 {
        last_status = destroy_status;
    }
    (
        Stat::from_samples(samples, allocations, deallocations),
        last_status,
    )
}

fn measure_overhead(iterations: usize) -> Stat {
    let mut samples = Vec::with_capacity(iterations);
    ALLOCS.store(0, Ordering::SeqCst);
    DEALLOCS.store(0, Ordering::SeqCst);
    for _ in 0..iterations {
        let started = Instant::now();
        black_box(started.elapsed().as_nanos());
        let elapsed = started.elapsed().as_nanos() as u64;
        samples.push(elapsed);
    }
    let allocations = ALLOCS.load(Ordering::SeqCst);
    let deallocations = DEALLOCS.load(Ordering::SeqCst);
    Stat::from_samples(samples, allocations, deallocations)
}

fn parse_out_arg() -> Result<Option<PathBuf>, String> {
    let mut iter = std::env::args().skip(1);
    let mut out = None;
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--out" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --out".to_string())?;
                out = Some(PathBuf::from(value));
            }
            other => return Err(format!("unknown argument `{other}`")),
        }
    }
    Ok(out)
}

fn main() -> ExitCode {
    // unikey-ffi クレートをリンクし、C ABI シンボルを解決可能にします。
    // Liên kết crate unikey-ffi để các ký hiệu C ABI có thể được phân giải.
    let _ = black_box(unikey_ffi::unikey_abi_version());
    let out = match parse_out_arg() {
        Ok(out) => out,
        Err(err) => {
            eprintln!("bench: {err}");
            return ExitCode::FAILURE;
        }
    };
    let overhead = measure_overhead(20_000);
    let telex_keys = build_script(false);
    let vni_keys = build_script(true);
    let telex_config = TypingConfig::default();
    let vni_config = TypingConfig {
        method: TypingMethod::Vni,
        ..TypingConfig::default()
    };
    let telex = measure_core(|| Session::new(telex_config), &telex_keys);
    let vni = measure_core(|| Session::new(vni_config), &vni_keys);
    let extended = measure_core(extended_session, &telex_keys);
    let (ffi_telex, ffi_telex_status) = measure_ffi(ffi_config(TypingMethod::Telex), &telex_keys);
    let (ffi_vni, ffi_vni_status) = measure_ffi(ffi_config(TypingMethod::Vni), &vni_keys);
    let target_ns = 100_000_u64;
    let core_ok = telex.p99 < target_ns
        && vni.p99 < target_ns
        && extended.p99 < target_ns
        && telex.allocations == 0
        && vni.allocations == 0
        && extended.allocations == 0;
    let ffi_ok = ffi_telex_status == 0 && ffi_vni_status == 0;
    let report = serde_json::json!({
        "schema_version": 1,
        "build_profile": if cfg!(debug_assertions) { "debug" } else { "release" },
        "target": {"p99_ns": target_ns, "unit": "nanoseconds_per_key"},
        "measurement_overhead": {
            "keys": overhead.keys,
            "p50_ns": overhead.p50,
            "p95_ns": overhead.p95,
            "p99_ns": overhead.p99,
            "allocations": overhead.allocations,
        },
        "core": {
            "telex": {
                "keys": telex.keys,
                "p50_us": Stat::us(telex.p50),
                "p95_us": Stat::us(telex.p95),
                "p99_us": Stat::us(telex.p99),
                "max_us": Stat::us(telex.max),
                "mean_us": telex.mean / 1000.0,
                "allocations_after_init": telex.allocations,
                "deallocations_after_init": telex.deallocations,
                "passed": telex.p99 < target_ns && telex.allocations == 0,
            },
            "vni": {
                "keys": vni.keys,
                "p50_us": Stat::us(vni.p50),
                "p95_us": Stat::us(vni.p95),
                "p99_us": Stat::us(vni.p99),
                "max_us": Stat::us(vni.max),
                "mean_us": vni.mean / 1000.0,
                "allocations_after_init": vni.allocations,
                "deallocations_after_init": vni.deallocations,
                "passed": vni.p99 < target_ns && vni.allocations == 0,
            },
            "extended": {
                "keys": extended.keys,
                "p50_us": Stat::us(extended.p50),
                "p95_us": Stat::us(extended.p95),
                "p99_us": Stat::us(extended.p99),
                "max_us": Stat::us(extended.max),
                "mean_us": extended.mean / 1000.0,
                "allocations_after_init": extended.allocations,
                "deallocations_after_init": extended.deallocations,
                "passed": extended.p99 < target_ns && extended.allocations == 0,
            },
        },
        "ffi": {
            "telex": {
                "keys": ffi_telex.keys,
                "status": ffi_telex_status,
                "p50_us": Stat::us(ffi_telex.p50),
                "p95_us": Stat::us(ffi_telex.p95),
                "p99_us": Stat::us(ffi_telex.p99),
                "allocations_after_init": ffi_telex.allocations,
            },
            "vni": {
                "keys": ffi_vni.keys,
                "status": ffi_vni_status,
                "p50_us": Stat::us(ffi_vni.p50),
                "p95_us": Stat::us(ffi_vni.p95),
                "p99_us": Stat::us(ffi_vni.p99),
                "allocations_after_init": ffi_vni.allocations,
            },
        },
        "display": {
            "measured": false,
            "reason": "M1 core benchmark excludes host application display latency; measured in M2/M3 integration rigs",
        },
        "passed": core_ok && ffi_ok,
    });
    if let Some(out) = &out {
        if let Some(parent) = out.parent()
            && let Err(err) = fs::create_dir_all(parent)
        {
            eprintln!("bench: create output dir: {err}");
            return ExitCode::FAILURE;
        }
        let text = match serde_json::to_string_pretty(&report) {
            Ok(text) => text,
            Err(err) => {
                eprintln!("bench: serialize report: {err}");
                return ExitCode::FAILURE;
            }
        };
        if let Err(err) = fs::write(out, format!("{text}\n")) {
            eprintln!("bench: write report: {err}");
            return ExitCode::FAILURE;
        }
    }
    println!(
        "bench core telex p50={:.3}us p95={:.3}us p99={:.3}us alloc={} | vni p50={:.3}us p95={:.3}us p99={:.3}us alloc={} | extended p99={:.3}us alloc={} | overhead_p99={:.3}us | ffi telex_p99={:.3}us vni_p99={:.3}us",
        Stat::us(telex.p50),
        Stat::us(telex.p95),
        Stat::us(telex.p99),
        telex.allocations,
        Stat::us(vni.p50),
        Stat::us(vni.p95),
        Stat::us(vni.p99),
        vni.allocations,
        Stat::us(extended.p99),
        extended.allocations,
        Stat::us(overhead.p99),
        Stat::us(ffi_telex.p99),
        Stat::us(ffi_vni.p99)
    );
    if core_ok && ffi_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
