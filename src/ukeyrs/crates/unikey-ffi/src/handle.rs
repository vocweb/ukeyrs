//! 世代付きスロットとミューテックスによるセッションハンドル管理です。
//! Quản lý handle phiên bằng ô có thế hệ và mutex.

use std::sync::{Arc, LazyLock, Mutex, MutexGuard, TryLockError};

use unikey_core::Session;

use crate::error::Status;

/// スロット世代とインデックスを持つ C ABI の不透明セッションハンドルです。
/// Handle phiên không trong suốt của C ABI chứa thế hệ và chỉ số ô.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnikeySessionHandle {
    pub(crate) opaque: u64,
}

impl UnikeySessionHandle {
    /// 無効な出力番兵値として使うゼロハンドルです。
    /// Handle không dùng làm giá trị không hợp lệ.
    pub(crate) const ZERO: Self = Self { opaque: 0 };
}

struct SessionCell {
    session: Mutex<Session>,
}

struct SlotEntry {
    generation: u32,
    cell: Option<Arc<SessionCell>>,
}

#[derive(Default)]
struct Registry {
    slots: Vec<SlotEntry>,
}

static REGISTRY: LazyLock<Mutex<Registry>> = LazyLock::new(|| Mutex::new(Registry::default()));

fn lock_registry() -> Result<MutexGuard<'static, Registry>, Status> {
    REGISTRY.lock().map_err(|_| Status::InternalPanic)
}

/// セッションを新規登録し、世代付きインデックスのハンドルを返します。
/// Đăng ký phiên mới và trả về handle theo thế hệ và chỉ số.
pub(crate) fn create_session(session: Session) -> Result<UnikeySessionHandle, Status> {
    let mut reg = lock_registry()?;
    let cell = Arc::new(SessionCell {
        session: Mutex::new(session),
    });
    if let Some(index) = reg.slots.iter().position(|slot| slot.cell.is_none()) {
        let slot = &mut reg.slots[index];
        let generation = next_generation(slot.generation);
        slot.generation = generation;
        slot.cell = Some(cell);
        return Ok(pack_handle(index, generation));
    }
    let index = reg.slots.len();
    let generation = 1_u32;
    reg.slots.push(SlotEntry {
        generation,
        cell: Some(cell),
    });
    Ok(pack_handle(index, generation))
}

fn next_generation(previous: u32) -> u32 {
    let next = previous.wrapping_add(1);
    if next == 0 { 1 } else { next }
}

fn pack_handle(index: usize, generation: u32) -> UnikeySessionHandle {
    let Ok(index32) = u32::try_from(index) else {
        return UnikeySessionHandle::ZERO;
    };
    UnikeySessionHandle {
        opaque: (u64::from(generation) << 32) | u64::from(index32),
    }
    .nonzero()
}

impl UnikeySessionHandle {
    fn nonzero(self) -> Self {
        if self.opaque == 0 {
            Self { opaque: 1 }
        } else {
            self
        }
    }
}

fn lookup_cell(handle: UnikeySessionHandle) -> Result<Arc<SessionCell>, Status> {
    if handle.opaque == 0 {
        return Err(Status::InvalidHandle);
    }
    let index = (handle.opaque & 0xFFFF_FFFF) as usize;
    let generation = (handle.opaque >> 32) as u32;
    if generation == 0 {
        return Err(Status::InvalidHandle);
    }
    let reg = lock_registry()?;
    let Some(slot) = reg.slots.get(index) else {
        return Err(Status::InvalidHandle);
    };
    if slot.generation != generation {
        return Err(Status::StaleHandle);
    }
    let Some(cell) = slot.cell.as_ref() else {
        return Err(Status::StaleHandle);
    };
    Ok(Arc::clone(cell))
}

/// 1 つのセッションへ一時的な排他アクセスでクロージャを実行します。セッションの mutex を試す前にレジストリロックを解放します。
/// Gọi closure với quyền truy cập độc quyền tạm thời tới một phiên. Khóa registry được nhả trước khi thử khóa mutex của phiên.
pub(crate) fn with_session<T>(
    handle: UnikeySessionHandle,
    operation: impl FnOnce(&mut Session) -> Result<T, Status>,
) -> Result<T, Status> {
    let cell = lookup_cell(handle)?;
    let mut session = match cell.session.try_lock() {
        Ok(guard) => guard,
        Err(TryLockError::WouldBlock) => return Err(Status::Busy),
        Err(TryLockError::Poisoned(_)) => return Err(Status::InternalPanic),
    };
    operation(&mut session)
}

/// セッションを破棄しスロット世代を進めて古いハンドルを拒否します。
/// Hủy phiên và tăng thế hệ ô để handle cũ bị từ chối.
pub(crate) fn destroy_session(handle: UnikeySessionHandle) -> Result<(), Status> {
    if handle.opaque == 0 {
        return Err(Status::InvalidHandle);
    }
    let index = (handle.opaque & 0xFFFF_FFFF) as usize;
    let generation = (handle.opaque >> 32) as u32;
    let removed = {
        let mut reg = lock_registry()?;
        let Some(slot) = reg.slots.get_mut(index) else {
            return Err(Status::InvalidHandle);
        };
        if slot.generation != generation || slot.cell.is_none() {
            return Err(Status::StaleHandle);
        }
        slot.cell.take()
    };
    drop(removed);
    Ok(())
}
