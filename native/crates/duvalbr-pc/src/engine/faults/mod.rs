//! Faults of the engine's own that end a run: a pointer to something that is gone, a list that is walked while it changes, a small pool that runs
//! empty. A PC, with its other number of cores and other timing, meets them more often than the console.
//!
//! Each fix compares every place it relies on first and goes in whole or not at all: if a later part of it is refused, the earlier ones are taken
//! back. Each has a variable that turns it off (`=0`).
//!
//! From PengVIn 0.3.3 (`868b0c8`, GPL-3.0-or-later), whose files name what goes wrong and where.
use super::patch_pair::SavedPatch;

mod async_jobs;
mod attachments;
mod ccd_pairs;
mod event_slots;
mod hair_and_cloth;
mod interiors;
mod leg_ik;
#[cfg(test)]
mod tests;
mod world_clear;

/// What is put over some of the program's bytes.
enum New {
    /// A jump to this code, which goes on by itself.
    Jump(Vec<u8>),
    /// A call of this code, which returns.
    Call(Vec<u8>),
    /// The call that is there calls this function of ours.
    CallTo(usize),
    /// This function of ours in place of the program's.
    Function(usize),
    /// Other instructions of the same length.
    Bytes(Vec<u8>),
}

struct Edit {
    rva: usize,
    old: &'static [u8],
    new: New,
}

impl Edit {
    fn jump(rva: usize, old: &'static [u8], stub: Vec<u8>) -> Self {
        Self { rva, old, new: New::Jump(stub) }
    }
    fn call(rva: usize, old: &'static [u8], stub: Vec<u8>) -> Self {
        Self { rva, old, new: New::Call(stub) }
    }
    fn call_to(rva: usize, old: &'static [u8], ours: usize) -> Self {
        Self { rva, old, new: New::CallTo(ours) }
    }
    fn function(rva: usize, old: &'static [u8], ours: usize) -> Self {
        Self { rva, old, new: New::Function(ours) }
    }
    fn bytes(rva: usize, old: &'static [u8], new: Vec<u8>) -> Self {
        Self { rva, old, new: New::Bytes(new) }
    }

    /// # Safety
    /// As [`install`]; nothing is changed if it is refused.
    unsafe fn put(&self, base: usize) -> Result<(), String> {
        let at = base + self.rva;
        // SAFETY: by contract; each compares the bytes before it writes.
        unsafe {
            match &self.new {
                New::Jump(stub) => larp_loader::jump_stub(at, self.old, stub),
                New::Call(stub) => larp_loader::call_stub(at, self.old, stub),
                New::CallTo(ours) => {
                    let old = self.old.try_into().map_err(|_| "a call has five bytes".to_string())?;
                    larp_loader::call_site(at, old, *ours)
                }
                // (Only the first bytes are written over; the whole function was compared.)
                New::Function(ours) => larp_loader::replace(at, &self.old[..self.old.len().min(16)], *ours),
                New::Bytes(new) => larp_loader::patch(at, self.old, new),
            }
        }
        .map_err(|e| e.to_string())
    }
}

struct Fix {
    name: &'static str,
    switch: &'static str,
    /// Every place it relies on, changed or not.
    anchors: Vec<(usize, &'static [u8])>,
    edits: Vec<Edit>,
}

/// Puts one in, whole or not at all. An error: it could not be taken back, and the program must not start.
///
/// # Safety
/// As [`install`].
unsafe fn put_in(base: usize, fix: &Fix) -> Result<bool, String> {
    let name = fix.name;
    let expected = fix.anchors.iter().copied().chain(fix.edits.iter().map(|e| (e.rva, e.old)));
    for (rva, bytes) in expected {
        if !super::image::matches(base, rva, bytes) {
            tracing::warn!("{name}: other code at title+{rva:#x}, left as it is");
            return Ok(false);
        }
    }
    for (i, edit) in fix.edits.iter().enumerate() {
        // SAFETY: by contract.
        if let Err(why) = unsafe { edit.put(base) } {
            for done in fix.edits[..i].iter().rev() {
                let saved = SavedPatch { addr: base + done.rva, orig: done.old.to_vec() };
                // SAFETY: by contract; these bytes were just written.
                unsafe { saved.restore() }.map_err(|e| format!("{name}: {why}, and not taken back: {e}"))?;
            }
            tracing::warn!("{name}: {why} at title+{:#x}, left as it is", edit.rva);
            return Ok(false);
        }
    }
    Ok(true)
}

/// All of them, in the order they go in.
const FIXES: [fn(usize) -> Fix; 8] = [
    event_slots::fix,
    async_jobs::fix,
    world_clear::fix,
    ccd_pairs::fix,
    attachments::fix,
    leg_ik::fix,
    hair_and_cloth::fix,
    interiors::fix,
];

/// # Safety
/// The program of this build ([`crate::title::BUILD`]) is mapped at `base`, for good, and nothing of it runs yet.
pub(super) unsafe fn install(build: &str, base: usize) -> Result<(), String> {
    if build != super::image::BUILD {
        tracing::info!("the engine's own faults: not for this program");
        return Ok(());
    }
    for fix in FIXES {
        let fix = fix(base);
        if !super::enabled(fix.switch) {
            tracing::info!("{}: off ({}=0)", fix.name, fix.switch);
        // SAFETY: by contract.
        } else if unsafe { put_in(base, &fix) }? {
            tracing::info!("{}: guarded", fix.name);
        }
    }
    Ok(())
}

/// `jmp [rip+0]` and the address.
fn absolute_jump(to: usize) -> [u8; 14] {
    let mut jump = [0; 14];
    jump[..2].copy_from_slice(&[0xFF, 0x25]);
    jump[6..].copy_from_slice(&(to as u64).to_le_bytes());
    jump
}

/// The one-byte displacement at `pos` now leads to `target`.
fn patch_rel8(code: &mut [u8], pos: usize, target: usize) {
    code[pos] = i8::try_from(target as isize - (pos + 1) as isize).expect("in reach of a short jump") as u8;
}

/// The four-byte displacement at `pos` now leads to `target`.
fn patch_rel32(code: &mut [u8], pos: usize, target: usize) {
    let to = i32::try_from(target as isize - (pos + 4) as isize).expect("in reach of a near jump");
    code[pos..pos + 4].copy_from_slice(&to.to_le_bytes());
}
