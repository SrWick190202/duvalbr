//! Graphics devices for the tests.
//!
//! Windows' software device (`d3d10warp.dll`) now and then ends the process
//! with an access violation on a thread of its own when several tests give it
//! work at once beside a card's device: 9 of 128 runs, whatever of theirs was
//! kept alive, and none where one test at a time had it. So a test that opens
//! it has it alone until its thread ends. The game never opens it.
use std::cell::RefCell;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use windows::Win32::Foundation::LUID;
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL;
use windows::Win32::Graphics::Direct3D12::{D3D12CreateDevice, ID3D12Device};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter, IDXGIFactory4};
use windows::core::{IUnknown, Param, Result};

/// The software adapter's number.
fn software() -> Option<LUID> {
    static LUID_OF: OnceLock<Option<(u32, i32)>> = OnceLock::new();
    LUID_OF
        .get_or_init(|| {
            // SAFETY: plain questions to a factory of our own.
            let desc = unsafe { CreateDXGIFactory1::<IDXGIFactory4>().ok()?.EnumWarpAdapter::<IDXGIAdapter>().ok()?.GetDesc().ok()? };
            Some((desc.AdapterLuid.LowPart, desc.AdapterLuid.HighPart))
        })
        .map(|(low, high)| LUID { LowPart: low, HighPart: high })
}

/// The software device is this thread's until it ends (each test has its own).
/// A test that takes another lock as well calls this before it: two that took
/// them the other way round would wait for each other for good.
pub(crate) fn alone() {
    static TURN: Mutex<()> = Mutex::new(());
    thread_local!(static MINE: RefCell<Option<MutexGuard<'static, ()>>> = const { RefCell::new(None) });
    MINE.with_borrow_mut(|mine| {
        mine.get_or_insert_with(|| TURN.lock().unwrap_or_else(PoisonError::into_inner));
    });
}

/// `D3D12CreateDevice` for a test.
///
/// # Safety
/// As `D3D12CreateDevice`.
pub(crate) unsafe fn create(adapter: impl Param<IUnknown>, level: D3D_FEATURE_LEVEL, device: *mut Option<ID3D12Device>) -> Result<()> {
    // SAFETY: the caller's; `device` was just written.
    let made = unsafe {
        D3D12CreateDevice(adapter, level, device)?;
        (*device).as_ref().map(|d| d.GetAdapterLuid())
    };
    if made.is_some() && made == software() {
        alone();
    }
    Ok(())
}
