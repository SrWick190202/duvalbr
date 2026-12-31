// Original DUVALBR changes © 2026 SrWick190202. See ATTRIBUTION.md, section 7(b).
//! How much the card really holds (`docs/PC_RENDER.md`, "What the card really holds").
//!
//! Windows gives a budget, and it is not kept: on a card of 12 GB with 10.5 GiB promised, memory went out of the card from 8.7 GiB on. All programs
//! together never had more than 10.2 to 10.4 of its 11.7 GiB. From there on whatever is made lies in ordinary memory for seconds, however high its
//! priority, and a gigabyte outside made a frame of 31 ms one of 117. So this goes by what the card has altogether, not by what is promised to one
//! program. (Measured with a program that does nothing else, 12-30.)
//!
//! What all programs have on the card is one counter of Windows' and what this one has there is another; what Direct3D counts as ours and does not lie
//! there is outside, to the megabyte. The card is full where that begins: this is learned while the game runs, for every card and whatever else is open.
//! Until then a large card is taken to be full an eighth below its size, at the least 1280 MiB, as PengVIn has it (`residency.rs`, GPL-3.0-or-later).
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;
/// Cards with less than this have limits of their own already ([`super::limit`]): there only what was seen counts.
const LARGE: u64 = 10 * GIB;
/// Less is no card of its own but a part of the PC's memory.
const LEAST: u64 = 3 * GIB;
/// Less than this outside is within what the counters differ by.
const OUTSIDE: u64 = 64 * MIB;
/// More went out since the last look: the card is full at this moment.
const MORE: u64 = 32 * MIB;
/// So much below the point where it was full.
const GUARD: u64 = 96 * MIB;
/// Start conserving space before redirecting any new textures to system memory.
const HARMS: u64 = 128 * MIB;
const HARMS_MS: u64 = 2_000;
/// On a 12 GB card, 128–192 MiB excursions repeatedly redirected newly streamed
/// textures to RAM. Require a separate, sustained signal before crossing the bus.
const SPILL_AT: u64 = 384 * MIB;
/// A relapse still needs a sustained reading. A single sample can cover one allocation.
const RELAPSE_MS: u64 = 1_000;
const CAREFUL_MS: u64 = 60_000;
/// Windows can take several seconds to restore displaced pages. During this
/// interval prefer reusing holes over spending newly visible headroom.
const RECOVER_MS: u64 = 5_000;

/// One look: bytes that all programs have on the card and that this one has there, what Direct3D counts as this one's, and how much more of the PC's
/// memory this one has for the card than it should ([`super::strayed`]). Either of the last two alone may be mistaken: the driver keeps memory of its own.
#[derive(Clone, Copy, Debug)]
pub(super) struct Look {
    pub(super) all: u64,
    pub(super) ours: u64,
    pub(super) counted: u64,
    pub(super) beside: u64,
}

#[derive(Debug)]
pub(super) struct Edge {
    card: u64,
    /// What all programs together find room for.
    whole: u64,
    /// It was seen to be full.
    seen: bool,
    /// What Direct3D counts and the counter does not, when nothing was outside: the least there ever was.
    usual: Option<i64>,
    outside: u64,
    since: Option<u64>,
    spill_since: Option<u64>,
    spilling: bool,
    last_harm: Option<u64>,
    last_busy: Option<u64>,
    active: bool,
}

/// What a look says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Says {
    /// This program finds room for so many bytes (0: nobody knows).
    pub(super) edge: u64,
    pub(super) outside: u64,
    pub(super) careful: bool,
    pub(super) spill: bool,
    pub(super) recovering: bool,
}

impl Edge {
    pub(super) fn of(card: u64) -> Edge {
        let whole = if card >= LARGE { card - (card / 8).max(1280 * MIB) } else { card };
        Edge {
            card, whole, seen: false, usual: None, outside: 0, since: None, spill_since: None, spilling: false,
            last_harm: None, last_busy: None, active: false,
        }
    }

