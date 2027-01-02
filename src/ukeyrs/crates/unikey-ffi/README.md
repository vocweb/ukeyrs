# unikey-ffi C ABI v1

`unikey-ffi` is the only crate that exposes a C ABI to OS bridges. It links the pure Rust `unikey-core` and exports `include/unikey.h`.

## ABI versions and layout

- `unikey_abi_version()` and `unikey_ffi_abi_version()` return `1`.
- `unikey_config_schema_version()` returns `1`.
- `UnikeyConfig` is 40 bytes, all fields `uint32_t`:
  `struct_size`, `schema_version`, `method`, `modern_style`, `free_marking`,
  `spell_check`, `auto_restore`, `viet_key`, `charset`, `revision`.
  `struct_size` must equal `sizeof(UnikeyConfig)`. Booleans must be 0 or 1.
- `UnikeyConfigSnapshot` is 52 bytes and carries `generation` plus the canonical `UnikeyConfig`.
- `UnikeySessionHandle` is an opaque 8-byte generation/index value.
- `UnikeyBuffer` is `{ uint8_t *ptr; size_t len; size_t cap; }`.
- `UnikeyOutcome` is 16 bytes. `UnikeyEvent` is 24 bytes.

Layouts are asserted both in `tests/c_abi.c` (`_Static_assert`) and in Rust unit/integration tests. Every status code is separated from data and returned as `int32_t`; see `UNIKEY_STATUS_*` in `include/unikey.h`.

## Output ownership

Two output APIs are provided with explicit ownership:

1. `unikey_session_output_copy(handle, buf, cap, &out_len)` copies the UTF-8 output (no NUL terminator) into a caller-provided buffer.
   - `cap < required` returns `UNIKEY_STATUS_BUFFER_TOO_SMALL` and writes the required byte length to `out_len` without a partial copy.
   - `cap >= required` copies `required` bytes and writes `required` to `out_len`.
   - The caller owns its copy and must zeroize it after use.
2. `unikey_session_output_buffer(handle, &buffer)` allocates an opaque Rust-owned buffer containing the same UTF-8 bytes.
   - The caller never frees `buffer.ptr` directly and never mixes it with `free()`/`delete`.
   - Release it only with `unikey_buffer_free(&buffer)`.
   - `unikey_buffer_zeroize(&buffer)` zeroizes the byte region in place without freeing, for callers that need to clear a buffer before reuse or tests.

`unikey_buffer_free` zeroizes exactly `len` bytes before dropping the Rust allocation, then resets the descriptor to `{NULL, 0, 0}`. Calling it again on that reset descriptor is a safe no-op returning OK. A null descriptor pointer returns `UNIKEY_STATUS_NULL_POINTER`; a malformed non-empty descriptor returns `UNIKEY_STATUS_INVALID_ARGUMENT`.

## Zeroization and privacy

- `unikey_session_reset`, `unikey_session_destroy`, and dropping the session zeroize core-owned temporary buffers and state.
- `unikey_buffer_free` zeroizes output copies owned by Rust before deallocation.
- Caller-side copies are outside Rust control; caller must zeroize them after use.
- No absolute RAM/swap/crash-dump erasure is claimed.

## Session lifecycle and handles

Handles are opaque `(generation, slot_index)` ids. The registry stores sessions in fixed slots; destroying a session removes its slot entry and keeps the generation so stale handles are rejected without dereferencing freed pointers.

- Reusing a slot increments its generation.
- Any operation after `unikey_session_destroy`, including a second destroy, returns `UNIKEY_STATUS_STALE_HANDLE`.
- A zero or out-of-range handle returns `UNIKEY_STATUS_INVALID_HANDLE`.
- Creating a session writes a non-zero handle only on success; output handle pointer is required.

## Thread safety and reentrancy

- Each handle must be used sequentially by one bridge thread unless that bridge adds its own external lock.
- Concurrent calls on the same handle use a `try_lock`: one call proceeds, concurrent callers get `UNIKEY_STATUS_BUSY`; no blocking wait is performed and no state is corrupted.
- Different handles are independent and can be called concurrently from different threads; the registry lock only protects lookup/create/destroy and is released before session work.
- No host callback is invoked by `unikey-core` or `unikey-ffi`; callbacks cannot reenter a session while a registry lock is held. Reentrant calls from another thread on the same handle get `UNIKEY_STATUS_BUSY`.
- No panic unwinds across the C ABI: every exported status function is wrapped with `catch_unwind` and returns `UNIKEY_STATUS_INTERNAL_PANIC` on an unexpected panic.

## Live configuration update

`unikey_session_update_config(handle, config, &revision)` validates the versioned config and applies it to a live session without destroying the session.

- Existing owned composition text is kept untouched; new options apply to subsequent keys.
- The session config revision increases on every successful update and is returned through `out_revision` (optional pointer).
- Invalid schema/size/domain returns an error and leaves config and revision unchanged.
- `unikey_config_validate` and `unikey_config_snapshot` provide the shared validated layout for C++/Objective-C/COM bridges. File loading and watch/generation wiring belong to the UI phase 1 crate once it exists; this header defines the shared struct/snapshot contract.

## Extended methods, charsets and macros

- `method` also accepts Simple Telex, VIQR and Custom; `charset` also accepts NFD, TCVN3, VNI Windows and VIQR. Output stays UTF-8 and can be up to `UNIKEY_MAX_OUTPUT_BYTES` bytes. Pass every printable character to `unikey_session_process_char`: with VIQR and Custom, punctuation can be a mark key.
- `unikey_session_set_custom_keys(handle, keys, len)` takes ten newline-separated fields in the order acute, grave, hook, tilde, dot, circumflex, horn, breve, stroke, clear. A field holds space-separated tokens: one key (`w`) or a base letter followed by a key (`aa`). Until it is called, `UNIKEY_METHOD_CUSTOM` assigns no mark key.
- `unikey_session_set_macros(handle, items, count)` copies the table; `count == 0` erases it. Macros expand on separators, Enter and Tab.
- Invalid keys or macros return an error and keep the previous data. The bridge must commit the text returned with the finalize flag, because a macro or auto-restore can change it at the end of a word.

## Events and keys

`unikey_session_process_char` accepts a Unicode scalar (`uint32_t`); invalid scalar values return `UNIKEY_STATUS_INVALID_UNICODE`. `unikey_session_process_backspace` handles Backspace. `unikey_session_process_event` takes `UnikeyEvent` and follows this priority order:

1. Sensitive field protection clears state and blocks all input until released.
2. Ownership loss clears state and rejects late work until acquired/reset.
3. Focus/region move commits only when the host allows it.
4. Mode toggle commits once, ignores auto-repeat, and changes mode.
5. E mode passes keys through unchanged.
6. Composition rejection discards temp text, reports accepted prefix scalars and `UNIKEY_LIMIT_COMPOSITION_REJECTED`.
7. Valid key/mark updates one composition region.
8. Backspace edits only owned temp; empty temp returns the key to the app.
9. Space/punctuation commits before the separator or consumes it with `KeyPolicy::insert_separators`.
10. Enter/Tab/arrows/Esc/shortcut commit once and hand the command through; explicit host cancel wins.
11. Paste passes through without key analysis.
12. Other keys are handed to the app.

## C harness and CI

`build.rs` compiles `tests/c_abi.c` against `include/unikey.h`; `cargo test -p unikey-ffi` runs the C harness through `tests/ffi.rs` in addition to Rust boundary tests. CI runs the FFI/ABI job on macOS, Windows, and Ubuntu and scoped golden/bench/fuzz jobs for M1.
