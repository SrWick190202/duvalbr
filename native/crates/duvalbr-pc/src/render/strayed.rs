// Original DUVALBR changes © 2026 SrWick190202. See ATTRIBUTION.md, section 7(b).
//! What Windows has moved out of the card's memory.
//!
//! When programs briefly want more of the card than it has, Windows puts some of it into ordinary memory, where the card reads it over the bus,
//! and may leave it there once there is room again. DXGI's usage figure counts that as if it still lay on the card; Task Manager's GPU Process
//! Memory counter knows better. What the card holds altogether is learned from the same looks ([`super::edge`]).
//!
//! Adapted from Darner (trustno1-coder, GPL-3.0-or-later), commits dadeba34 and 8217d0a5.
use std::sync::Once;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::LUID;
use windows_sys::Win32::System::Performance::*;

use super::{card, edge};

/// How often the counters are read. (A look takes 10 us. Three seconds were too long to do anything about it: `LARP_PC_VRAM_EDGE=0`.)
const EVERY: [Duration; 2] = [Duration::from_secs(3), Duration::from_millis(250)];

/// Less than this is not spoken of: the two answers it is the difference of are not from the same moment.
pub(crate) const WORTH_A_WORD: u64 = 64 << 20;

static BYTES: AtomicU64 = AtomicU64::new(0);

/// Bytes of ours that count as the card's and lie outside, when that was looked at last.
pub(crate) fn bytes() -> u64 {
    BYTES.load(Relaxed)
}

/// Looks at it from now on, on a thread of its own: Windows takes its time with its counters. (Wine has none of them.)
pub(super) fn begin(card: LUID) {
    static BEGUN: Once = Once::new();
    BEGUN.call_once(|| {
        if !crate::panels::f1::base::rig::on_wine() {
            let _ = std::thread::Builder::new().name("pc-strayed".into()).spawn(move || watch(card));
        }
    });
}

fn watch(luid: LUID) {
    let (mut counter, mut usual) = (None, None);
    let began = Instant::now();
    let mut full = edge::on().then(|| edge::Edge::of(card::get().map_or(0, |card| card.memory)));
    loop {
        std::thread::sleep(EVERY[usize::from(full.is_some())]);
        if counter.is_none() {
            counter = Counter::of(luid);
        }
        let Some(([shared, ours, all], [counted, _, beside])) = counter.as_ref().and_then(Counter::read).zip(card::memory()) else {
            if let Some(full) = &mut full {
                full.missed();
                edge::suspend();
            }
            continue;
        };
        let mut strayed = outside(shared, beside, &mut usual);
        if let Some(full) = &mut full {
            if ours != 0 && all != 0 && counted != 0 {
                let says = full.look(began.elapsed().as_millis() as u64, edge::Look { all, ours, counted, beside: strayed });
                edge::publish(says);
                strayed = says.outside;
            } else {
                full.missed();
                edge::suspend();
            }
        }
        BYTES.store(strayed, Relaxed);
    }
}

/// The counter has `shared`, DXGI `beside`. A little more is always there, for what is none of ours to place: the least there ever was.
fn outside(shared: u64, beside: u64, usual: &mut Option<u64>) -> u64 {
    let more = shared.saturating_sub(beside);
    let least = usual.map_or(more, |u| u.min(more));
    *usual = Some(least);
    more - least
}

/// `\GPU Process Memory(..)\Shared Usage` and `Dedicated Usage` of this process, and `\GPU Adapter Memory(..)\Dedicated Usage`. (Without the last two
/// they are nought.) The query is closed with it.
struct Counter {
    query: PDH_HQUERY,
    counters: [PDH_HCOUNTER; 3],
}

impl Counter {
    fn of(card: LUID) -> Option<Counter> {
        let luid = format!("luid_0x{:08X}_0x{:08X}_phys_0", card.HighPart, card.LowPart);
        let process = format!("\\GPU Process Memory(pid_{}_{luid})", std::process::id());
        let paths = [format!("{process}\\Shared Usage\0"), format!("{process}\\Dedicated Usage\0"), format!("\\GPU Adapter Memory({luid})\\Dedicated Usage\0")];
        let mut it = Counter { query: std::ptr::null_mut(), counters: [std::ptr::null_mut(); 3] };
        // SAFETY: room for all handles, and null-terminated UTF-16 strings.
        unsafe {
            if PdhOpenQueryW(std::ptr::null(), 0, &mut it.query) != 0 {
                return None;
            }
            for (n, (path, counter)) in paths.iter().zip(&mut it.counters).enumerate() {
                let path: Vec<u16> = path.encode_utf16().collect();
                if PdhAddEnglishCounterW(it.query, path.as_ptr(), 0, counter) != 0 {
                    *counter = std::ptr::null_mut();
                    if n == 0 {
                        return None;
                    }
                }
            }
        }
        it.read().map(|_| it)
    }

    /// The three, if the first can be read.
    fn read(&self) -> Option<[u64; 3]> {
        let of = |counter: PDH_HCOUNTER| {
            let mut value = PDH_FMT_COUNTERVALUE::default();
            // SAFETY: a counter of the query's own, and room for the value, asked for as a large integer.
            unsafe {
                let good = !counter.is_null()
                    && PdhGetFormattedCounterValue(counter, PDH_FMT_LARGE, std::ptr::null_mut(), &mut value) == 0
                    && value.CStatus <= 1;
                good.then(|| value.Anonymous.largeValue.max(0) as u64)
            }
        };
        // SAFETY: a live query.
        if unsafe { PdhCollectQueryData(self.query) } != 0 {
            return None;
        }
        Some([of(self.counters[0])?, of(self.counters[1]).unwrap_or(0), of(self.counters[2]).unwrap_or(0)])
    }
}

impl Drop for Counter {
    fn drop(&mut self) {
        if !self.query.is_null() {
            // SAFETY: opened above, and nobody has it any more.
            unsafe { PdhCloseQuery(self.query) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::testgpu::Gpu;
    use super::*;

    #[test]
    fn what_is_always_there_does_not_count() {
        let mut usual = None;
        let seen = [(1748, 1720), (1717, 1689), (2607, 1745), (1773, 1745)].map(|(shared, beside)| outside(shared, beside, &mut usual));
        assert_eq!(seen, [0, 0, 834, 0]);
    }

    #[test]
    fn windows_knows_what_this_process_has() {
        let Some(gpu) = Gpu::get() else { return };
        // SAFETY: a plain question.
        let luid = unsafe { gpu.device.GetAdapterLuid() };
        let counter = Counter::of(luid).expect("the counter of this process");
        let _some = super::super::testgpu::committed(&gpu.device, windows::Win32::Graphics::Direct3D12::D3D12_HEAP_TYPE_DEFAULT, 64 << 20, Default::default());
        let [shared, ours, all] = counter.read().expect("its value").map(|bytes| bytes >> 20);
        println!("{shared} MiB of the PC's memory for the card, {ours} on it, {all} by all programs");
        assert!(ours >= 64 && all >= ours);
    }
}