    fn recent(&self, now: u64) -> bool {
        self.last_harm.is_some_and(|at| now.saturating_sub(at) < CAREFUL_MS)
    }

    /// The next pair of valid readings must establish sustained pressure again.
    pub(super) fn missed(&mut self) {
        self.since = None;
        self.spill_since = None;
        self.spilling = false;
        self.active = false;
        self.last_busy = None;
    }

    pub(super) fn look(&mut self, now: u64, l: Look) -> Says {
        if self.card < LEAST || l.all == 0 || l.ours == 0 || l.counted == 0 {
            self.missed();
            return Says::default();
        }
        let differs = l.counted as i64 - l.ours as i64;
        let usual = self.usual.map_or(differs, |u| u.min(differs));
        self.usual = Some(usual);
        // (The first look may come when some is out already. Then it is what the two differ by, not more than nothing.)
        let outside = ((differs - usual.min(0)).max(0) as u64).min(l.beside);
        if outside < OUTSIDE {
            // All of it lies on the card: so much it holds.
            self.whole = self.whole.max(l.all).min(self.card);
            self.since = None;
            self.active = false;
        } else {
            if outside >= self.outside + MORE && l.all >= self.card / 2 {
                self.whole = l.all.saturating_sub(GUARD);
                self.seen = true;
            }
            // Both counters agree these bytes are outside. Priority hints cannot tell us which
            // resources moved. Subtracting all low-priority targets hid sustained spills.
            // Separate entry and exit. Crossing 64 MiB repeatedly used to reverse the
            // placement policy even when the next sample was already clear.
            if outside >= HARMS {
                let wait = if self.recent(now) { RELAPSE_MS } else { HARMS_MS };
                if self.active || now.saturating_sub(*self.since.get_or_insert(now)) >= wait {
                    self.last_harm = Some(now);
                    self.active = true;
                }
            } else {
                self.since = None;
                self.active &= self.recent(now);
            }
        }
        self.outside = outside;
        if self.active {
            self.last_busy = Some(now);
        }
        // Keep smaller cards' earlier protection. On larger ones the first stage
        // still reserves room and trims caches. It never starts a transfer alone.
        if self.card < LARGE {
            self.spilling = self.active;
        } else if outside >= SPILL_AT {
            let since = *self.spill_since.get_or_insert(now);
            self.spilling |= self.active && now.saturating_sub(since) >= HARMS_MS;
        } else {
            self.spill_since = None;
            self.spilling &= self.active && outside >= HARMS;
        }
        let others = l.all.saturating_sub(l.ours);
        let known = self.seen || self.card >= LARGE;
        Says {
            edge: if known { self.whole.saturating_sub(others).max(1) } else { 0 },
            outside: if outside < OUTSIDE { 0 } else { outside },
            careful: self.active,
            spill: self.spilling,
            recovering: self.last_busy.is_some_and(|at| now.saturating_sub(at) < RECOVER_MS),
        }
    }
}

static EDGE: AtomicU64 = AtomicU64::new(0);
static CAREFUL: AtomicBool = AtomicBool::new(false);
static SPILL: AtomicBool = AtomicBool::new(false);
static RECOVERING: AtomicBool = AtomicBool::new(false);

/// `LARP_PC_VRAM_EDGE=0`: Windows' budget alone, as before.
pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| super::dlss_inputs::says("LARP_PC_VRAM_EDGE"))
}

pub(super) fn publish(says: Says) {
    EDGE.store(says.edge, Relaxed);
    RECOVERING.store(says.recovering, Relaxed);
    CAREFUL.store(says.careful, Relaxed);
    let needs_room = says.spill;
    if SPILL.swap(needs_room, Relaxed) != needs_room {
        tracing::info!(
            "PC renderer: the card is full with {} MiB of ours: textures of the files {}",
            says.edge >> 20,
            if needs_room { "make room for what is drawn into and for rays" } else { "come back to it as there is room" }
        );
    }
}

