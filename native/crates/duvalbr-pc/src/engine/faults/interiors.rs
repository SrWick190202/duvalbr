//! An interior that is still loading has no bounds yet: the scan of the interiors (`+0x50E_7329`, retail build `1.0.2.1`) reads them through a null
//! pointer. It gets empty bounds in their place, and its own comparison leaves the interior out.
//!
//! On unless `LARP_INTERIOR_BOUNDS_GUARD=0`. From PengVIn 0.3.3 (`868b0c8`, `crates/pengvin-game/src/x3d_fixes.rs`, GPL-3.0-or-later): the finding, the places and the code put
//! there; how it is put in and taken back, and the tests, are DUVALBR's.

use super::{Edit, Fix};
use std::sync::atomic::{AtomicU64, Ordering};

const CALL_RVA: usize = 0x50E_7329;
const CALL_BYTES: [u8; 5] = [0xE8, 0xE2, 0x02, 0x00, 0x00];

/// Verified 41-byte sequence (`+0x50E_7321..+0x50E_734A`):
///   `+0x50e7321`: `mov rcx, [rbx+r13+0x188]`
///   `+0x50e7329`: `call 0x1450e7610` (`lea rax, [rcx+0x70]; ret`)
///   `+0x50e732e`: `vmovaps xmm1, [rax]; vmovaps xmm2, [rax+0x10]`
///   `+0x50e7337`: `vcmpleps xmm0, xmm1, xmm2; vmovmskps eax, xmm0; not al; test al, 7; jne +0x50e73e6`
const CONTEXT_RVA: usize = 0x50E_7321;
const CONTEXT_BYTES: [u8; 41] = [
    0x4A, 0x8B, 0x8C, 0x2B, 0x88, 0x01, 0x00, 0x00, 0xE8, 0xE2, 0x02, 0x00, 0x00, 0xC5, 0xF8,
    0x28, 0x08, 0xC5, 0xF8, 0x28, 0x50, 0x10, 0xC5, 0xF0, 0xC2, 0xC2, 0x02, 0xC5, 0xF8, 0x50,
    0xC0, 0xF6, 0xD0, 0xA8, 0x07, 0x0F, 0x85, 0x9C, 0x00, 0x00, 0x00,
];

const CALLEE_RVA: usize = 0x50E_7610;
const CALLEE_BYTES: [u8; 5] = [0x48, 0x8D, 0x41, 0x70, 0xC3];
const AABB_OFFSET: usize = 0x70;

/// 16-byte aligned inverted AABB (`min > max`) returned when an allocated pool slot has a null
/// `+0x188` pointer; `vcmpleps(min, max)` at `+0x50E_7337` fails all axes and skips the slot.
#[repr(C, align(16))]
struct EmptyAabb {
    min: [f32; 4],
    max: [f32; 4],
}

static EMPTY_AABB: EmptyAabb = EmptyAabb {
    min: [1.0, 1.0, 1.0, 0.0],
    max: [-1.0, -1.0, -1.0, 0.0],
};

static NULL_SKIPPED: AtomicU64 = AtomicU64::new(0);

#[cold]
#[inline(never)]
fn null_fallback() -> usize {
    let skipped = NULL_SKIPPED.fetch_add(1, Ordering::Relaxed) + 1;
    if skipped == 1 || skipped.is_power_of_two() {
        tracing::info!(
            skipped,
            "interior pool AABB: skipped null bounds pointer (title+0x50e7329)"
        );
    }
    (&raw const EMPTY_AABB) as usize
}

pub(super) extern "win64" fn guarded(obj: usize) -> usize {
    if obj != 0 {
        return obj + AABB_OFFSET;
    }
    null_fallback()
}

pub(super) fn fix(_base: usize) -> Fix {
    Fix {
        name: "an interior without bounds",
        switch: "LARP_INTERIOR_BOUNDS_GUARD",
        anchors: vec![(CONTEXT_RVA, &CONTEXT_BYTES), (CALLEE_RVA, &CALLEE_BYTES)],
        edits: vec![Edit::call_to(CALL_RVA, &CALL_BYTES, guarded as *const () as usize)],
    }
}