/// Losing a counter interrupts automatic moves without forgetting the learned capacity.
pub(super) fn suspend() {
    SPILL.store(false, Relaxed);
    CAREFUL.store(false, Relaxed);
    RECOVERING.store(false, Relaxed);
}

/// Stays true through a brief recovery, without authorizing any new spill.
pub(super) fn recovering() -> bool {
    RECOVERING.load(Relaxed)
}

/// So many bytes of ours the card holds (0: nobody knows).
pub(super) fn bytes() -> u64 {
    EDGE.load(Relaxed)
}

/// Windows still has memory outside after sustained pressure.
pub(super) fn careful() -> bool {
    CAREFUL.load(Relaxed)
}

/// Only sustained severe pressure can authorize automatic placement in RAM.
pub(super) fn spill() -> bool {
    SPILL.load(Relaxed)
}

/// `used` of `room` bytes, where memory counts as short with `free` left: as much more as brings that line to where the card is full. What went out
/// still needs a place if Windows brings it back. DXGI includes it once already.
pub(super) fn counted(used: u64, room: u64, free: u64) -> u64 {
    used.saturating_add(more(room, free, bytes()))
}

fn more(room: u64, free: u64, edge: u64) -> u64 {
    if room == 0 || edge == 0 { 0 } else { room.saturating_sub(free).saturating_sub(edge) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: u64 = 11_943 * MIB;

    fn look(all: u64, ours: u64, counted: u64) -> Look {
        Look { all: all * MIB, ours: ours * MIB, counted: counted * MIB, beside: u64::MAX }
    }

    /// The numbers of an RTX 5070, as they came.
    #[test]
    fn it_learns_where_the_card_is_full() {
        let mut e = Edge::of(CARD);
        let first = e.look(0, look(10_172, 8789, 8781));
        assert_eq!((first.edge / MIB, first.outside), (11_943 - 1492 - 1383 - 1, 0));
        assert_eq!(e.look(300, look(10_300, 8917, 8909)).outside, 0);
        assert!(!e.seen);
        // 63 more than usual are not enough, 191 are: the card was full with 10,359 of all.
        assert_eq!(e.look(600, look(10_359, 8982, 9037)).outside, 0);
        let full = e.look(900, look(10_359, 8982, 9165));
        assert_eq!((full.outside / MIB, full.edge / MIB, full.careful), (191, 8982 - 96, false));
        // The more goes out, the more it says of it, and what it holds stays.
        let more = e.look(3000, look(10_390, 8983, 9933));
        assert_eq!((more.outside / MIB, more.edge / MIB, more.careful), (958, 8983 - 96, true));
    }

    #[test]
    fn what_windows_leaves_outside_does_not_make_the_card_smaller() {
        let mut e = Edge::of(CARD);
        e.look(0, look(9000, 7608, 7600));
        let full = e.look(300, look(10_390, 8983, 9933)).edge;
        // 1.2 GB were given back, and nothing has returned yet: there is room for what is outside.
        for (n, all) in [9174, 9174, 9180].into_iter().enumerate() {
            let says = e.look(600 + 300 * n as u64, look(all, all - 1407, 8717));
            assert_eq!(says.edge, full);
            assert!(says.outside > 900 * MIB);
        }
        assert_eq!(e.look(3000, look(10_132, 8725, 8717)).outside, 0);
    }

    /// As a game loads, 2.8 GB more of the PC's memory were in use for the card for a minute, and nothing was missing on it.
    #[test]
    fn one_counter_alone_is_not_believed() {
        let mut e = Edge::of(CARD);
        let first = e.look(0, look(9000, 7608, 7600));
        assert_eq!(e.look(300, Look { beside: 2807 * MIB, ..look(9000, 7608, 7600) }), first);
        assert_eq!(e.look(600, Look { beside: 0, ..look(9000, 7300, 7600) }).outside, 0);
        assert!(!e.seen);
    }

    #[test]
    fn others_take_from_it_and_give_back() {
        let mut e = Edge::of(CARD);
        let of = |e: &mut Edge, others: u64| e.look(0, look(6000 + others, 6000, 5992)).edge / MIB;
        let alone = of(&mut e, 700);
        assert_eq!(of(&mut e, 1700), alone - 1000);
        assert_eq!(of(&mut e, 700), alone);
        // More fits than was thought: that counts at once.
        assert_eq!(e.look(0, look(11_000, 10_300, 10_292)).edge / MIB, 10_300);
    }

    #[test]
    fn small_cards_go_by_what_is_seen_and_shared_memory_by_nothing() {
        let mut small = Edge::of(7899 * MIB);
        assert_eq!(small.look(0, look(7000, 6300, 6292)), Says::default());
        let full = small.look(300, look(7100, 6400, 6592));
        assert_eq!((full.edge / MIB, full.outside / MIB), (6400 - 96, 200));
        let mut shared = Edge::of(512 * MIB);
        assert_eq!(shared.look(0, look(500, 400, 3000)), Says::default());
        assert_eq!(Edge::of(CARD).look(0, look(0, 0, 9000)), Says::default(), "no counters");
    }

    #[test]
    fn it_remembers_harm_for_a_minute_without_spilling_on_a_clear_card() {
        let mut e = Edge::of(CARD);
        e.look(0, look(9000, 7608, 7600));
        assert!(!e.look(1000, look(10_300, 8900, 9200)).careful);
        assert!(!e.look(2500, look(10_300, 8900, 9200)).careful);
        assert!(e.look(3000, look(10_300, 8900, 9200)).careful);
        assert!(!e.look(4000, look(9000, 7608, 7600)).careful);
        assert!(e.recent(62_999) && !e.recent(63_000));
        assert!(!e.look(63_000, look(10_300, 8900, 9200)).careful);
        assert!(!e.look(64_000, look(10_300, 8900, 9200)).careful);
        assert!(e.look(65_000, look(10_300, 8900, 9200)).careful);
    }

    #[test]
    fn brief_relapses_do_not_restart_transfers() {
        let mut e = Edge::of(CARD);
        let clear = look(9000, 7600, 7600);
        let spill = look(10_300, 8900, 9200);
        e.look(0, clear);
        assert!(!e.look(250, spill).careful);
        assert!(e.look(2250, spill).careful);
        let low = look(10_300, 8900, 8964);
        assert!(e.look(2500, low).careful);
        assert!(!e.look(2750, look(10_300, 8900, 8963)).careful);
        for i in 0..40 {
            let sample = [spill, low, spill, clear][i % 4];
            assert!(!e.look(3000 + i as u64 * 250, sample).careful);
        }
        assert!(!e.look(13_000, spill).careful);
        assert!(!e.look(13_750, spill).careful);
        assert!(e.look(14_000, spill).careful);
        assert!(!e.look(14_250, clear).careful);
        assert!(!e.look(14_500, spill).careful);
        e.missed();
        assert!(!e.look(15_500, spill).careful);
    }

    /// The 12 GB run had 455 MiB outside while over 700 MiB had low priority.
    /// A priority hint is neither a residency reading nor free memory.
    #[test]
    fn sustained_spill_is_observed_even_with_idle_targets() {
        let mut e = Edge::of(CARD);
        e.look(0, look(9000, 7600, 7600));
        let sample = Look { beside: 455 * MIB, ..look(10_390, 9402, 9857) };
        for now in (250..=2250).step_by(250) {
            let says = e.look(now, sample);
            assert_eq!(says.outside, 455 * MIB);
            assert_eq!(says.careful, now == 2250);
        }
    }

    #[test]
    fn noise_and_missing_readings_break_the_two_second_streak() {
        let mut e = Edge::of(CARD);
        e.look(0, look(9000, 7600, 7600));
        let full = look(10_300, 8900, 9028);
        assert!(!e.look(250, full).careful);
        assert!(!e.look(2000, look(10_300, 8900, 9027)).careful);
        assert!(!e.look(2250, full).careful);
        e.missed();
        assert!(!e.look(5000, full).careful);
        assert!(!e.look(6000, look(0, 0, 0)).careful);
        assert!(!e.look(7000, full).careful);
        assert!(e.look(9000, full).careful);
    }

    #[test]
    fn recovery_does_not_keep_spilling_or_outlive_missing_counters() {
        let mut e = Edge::of(CARD);
        let clear = look(10_300, 8900, 8900);
        let spill = look(10_300, 8900, 9124);
        e.look(0, clear);
        assert!(!e.look(250, spill).recovering);
        assert!(!e.look(500, clear).recovering);
        for now in (1000..=3000).step_by(250) {
            let s = e.look(now, spill);
            assert_eq!((s.careful, s.recovering), (now == 3000, now == 3000));
        }
        assert!(e.look(3250, look(10_300, 8900, 8964)).careful);
        let back = e.look(3500, clear);
        assert!(back.recovering && !back.careful && back.outside == 0);
        assert!(e.look(8249, clear).recovering);
        assert!(!e.look(8250, clear).recovering);
        e.look(8500, spill);
        assert!(e.look(9500, spill).recovering);
        e.missed();
        assert!(!e.look(9750, clear).recovering);
    }

    #[test]
    fn borderline_displacement_reserves_space_without_redirecting_streaming() {
        let mut edge = Edge::of(CARD);
        let sample = |mib: u64| look(10_300, 8900, 8900 + mib);
        edge.look(0, sample(0));
        for cycle in 0..23 {
            let start = 1000 + cycle * 5000;
            for dt in (0..=2500).step_by(250) {
                let s = edge.look(start + dt, sample(128 + (dt / 250 % 3) * 32));
                assert!(!s.spill);
                if dt >= HARMS_MS {
                    assert!(s.careful && s.recovering);
                }
            }
            let s = edge.look(start + 3000, sample(0));
            assert!(!s.careful && s.recovering && !s.spill);
        }
    }

    #[test]
    fn severe_displacement_has_its_own_timer_and_exit_threshold() {
        let mut edge = Edge::of(CARD);
        let sample = |mib: u64| look(10_300, 8900, 8900 + mib);
        edge.look(0, sample(0));
        edge.look(250, sample(192));
        assert!(!edge.look(2250, sample(512)).spill);
        assert!(!edge.look(4000, sample(383)).spill);
        assert!(!edge.look(4250, sample(384)).spill);
        assert!(!edge.look(6249, sample(384)).spill);
        assert!(edge.look(6250, sample(384)).spill);
        assert!(edge.look(6500, sample(128)).spill);
        assert!(!edge.look(6750, sample(127)).spill);
        edge.look(7000, sample(512));
        assert!(edge.look(9000, sample(512)).spill);
        edge.missed();
        assert!(!edge.look(9250, sample(512)).spill);
        let mut small = Edge::of(8 * GIB);
        let full = look(7200, 6300, 6440);
        assert!(!small.look(0, full).spill);
        assert!(small.look(2000, full).spill);
        assert!(!small.look(2250, look(7200, 6300, 6300)).spill);
    }

    #[test]
    fn memory_counts_as_short_where_the_card_is_full() {
        let [room, free, edge] = [10_800, 1024, 8886].map(|m| m * MIB);
        assert_eq!(room - (edge + more(room, free, edge)), free);
        // Unknown, or no less than was gone by before: nothing changes.
        assert_eq!((more(room, free, 0), more(0, free, edge), more(room, free, 9776 * MIB)), (0, 0, 0));
    }
}
