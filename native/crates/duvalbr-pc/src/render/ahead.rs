// Original DUVALBR changes © 2026 SrWick190202. See ATTRIBUTION.md, section 7(b).
//! Pipelines made before they are drawn with (`docs/PC_RENDER.md`, "Pipelines before play").
//!
//! The engine creates every pipeline it has while it starts, some 84,000, and draws with a few thousand of them. Which, it says when it
//! draws; then it is late, because a first compile takes a fifth of a second and more. So what is drawn with is written down
//! ([`Drawn`]), and the next start makes that at once, as much of it as may stay ([`super::pipelines::KEPT`]), what was drawn with last first.
//! The rest is a step of its own ([`super::prepare`]), as other games of the PC have it: everything is compiled once and kept on disk
//! ([`super::compiled`]), and from there a pipeline takes some thousandths of a second.
use std::collections::HashSet;
use std::fs::{File, OpenOptions};
use std::hash::{BuildHasherDefault, Hasher};
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, PoisonError, RwLock};
use std::thread::JoinHandle;

use super::compiled::{NAMELESS, Name, name};
use super::created;
use super::desc::Pipeline;
use super::fast::{Map, Sum};
use super::pipelines::{key_into, with_key};

const FILE: &str = "drawn.bin";
/// In front of the file. Behind it each pipeline: the length of the engine's description (u32), whether it was drawn with the quad mask
/// (u32), a sum of the description (u64), and the description ([`created`]). Between them, in the same form, lists of what was drawn with in the
/// minutes before ([`USED`]).
const TAG: &[u8; 8] = b"HPCDRAW1";
const BEFORE: usize = 16;
/// Where others say whether with the quad mask: this is a list of names, behind [`NAMES`].
const USED: u32 = 2;
/// (No description begins like this: a version of this program that knows no such lists passes over them.)
const NAMES: [u8; 16] = [0xff; 16];
/// With more than this of lists in it the file is written anew at a start: in the order they say, without them.
const LISTS: usize = 256 << 10;
const WAITING: usize = 1024;
type Set<T> = HashSet<T, BuildHasherDefault<Sum>>;

/// What was drawn with on DUVALBR's own long drives through the map, by the classic version and this one: names ([`name_of`]) and nothing else, sixteen
/// bytes each, what was drawn with in the most runs in front. Whoever goes somewhere new, and fast, would wait for the disk at every other street
/// without it. (Written by the test `what_was_drawn_with_is_written_down_for_others`. The idea is LarpSandwich Native's `often.bin`, by MochaMishu,
/// GPL-3.0-or-later; the names are our own.)
pub(super) const OFTEN: &[u8] = include_bytes!("../often.bin");

/// Existing full identifiers of states seen on drives with disk stalls.
/// A program pair can describe several states. Only include observed ones.
const SLOW_DRAWS: &[Name] = &[
    // Four complete states behind three disk stalls (180, 134 and 141 ms).
    0xb4204f832079c654f2ebe347a32cb52e, 0x912186ac4d534fcb2eab585b897895bf, 0x03a50400370d7cca816aaeb0d15410d2, 0x2aa3c1324f3be53a6f7f2d9f15578681,
    // 28 waits in a 34-minute drive, including four masked draws and depth-only passes.
    0x609f6a68bd9050878212654b9117af4a, 0xbba03b22154299150e5f1426dab3335a, 0x143ca7d0084842a276ba8a53f9463a65, 0xc34dc7341c0380221658d87998012f05,
    0x9ef533a3d6f8a1a5274feceafdbc7c38, 0xd2afa105eb32dcdd1500117f6876741c, 0x3543c8ba949d4d87b9a571238fefeada, 0x2f1d8d70de3eafb7d631546d9a0acfa7,
    0x84a22972d445aefd3757746575a5c36b, 0x9f773d971eba8728ce8411fc1032d1db, 0xe36ae6b82b4f26bcea58bd27bebd92d4, 0x5fb3b8050e797d79d69646be61547d33,
    0xd5d0281d580c6779afc5767fd5000e32, 0xe24537c422c5741b5b47dd50940f76f7, 0x2ded43f6e625197813360915535a87fa, 0xb3157bb797de408178660427ee6f0d6a,
    0x0fa55529babb5ffe3f3eb38c405f1378, 0xefa40d0d76683663b7fe5d4c291a9974, 0xc60c2193336769947bafd4ed2d1c31a7, 0xea29845776c13233316f0fe45ffa6aa0,
    0x105a12b9dc7f5b43e3a3593ce70f4498, 0x9e4891a0f822df83f2002ac8e2dccf54, 0x437c81e931f85738c02fb893d2bf8191, 0xad076dadb87069448baf7c5988176e1f,
    0xb42374bf9ddb492c58063482bdff3c90, 0x8ce069186f69e2c47529f07f6a5e291d, 0xbb156cb2ed962ad30a00e73439dd67da, 0xdc442475efaeb024d5a0ad3d99f1aacf,
    0x33788f2f252f7914f740ae5c77108a78, 0x898ed86a1ba7ba430c2e1258e67b491d, 0x054f7263953de72da5656ceb505ec94d, 0x4b39fb59a692fcadb208e751a9dbe42c,
    0xe62cec3d86660e6ce0f22e344617cecf, 0x7550de862cb2767be38188849d2d6f21, 0x28689539bf92b82128491fa6bb3c5bab, 0x770607ba3e5dc54b6dc5e88c4398f87d,
    0x35eb6725be52987c68d4caa2fc8a8621, 0x83279bb92088e6801d3ee0a50b5a9e51,
    // Earlier drive.
    0xeca7314de857ac022d86e994f4977b1c, 0xcd2388327fe710f7c4bea97792a821cc, 0x88f7e4794e52515078d5b1f6e34f86dc, 0xff32344eb7815eea4a3fc88cf503fa05,
    0xc1be21dde65141b886f971a05baebaa2, 0x6844060c636c6fb18b07fd08b359e512, 0xccb22008313f0fe5500afe3fd41e0020, 0x9ea2c6d614846c27e132697ada4d3d74,
    0x58358523c5e98e90e1a830fdd345455b, 0x8d7c285c77464efed9859c5bad3cc1b2, 0xd829e377019e0e8713d1edac9ede2fc6, 0x3d080159a97c05bc9190c7d37ac70b24,
    0x1db0b6cb38c3f838a9f0aa1a8af72643, 0xbc8aa8757e992ba918aa1911245e4cb5, 0x2fa9671175cf84fef72392d44e868043, 0x8e769e2c8878b95cfb7cd70a11376bd8,
    0x2b110312a08398631d52587989201137, 0x13e4b017b2a8f34101425ca9c331ae6e, 0x6a1d5abb28e262c0b8179c9871b8a9c1, 0xe8b5cd9ae21bd301bad8a119621d0875,
    0xf485ca4eb722ebf2aee11e8547c7c107, 0x43259ca246aa06bcc5ee9d3f089079da, 0xd20c0486f03de7af32dbde35ef745012, 0xf524b0f03208b149c4bdaa041fcad4b5,
    0x328975dfa073d77d5d4df49c598dedbc, 0xb7463f256169434601f9a2b0b3d599ec, 0xb2d87e5252271948fc2cdaeb8511738a, 0x16e7a439e9d6d87385632d8669b8c512,
];

/// Slow first draws on drives in 0.8.1 and 0.8.2-rc3. These are in the engine's catalog, outside met.bin.
/// Reports identify programs, not render states. Match whole descriptions from this pack only.
fn driving(of: &Pipeline, guard: bool) -> bool {
    matches!(of.compute, Some(
        0x2208774ed8919ab6 | 0xea2754446fe2e1d0 | 0x5b9f648fb54238f9 | 0x48ecc7b4d0968151 |
        0xd3c2bcd69864ab66 | 0x2c6eff2fd3d967c3 | 0x310a75ecf7e2c0e6 | 0x110e0d0bac2f89a9 | 0xc45fe32380ec2ef4
    )) || matches!(of.mesh.zip(of.pixel), Some(
        (0x7cee7c6ff5849172, 0x498ee7c94137af1e) | (0x7ce179c7fdc9c5a5, 0xde9dbcece5957319) |
        (0x45e0cbf518dc5c63, 0x00ae82eaf8b736cf) | (0xa91e3dccac9371e3, 0x4bd8c059e1821fb5) |
        (0xd204ccad31297203, 0x0bbd357348957443) | (0xd8b0f451c35fe20b, 0x13ed382199e29416) |
        (0x8c93dda029c6155f, 0xf2ea31ff7b7531ab) | (0xc401ba101cb3d828, 0xe4ef8816a8256620) |
        (0xc5d4530b9f0131c8, 0xb7b8a8b5d708beba)
    )) || (guard && matches!(of.mesh.zip(of.pixel), Some(
        // RC3 disk hits on first draw: 196 ms and 21 ms. Both used the ordinary pixel stage.
        (0x00fbb3129528954a, 0xb1562aaf361bf3d5) | (0x564f01913edd3343, 0x2f713af317cbcab7)
    )))
}

/// Behind this PC's own draws, put known stalls and late-created states before the general
/// frequency list. Only use descriptions present in `all` (including prepare's pack-filtered met).
pub(super) fn often<'a>(names: &[u8], all: impl IntoIterator<Item = &'a Pipeline>, drawn: &[Wanted]) -> Vec<Wanted> {
    let (mut priority, others) = often_split(names, all, drawn);
    priority.extend(others);
    priority
}

/// Like [`often`], keeping driving-stall and `met.bin` priority entries separate from the general `often.bin`
/// list so startup queues them before speculative compute programs.
pub(super) fn often_split<'a>(names: &[u8], all: impl IntoIterator<Item = &'a Pipeline>, drawn: &[Wanted]) -> (Vec<Wanted>, Vec<Wanted>) {
    frequent_split(names, all, drawn, super::preload::paced(), super::dlss_inputs::says("LARP_PC_STUTTER_GUARD"))
}

#[cfg(test)]
fn frequent<'a>(names: &[u8], all: impl IntoIterator<Item = &'a Pipeline>, drawn: &[Wanted], pace: bool) -> Vec<Wanted> {
    let (mut priority, others) = frequent_split(names, all, drawn, pace, true);
    priority.extend(others);
    priority
}

fn frequent_split<'a>(names: &[u8], all: impl IntoIterator<Item = &'a Pipeline>, drawn: &[Wanted], pace: bool, guard: bool) -> (Vec<Wanted>, Vec<Wanted>) {
    let names = names.as_chunks::<16>().0;
    let slow = if pace && guard { SLOW_DRAWS } else { &[] };
    let met = if pace { created::met() } else { &[] };
    let early = met.len() + slow.len();
    let mut place = Map::with_capacity_and_hasher(names.len() + early, Default::default());
    place.extend(names.iter().enumerate().map(|(i, n)| (Name::from_le_bytes(*n), early + i)));
    place.extend(slow.iter().enumerate().map(|(i, &key)| (key, met.len() + i)));
    place.extend(met.iter().enumerate().map(|(i, of)| (name_of(of, false), i)));
    // The scan visits both forms of tens of thousands of descriptions. Only matches need owned storage.
    let mut bytes = Vec::with_capacity(1024);
    let mut lookup = |of: &Pipeline, quad| {
        key_into(of, quad, &mut bytes);
        name(NAMELESS, &bytes)
    };
    let mut drives = Set::default();
    for (of, quad) in drawn {
        let key = lookup(of, *quad);
        place.remove(&key);
        if pace && !quad && driving(of, guard) {
            drives.insert(key);
        }
    }
    let mut found = Vec::with_capacity(place.len());
    for of in all {
        if !pace && place.is_empty() {
            break;
        }
        for quad in [false, true] {
            if quad && of.compute.is_some() {
                continue;
            }
            let key = lookup(of, quad);
            let listed = place.remove(&key);
            if pace && !quad && driving(of, guard) && drives.insert(key) {
                found.push((0, true, (of.clone(), quad)));
            } else if let Some(i) = listed {
                found.push((i + 1, i < early, (of.clone(), quad)));
            }
        }
    }
    found.sort_by_key(|(i, _, _)| *i);
    let (mut priority, mut others) = (Vec::new(), Vec::new());
    for (_, is_priority, of) in found {
        if is_priority {
            priority.push(of);
        } else {
            others.push(of);
        }
    }
    (priority, others)
}

/// The compute programs of `all` that are not in `drawn`, in the order of [`OFTEN`], those it does not have last.
pub(super) fn rest_of_compute(all: Vec<Pipeline>, drawn: &[Wanted]) -> Vec<Wanted> {
    let drawn: HashSet<Name> = drawn.iter().map(|(of, quad)| name_of(of, *quad)).collect();
    let place: std::collections::HashMap<Name, usize> = OFTEN.as_chunks::<16>().0.iter().enumerate().map(|(i, n)| (Name::from_le_bytes(*n), i)).collect();
    let mut rest: Vec<(usize, Wanted)> = all
        .into_iter()
        .map(|of| (name_of(&of, false), of))
        .filter(|(name, _)| !drawn.contains(name))
        .map(|(name, of)| (place.get(&name).copied().unwrap_or(usize::MAX), (of, false)))
        .collect();
    rest.sort_by_key(|(place, _)| *place);
    rest.into_iter().map(|(_, of)| of).collect()
}

/// A pipeline, and whether in the form that leaves out pixels of each four.
pub(crate) type Wanted = (Pipeline, bool);

/// What a pipeline is called: by all its description says.
pub(super) fn name_of(of: &Pipeline, quad: bool) -> Name {
    with_key(of, quad, |bytes| name(NAMELESS, bytes))
}

/// Personal history can exceed the available slots. Preserve recency within
/// each group, with known long waits first even if they occurred early in a run.
pub(super) fn prioritize_waits(drawn: &mut [Wanted]) {
    let slow: Set<_> = SLOW_DRAWS.iter().copied().collect();
    drawn.sort_by_cached_key(|(p, q)| !slow.contains(&name_of(p, *q)));
}

/// Start the driver's workers on recent draws while the catalog is scanned. A long
/// personal history must leave room for stalls this PC has never encountered.
/// The same cumulative slot and memory checks apply to all three submissions.
pub(super) fn queue_opening(
    history: &[Wanted], guard: bool, mut submit: impl FnMut(&[Wanted], usize) -> usize,
    lookup: impl FnOnce() -> (Vec<Wanted>, Vec<Wanted>),
) -> (usize, Vec<Wanted>, Vec<Wanted>) {
    // The baseline queue holds 3/4 of KEPT. Leave 1/4 for catalog priorities.
    let cut = if guard { history.len().min(super::pipelines::KEPT / 2) } else { history.len() };
    let first = submit(&history[..cut], 0);
    let (mut priority, others) = lookup();
    let early = submit(&priority, first);
    let complete = first == cut && early - first == priority.len();
    let total = if complete && cut < history.len() {
        submit(&history[cut..], early)
    } else {
        early
    };
    priority.truncate(early - first);
    (total - priority.len(), priority, others)
}

/// A drive can use several render states of the same shaders. Fill only spare
/// startup slots, in the order those programs were last drawn with. Check the
/// actual cache before scheduling a state, including its mask and fixed state.
pub(super) fn companions<'a, 'b>(
    all: impl IntoIterator<Item = &'a Pipeline>, drawn: &[Wanted], queued: impl IntoIterator<Item = &'b Wanted>, slots: usize,
    mut cached: impl FnMut(&Pipeline, bool) -> bool,
) -> Vec<Wanted> {
    use super::pipelines::pair_key;
    let limit = slots.min(64);
    if limit == 0 || drawn.is_empty() {
        return Vec::new();
    }
    let mut rank = Map::default();
    let mut known = Set::default();
    for (i, (p, quad)) in drawn.iter().enumerate() {
        if p.mesh.is_some() {
            rank.entry(pair_key(p, *quad)).or_insert(i);
        }
        known.insert(name_of(p, *quad));
    }
    known.extend(queued.into_iter().map(|(p, q)| name_of(p, *q)));
    let mut found = Vec::new();
    for p in all.into_iter().filter(|p| p.mesh.is_some()) {
        for q in [false, true] {
            if let Some(&i) = rank.get(&pair_key(p, q)) && known.insert(name_of(p, q)) {
                found.push((i, p, q));
            }
        }
    }
    found.sort_by_key(|&(i, _, _)| i);
    found.into_iter().take(2 * limit).filter(|&(_, p, q)| cached(p, q)).take(limit)
        .map(|(_, p, q)| (p.clone(), q)).collect()
}

fn sum(words: &[u8]) -> u64 {
    let mut s = Sum::default();
    s.write(words);
    s.finish()
}

enum Entry {
    Pipeline(Box<[u8]>, u32),
    Lately(Box<[Name]>),
}

impl Entry {
    fn bytes(self) -> Vec<u8> {
        match self {
            Self::Pipeline(words, kind) => record(&words, kind),
            Self::Lately(names) => {
                let words: Vec<u8> = NAMES.into_iter().chain(names.iter().flat_map(|n| n.to_le_bytes())).collect();
                record(&words, USED)
            }
        }
    }
}

struct Append {
    entry: Entry,
    /// Only the synchronous rollback waits for the writer.
    done: Option<SyncSender<()>>,
}

/// Only the writer owns the open file. A full queue can cost a warmup hint, never a draw.
pub(crate) struct Drawn {
    known: RwLock<Set<Name>>,
    to_write: Option<SyncSender<Append>>,
    writer: Option<JoinHandle<()>>,
    asynchronous: bool,
    skipped: Arc<AtomicUsize>,
}

/// What a file says: its pipelines as they were met, with the engine's words for each; how many of them stand before each list of names, and which
/// that names; and how much of the file is whole.
#[derive(Default)]
struct Said<'a> {
    met: Vec<(Wanted, &'a [u8])>,
    lists: Vec<(usize, Vec<usize>)>,
    names: Map<Name, usize>,
    whole: usize,
}

/// What a list of [`Drawn`]'s has, as it was met.
#[cfg(test)]
pub(super) fn met_in(have: &[u8]) -> Vec<Wanted> {
    Said::of(have).met.into_iter().map(|(of, _)| of).collect()
}

impl<'a> Said<'a> {
    fn of(have: &'a [u8]) -> Said<'a> {
        let Some(mut rest) = have.strip_prefix(TAG) else { return Said::default() };
        // Variable-length records, usually a graphics description of several hundred bytes.
        let mut said = Said { names: Map::with_capacity_and_hasher(rest.len() / 512, Default::default()), ..Said::default() };
        // (The last one may have been cut short: it is written again when it is drawn with.)
        while let Some((words, kind)) = one(rest) {
            rest = &rest[BEFORE + words.len()..];
            if let Some(names) = words.strip_prefix(&NAMES).filter(|_| kind == USED) {
                let known = |n: &[u8; 16]| said.names.get(&Name::from_le_bytes(*n)).copied();
                said.lists.push((said.met.len(), names.as_chunks::<16>().0.iter().filter_map(known).collect()));
            } else if let Ok(of) = created::pipeline(words) {
                let quad = kind != 0;
                said.names.entry(name_of(&of, quad)).or_insert_with(|| {
                    said.met.push(((of, quad), words));
                    said.met.len() - 1
                });
            }
        }
        said.whole = have.len() - rest.len();
        said
    }

    /// The numbers of the pipelines, first what the next run is likely to want: what was drawn with last, which the last list says, and what was met
    /// after it; then what the lists before that say, the later first; and the rest as it was met.
    fn by_use(&self) -> Vec<usize> {
        let all = self.met.len();
        let mut seen = vec![false; all];
        let after = self.lists.last().map_or(all, |l| l.0);
        let listed = self.lists.iter().rev().enumerate().flat_map(|(i, l)| l.1.iter().copied().chain(if i == 0 { after..all } else { 0..0 }));
        listed.chain(0..all).filter(|&i| !std::mem::replace(&mut seen[i], true)).collect()
    }
}

fn record(words: &[u8], kind: u32) -> Vec<u8> {
    let mut record = Vec::with_capacity(BEFORE + words.len());
    record.extend((words.len() as u32).to_le_bytes());
    record.extend(kind.to_le_bytes());
    record.extend(sum(words).to_le_bytes());
    record.extend(words);
    record
}

/// Puts another file in the place of one, or leaves that.
fn replace(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let beside = path.with_extension("new");
    let mut file = File::create(&beside)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&beside, path)
}

impl Drawn {
    /// The list of a folder, and what stands in it: first what this run is likely to draw with.
    pub(crate) fn open(folder: &Path) -> Result<(Drawn, Vec<Wanted>), String> {
        let path = folder.join(FILE);
        let of = |e: std::io::Error| format!("{}: {e}", path.display());
        std::fs::create_dir_all(folder).map_err(of)?;
        let mut file = OpenOptions::new().write(true).create(true).truncate(false).open(&path).map_err(of)?;
        let have = std::fs::read(&path).map_err(of)?;
        let said = Said::of(&have);
        let order = said.by_use();
        let mut whole = said.whole;
        if said.lists.iter().map(|l| 16 * l.1.len()).sum::<usize>() > LISTS {
            let mut anew = Vec::with_capacity(said.whole);
            anew.extend(TAG);
            for &i in &order {
                anew.extend(record(said.met[i].1, u32::from(said.met[i].0.1)));
            }
            tracing::info!(records = order.len(), bytes = anew.len(), "PC renderer: compacting the list of drawn pipelines");
            drop(file);
            match replace(&path, &anew) {
                Ok(()) => whole = anew.len(),
                Err(why) => tracing::warn!("PC renderer: {}: {why}; it stays as it is", path.display()),
            }
            file = OpenOptions::new().write(true).open(&path).map_err(of)?;
        }
        file.set_len(whole as u64).and_then(|()| file.seek(SeekFrom::End(0))).map_err(of)?;
        if whole == 0 {
            file.write_all(TAG).map_err(of)?;
        }
        let known = said.names.keys().copied().collect();
        let (to_write, waiting) = sync_channel::<Append>(WAITING);
        let skipped = Arc::<AtomicUsize>::default();
        let missed = skipped.clone();
        let write = move || {
            for append in waiting {
                let count = missed.swap(0, Relaxed);
                if count != 0 {
                    tracing::warn!(count, "PC renderer: drawn.bin queue full, missed warmup hints");
                }
                if let Err(why) = file.write_all(&append.entry.bytes()) {
                    // A short record must remain last so the next open can repair it.
                    tracing::warn!(%why, "PC renderer: stopped writing drawn.bin");
                    break;
                }
                if let Some(done) = append.done {
                    let _ = done.send(());
                }
            }
        };
        let writer = std::thread::Builder::new().name("pipelines drawn".into()).spawn(write).map_err(of)?;
        let drawn = Drawn {
            known: RwLock::new(known),
            to_write: Some(to_write),
            writer: Some(writer),
            asynchronous: super::dlss_inputs::says("LARP_PC_DRAWN_ASYNC"),
            skipped,
        };
        Ok((drawn, order.iter().map(|&i| said.met[i].0.clone()).collect()))
    }

    fn append(&self, entry: Entry) -> bool {
        let Some(writer) = self.to_write.as_ref() else {
            tracing::warn!("PC renderer: drawn.bin is closed already, missed a warmup hint");
            return false;
        };
        if !self.asynchronous {
            let (done, written) = sync_channel(1);
            return writer.send(Append { entry, done: Some(done) }).is_ok() && written.recv().is_ok();
        }
        match writer.try_send(Append { entry, done: None }) {
            Ok(()) => true,
            Err(TrySendError::Full(_)) => {
                self.skipped.fetch_add(1, Relaxed);
                false
            }
            Err(TrySendError::Disconnected(_)) => false,
        }
    }

    /// Something is drawn with a pipeline. `words`: how the engine described it.
    pub(crate) fn note(&self, of: &Pipeline, quad: bool, words: &[u8]) {
        let name = name_of(of, quad);
        if self.known.read().unwrap_or_else(PoisonError::into_inner).contains(&name) {
            return;
        }
        if !self.known.write().unwrap_or_else(PoisonError::into_inner).insert(name) {
            return;
        }
        if !self.append(Entry::Pipeline(words.into(), u32::from(quad))) {
            // Allow a subsequent observation to retry after a burst.
            self.known.write().unwrap_or_else(PoisonError::into_inner).remove(&name);
        }
    }

    /// These were drawn with in the last minutes, the latest first: the next start makes them before others.
    pub(crate) fn lately(&self, names: &[Name]) {
        if !names.is_empty() {
            self.append(Entry::Lately(names.into()));
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.known.read().unwrap_or_else(PoisonError::into_inner).len()
    }
}

impl Drop for Drawn {
    fn drop(&mut self) {
        drop(self.to_write.take());
        if let Some(writer) = self.writer.take() && writer.join().is_err() {
            tracing::warn!("PC renderer: drawn.bin writer panicked");
        }
    }
}

/// The description or list the bytes begin with, if it is whole, and what stands beside its length.
fn one(rest: &[u8]) -> Option<(&[u8], u32)> {
    let word = |at: usize| Some(u32::from_le_bytes(rest.get(at..at + 4)?.try_into().ok()?));
    let words = rest.get(BEFORE..BEFORE.checked_add(word(0)? as usize)?)?;
    let want = u64::from_le_bytes(rest[8..BEFORE].try_into().ok()?);
    (sum(words) == want).then_some((words, word(4)?))
}

/// What a pipeline's draws are like: a mesh program or not, a pixel program or not, and the formats they draw into. What fades in and out
/// (the engine does that by the quad mask) goes by this: the world's own passes, not shadows, light or the screen's.
fn kind(p: &Pipeline) -> Option<(bool, bool, Vec<i32>, i32)> {
    let g = p.graphics.as_ref()?;
    let targets = g.targets.RTFormats.iter().take(g.targets.NumRenderTargets as usize).map(|f| f.0).collect();
    Some((p.mesh.is_some(), p.pixel.is_some(), targets, g.depth_format.0))
}

/// The targets of the world's own passes over the depth of format [`WORLD_DEPTH`]: only into these did the engine ever draw with the quad mask (12-23:
/// 191 pipelines). So these fade also where nothing was drawn yet: a first start has no list to learn it from, and would leave them all to play.
const WORLD: [&[i32]; 3] = [&[29, 28, 28, 28, 34, 28], &[29, 28, 28, 28, 28, 28], &[29, 28, 34]];
const WORLD_DEPTH: i32 = 20;

/// Whether what a pipeline draws can fade in and out ([`WORLD`]).
pub(super) fn may_fade(p: &Pipeline) -> bool {
    kind(p).is_some_and(|k| of_the_world(&k))
}

/// Whether the engine draws it anew in every frame: what is on the screen of the world, and its depth before that. A draw like that may be missing from a
/// few pictures; shadows, atlases and tables are drawn once and kept, and what is missing there is missing for good.
pub(super) fn every_frame(p: &Pipeline) -> bool {
    kind(p).is_some_and(|k| of_the_world(&k) || (!k.1 && k.2.is_empty() && k.3 == WORLD_DEPTH) || (see_through(p, &k) && waits_little_for_see_through()))
}

/// Glass, smoke and lights: things of the world that blend with what is behind them, tested against the world's depth and not written to it. (One of them
/// held the whole game for 774 ms, another for 199, in eleven minutes of the city, 12-29.) Only things with a mesh program: what fills the screen has
/// none, and without it a whole picture would be wrong.
fn see_through<T: AsRef<[i32]>>(p: &Pipeline, (mesh, pixel, targets, depth): &Kind<T>) -> bool {
    *mesh && *pixel && *depth == WORLD_DEPTH && !targets.as_ref().is_empty() && p.graphics.as_ref().is_some_and(|g| {
        g.depth.DepthEnable.as_bool() && g.depth.DepthWriteMask.0 == 0 && g.blend.RenderTarget.iter().take(targets.as_ref().len()).any(|t| t.BlendEnable.as_bool())
    })
}

/// `LARP_PC_RENDER_WORLD_WAIT_BLENDED=0`: what is seen through waits for its pipeline as long as it takes, as before.
fn waits_little_for_see_through() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| super::dlss_inputs::says("LARP_PC_RENDER_WORLD_WAIT_BLENDED"))
}

type Kind<T> = (bool, bool, T, i32);

fn of_the_world<T: AsRef<[i32]>>((_, pixel, targets, depth): &Kind<T>) -> bool {
    *pixel && *depth == WORLD_DEPTH && WORLD.contains(&targets.as_ref())
}

#[derive(PartialEq, Eq, Hash)]
struct Targets([i32; 8], u8);

impl AsRef<[i32]> for Targets {
    fn as_ref(&self) -> &[i32] {
        &self.0[..usize::from(self.1)]
    }
}

fn fixed_kind(p: &Pipeline) -> Option<Kind<Targets>> {
    let g = p.graphics.as_ref()?;
    let mut targets = Targets([0; 8], g.targets.NumRenderTargets.min(8) as u8);
    for (to, f) in targets.0.iter_mut().zip(g.targets.RTFormats).take(usize::from(targets.1)) {
        *to = f.0;
    }
    Some((p.mesh.is_some(), p.pixel.is_some(), targets, g.depth_format.0))
}

pub(super) fn in_order_fast(all: Vec<Pipeline>, drawn: Vec<Wanted>) -> Vec<(u8, Wanted)> {
    order(all, drawn, fixed_kind, |p| [p.compute, p.mesh, p.vertex, p.pixel].into_iter().flatten())
}

/// The pipelines of `all` and `drawn`, those that the game will most likely want first, each with a number for that: what was drawn with (0), what is
/// made of programs something was drawn with, what has one of them, the rest; then, with the quad mask, all of a kind that something was drawn with so,
/// and of the world's ([`WORLD`]).
pub(super) fn in_order(all: Vec<Pipeline>, drawn: Vec<Wanted>) -> Vec<(u8, Wanted)> {
    order(all, drawn, kind, |p| [p.compute, p.mesh, p.vertex, p.pixel].into_iter().flatten().collect::<Vec<u64>>().into_iter())
}

fn order<T: AsRef<[i32]> + Eq + std::hash::Hash, I: Iterator<Item = u64>>(
    all: Vec<Pipeline>, drawn: Vec<Wanted>, kind: fn(&Pipeline) -> Option<Kind<T>>, programs: fn(&Pipeline) -> I,
) -> Vec<(u8, Wanted)> {
    let seen: Set<u64> = drawn.iter().flat_map(|(p, _)| programs(p)).collect();
    let mut known = Set::with_capacity_and_hasher(drawn.len() + all.len(), Default::default());
    known.extend(drawn.iter().map(|(p, quad)| name_of(p, *quad)));
    let mut rest: Vec<(u8, Pipeline)> = all
        .into_iter()
        .filter(|p| known.insert(name_of(p, false)))
        .map(|p| {
            let mut total = 0;
            let among = programs(&p).inspect(|_| total += 1).filter(|h| seen.contains(h)).count();
            (if among == total { 1 } else if among > 0 { 2 } else { 3 }, p)
        })
        .collect();
    rest.sort_by_key(|r| r.0);
    let fading: Set<_> = drawn.iter().filter(|(_, quad)| *quad).filter_map(|(p, _)| kind(p)).collect();
    let whole = drawn.iter().filter(|(_, quad)| !quad).map(|(p, _)| p).chain(rest.iter().map(|(_, p)| p));
    let fades = whole.filter(|p| kind(p).is_some_and(|k| of_the_world(&k) || fading.contains(&k)) && known.insert(name_of(p, true)));
    let masked: Vec<_> = fades.map(|p| (4, (p.clone(), true))).collect();
    drawn.into_iter().map(|of| (0, of)).chain(rest.into_iter().map(|(when, p)| (when, (p, false)))).chain(masked).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use super::*;
    use crate::render::compiled::tests::folder;
    use crate::render::pipelines::{KEPT, Pipelines, STAYS};
    use std::time::{Duration, Instant};

    /// A compute pipeline's description, as the engine's are written down; and one of a vertex and a pixel program.
    fn compute(hash: u64) -> Vec<u8> {
        let mut words = vec![1, 5];
        words.extend(hash.to_le_bytes());
        words.push(0);
        words
    }
    fn pair(vertex: u64, pixel: u64) -> Vec<u8> {
        let mut words = vec![2, 0];
        words.extend(vertex.to_le_bytes());
        words.push(1);
        words.extend(pixel.to_le_bytes());
        words.push(1);
        words
    }
    fn of(words: &[u8]) -> Pipeline {
        created::pipeline(words).expect("a description")
    }
    fn hashes(all: &[Wanted]) -> Vec<(u64, u64, bool)> {
        all.iter().map(|(p, quad)| (p.compute.or(p.vertex).unwrap(), p.pixel.unwrap_or(0), *quad)).collect()
    }

    /// What this process has in ordinary memory and on the card, in MiB.
    fn memory(device: &windows::Win32::Graphics::Direct3D12::ID3D12Device) -> (f64, f64) {
        use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO, IDXGIAdapter3, IDXGIFactory4};
        use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
        use windows::Win32::System::Threading::GetCurrentProcess;
        // SAFETY: plain queries.
        unsafe {
            let mut of = PROCESS_MEMORY_COUNTERS_EX::default();
            let size = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
            K32GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut of).cast::<PROCESS_MEMORY_COUNTERS>(), size).expect("this process' memory");
            let factory: IDXGIFactory4 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)).expect("DXGI");
            let adapter: IDXGIAdapter3 = factory.EnumAdapterByLuid(device.GetAdapterLuid()).expect("the card");
            let mut card = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
            adapter.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut card).expect("the card's memory");
            (of.PrivateUsage as f64 / f64::from(1 << 20), card.CurrentUsage as f64 / f64::from(1 << 20))
        }
    }

    /// The pipelines, and what a run drew with. `DUVALBR_TEST_KEPT`: the folder of a run's kept pipelines. Only the list of what it drew with is read
    /// there. The compiled ones are the tests' own, in a folder that stays: a process with another build of Direct3D than the game's would empty the
    /// game's ([`super::super::compiled`]). The first run compiles them, the next has them from disk.
    fn of_a_run(device: &windows::Win32::Graphics::Direct3D12::ID3D12Device) -> (Pipelines, Vec<Wanted>) {
        let of_run = std::path::PathBuf::from(std::env::var("DUVALBR_TEST_KEPT").unwrap_or_else(|_| r"WORK\Larp\cache-h5g\pipelines\pc".into()));
        let folder = std::env::temp_dir().join("duvalbr-kept-alive");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::copy(of_run.join(FILE), folder.join(FILE)).expect("the list of a run");
        let head = crate::render::compiled::card(device).unwrap();
        let compiled = crate::render::compiled::Compiled::open(&folder, head).unwrap();
        let (_, drawn) = Drawn::open(&folder).unwrap();
        let pack = std::sync::Arc::new(crate::render::pack::Pack::open(&crate::render::pack::tests::real()).unwrap());
        (Pipelines::with(device, pack, 8, Some(compiled)).unwrap(), drawn)
    }

    /// `DUVALBR_TEST_MOST`: so many pipelines, 500 after the other; `DUVALBR_TEST_ALIVE`: so many states stay. (See [`of_a_run`].)
    #[test]
    #[ignore = "needs the pack and the list a run of the game kept"]
    fn what_a_pipeline_costs_that_is_kept_alive() {
        let number = |name: &str, or: usize| std::env::var(name).map_or(or, |v| v.parse().expect("a number"));
        let gpu = crate::render::testgpu::Gpu::get().expect("a card");
        let (pipelines, drawn) = of_a_run(&gpu.device);
        let pipelines = pipelines.at_most(number("DUVALBR_TEST_ALIVE", KEPT));
        let before = memory(&gpu.device);
        println!("{} drawn with, {} may stay; before: {:.0} MiB of ordinary memory, {:.0} on the card", drawn.len(), pipelines.most(), before.0, before.1);
        let mut count = 0;
        for some in drawn[..drawn.len().min(number("DUVALBR_TEST_MOST", 500))].chunks(500) {
            let began = Instant::now();
            let made: Vec<_> = some.iter().map(|(p, quad)| pipelines.get(p, *quad)).collect();
            made.iter().for_each(|m| {
                m.wait(Duration::from_secs(60));
            });
            let took = began.elapsed().as_secs_f64() * 1000.0;
            gpu.run(|list| {
                made.iter().for_each(|m| {
                    pipelines.want(m);
                    m.set(list);
                });
            });
            // (A minute without them.)
            // SAFETY: the list that had them is through.
            (0..=STAYS).for_each(|_| _ = unsafe { pipelines.turn(&|_| true) });
            count += some.len();
            let (now, s) = (memory(&gpu.device), pipelines.stats());
            let there = s.made - s.gone;
            println!(
                "{count:5} made, the last in {took:6.0} ms; {there:5} there: {:.0} MiB of ordinary memory, {:.3} for each; {:.0} on the card",
                now.0 - before.0,
                (now.0 - before.0) / there as f64,
                now.1 - before.1
            );
        }
        let s = pipelines.stats();
        println!("{} made, {} of them from disk, {} failed; {}", s.made, s.from_disk, s.failed, pipelines.kept());
        drop(pipelines);
        let after = memory(&gpu.device);
        println!("gone: {:.0} MiB of ordinary memory, {:.0} on the card", after.0 - before.0, after.1 - before.1);
    }

    /// What the first set of a state costs whoever records a draw, and whether it is less when somebody has set it before in a list that is never sent.
    /// `DUVALBR_TEST_MOST`: of so many pipelines. (See [`of_a_run`]: the second run says it, with all of them from disk.)
    #[test]
    #[ignore = "needs the pack and the list a run of the game kept"]
    fn what_the_first_set_of_a_state_costs() {
        use windows::Win32::Graphics::Direct3D12::*;
        let gpu = crate::render::testgpu::Gpu::get().expect("a card");
        let (pipelines, drawn) = of_a_run(&gpu.device);
        let most = std::env::var("DUVALBR_TEST_MOST").map_or(900, |v| v.parse().expect("a number"));
        let pipelines = pipelines.at_most(4 * KEPT);
        let made: Vec<_> = drawn.iter().take(most).map(|(p, quad)| pipelines.get(p, *quad)).collect();
        made.iter().for_each(|m| _ = m.wait(Duration::from_secs(120)));
        let made: Vec<_> = made.into_iter().filter(|m| m.state().is_some()).collect();
        let set = |state: &ID3D12PipelineState, list: &ID3D12GraphicsCommandList| {
            let began = Instant::now();
            // SAFETY: a list that is being recorded, and a state that lives.
            unsafe { list.SetPipelineState(state) };
            began.elapsed().as_secs_f64() * 1000.0
        };
        let line = |what: &str, mut all: Vec<f64>| {
            all.sort_by(f64::total_cmp);
            let at = |p: f64| all[(p * (all.len() - 1) as f64) as usize];
            println!("{what}: {} sets, {:.2} ms in all, median {:.4}, p99 {:.3}, longest {:.2}, {} of 0.5 ms or more", all.len(), all.iter().sum::<f64>(), at(0.5), at(0.99), at(1.0), all.iter().filter(|&&t| t >= 0.5).count());
        };
        // SAFETY: lists of our own; the first is never sent, the second ends before its allocator goes.
        unsafe {
            let list = || {
                let of: ID3D12CommandAllocator = gpu.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).expect("an allocator");
                let list: ID3D12GraphicsCommandList = gpu.device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &of, None).expect("a list");
                (of, list)
            };
            let state = |i: usize| made[i].state().expect("it is made");
            // Every other one is set by the side first.
            let before = memory(&gpu.device).0;
            let aside = list();
            line("aside", (1..made.len()).step_by(2).map(|i| set(state(i), &aside.1)).collect());
            let with_list = memory(&gpu.device).0;
            aside.1.Close().expect("the list closes");
            drop(aside);
            let after = memory(&gpu.device).0;
            println!("memory: {:.2} MiB more for {} states, {:.2} once the list is gone", with_list - before, made.len() / 2, after - before);
            // Whether that counts for a list of compute, too.
            let of: ID3D12CommandAllocator = gpu.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_COMPUTE).expect("an allocator");
            let compute: ID3D12GraphicsCommandList = gpu.device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_COMPUTE, &of, None).expect("a list");
            let of_compute = |odd: usize| (0..made.len()).filter(|i| i % 2 == odd && made[*i].is_compute()).collect::<Vec<_>>();
            let some = of_compute(1);
            if !some.is_empty() {
                line("set aside before, in a list of compute", some.into_iter().map(|i| set(state(i), &compute)).collect());
            }
            compute.Close().expect("the list closes");
            let draws = list();
            let (first, second): (Vec<_>, Vec<_>) = (0..made.len()).map(|i| (i, set(state(i), &draws.1))).partition(|(i, _)| i % 2 == 0);
            line("first set of all", first.into_iter().map(|t| t.1).collect());
            line("set aside before", second.into_iter().map(|t| t.1).collect());
            line("once more", (0..made.len()).map(|i| set(state(i), &draws.1)).collect());
            draws.1.Close().expect("the list closes");
        }
        println!("{}", pipelines.kept());
    }

    /// Whether a set waits for what another thread does with the driver: sets others for the first time, or makes pipelines (a run that has them on disk,
    /// and one that compiles them). `DUVALBR_TEST_MOST`: so many are made beside it, twice. The first 900 of the list are there already.
    #[test]
    #[ignore = "needs the pack and the list a run of the game kept"]
    fn what_holds_up_a_set_on_another_thread() {
        use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
        use windows::Win32::Graphics::Direct3D12::*;
        const EACH: usize = 100;
        const AT_ONCE: usize = 300;
        let gpu = crate::render::testgpu::Gpu::get().expect("a card");
        let (pipelines, drawn) = of_a_run(&gpu.device);
        let beside = std::env::var("DUVALBR_TEST_MOST").map_or(150, |v| v.parse().expect("a number"));
        let pipelines = pipelines.at_most(4 * KEPT);
        let made: Vec<_> = drawn.iter().take(900).map(|(p, quad)| pipelines.get(p, *quad)).collect();
        made.iter().for_each(|m| _ = m.wait(Duration::from_secs(120)));
        let states: Vec<ID3D12PipelineState> = made.iter().filter_map(|m| m.state().cloned()).collect();
        let list = || {
            // SAFETY: plain creations.
            unsafe {
                let of: ID3D12CommandAllocator = gpu.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).expect("an allocator");
                let list: ID3D12GraphicsCommandList = gpu.device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &of, None).expect("a list");
                (list, of)
            }
        };
        let (warm, fresh) = states.split_at(10);
        let (at_once, mut fresh) = fresh.split_at(AT_ONCE);
        let line = |what: &str, mut all: Vec<f64>| {
            all.sort_by(f64::total_cmp);
            let at = |p: f64| all[(p * (all.len() - 1) as f64) as usize];
            println!("  {what}: {} sets, median {:.4}, p99 {:.3}, longest {:.2}, {} of 0.5 ms or more", all.len(), at(0.5), at(0.99), at(1.0), all.iter().filter(|&&t| t >= 0.5).count());
        };
        // Records as the game does, a little at a time.
        let mut records = |what: &str| {
            let (now, rest) = fresh.split_at(EACH);
            fresh = rest;
            let (list, _of) = list();
            // SAFETY: a list that is recorded and never sent, and states that live.
            let set = |state: &ID3D12PipelineState| unsafe {
                let began = Instant::now();
                list.SetPipelineState(state);
                began.elapsed().as_secs_f64() * 1000.0
            };
            warm.iter().for_each(|s| _ = set(s));
            let (began, (mut first, mut again)) = (Instant::now(), (Vec::new(), Vec::new()));
            for state in now {
                first.push(set(state));
                again.extend(warm.iter().map(set));
                let step = Instant::now();
                while step.elapsed() < Duration::from_micros(500) {
                    std::hint::spin_loop();
                }
            }
            println!("{what}: {:.0} ms", began.elapsed().as_secs_f64() * 1000.0);
            line("first sets", first);
            line("sets of what was set before", again);
        };
        // All processors have something to do, at the rank of the game's own threads.
        let with_all_busy = |what: &mut dyn FnMut()| {
            let over = AtomicBool::new(false);
            std::thread::scope(|s| {
                (0..std::thread::available_parallelism().map_or(8, |n| n.get())).for_each(|_| {
                    s.spawn(|| while !over.load(Relaxed) { std::hint::spin_loop() });
                });
                what();
                over.store(true, Relaxed);
            });
        };
        records("alone");
        with_all_busy(&mut || records("alone, all processors busy"));
        std::thread::scope(|s| {
            let sets = s.spawn(|| {
                let (list, _of) = list();
                let began = Instant::now();
                // SAFETY: as above.
                at_once.iter().for_each(|state| unsafe { list.SetPipelineState(state) });
                began.elapsed().as_secs_f64() * 1000.0
            });
            records("beside a thread that sets others for the first time");
            println!("  (that one was through after {:.0} ms)", sets.join().unwrap());
        });
        let mut others = drawn[drawn.len().min(900)..].chunks(beside);
        let mut beside_making = |what: &str, records: &mut dyn FnMut(&str)| {
            let before = pipelines.stats();
            let some: Vec<_> = others.next().unwrap_or_default().iter().map(|(p, quad)| pipelines.prepare(p, *quad)).collect();
            records(what);
            let after = pipelines.stats();
            println!("  ({} made meanwhile, {} of them from disk, {} still to do)", after.made - before.made, after.from_disk - before.from_disk, after.waiting);
            some.iter().for_each(|m| _ = m.wait(Duration::from_secs(120)));
        };
        beside_making("beside six threads that make others", &mut records);
        beside_making("beside six threads that make others, all processors busy", &mut |what| with_all_busy(&mut || records(what)));
        println!("{}", pipelines.kept());
    }

    /// How well [`in_order`] knows beforehand what a run will draw with: of all that was ever met (`DUVALBR_TEST_KEPT`: the folder of a run) it is told
    /// the first `DUVALBR_TEST_MET`, and has to have the others early.
    #[test]
    #[ignore = "needs the lists a run of the game kept"]
    fn what_is_drawn_with_next_stands_early_in_the_order() {
        let folder = std::path::PathBuf::from(std::env::var("DUVALBR_TEST_KEPT").unwrap_or_else(|_| r"WORK\Larp\cache-h5g\pipelines\pc".into()));
        let file = std::fs::read(folder.join(FILE)).expect("the list of a run");
        let met: Vec<Wanted> = Said::of(&file).met.into_iter().map(|(of, _)| of).collect();
        let mut all = Vec::new();
        for list in [crate::render::pack::tests::real().with_extension("pipelines"), folder.join("created.bin"), folder.join("../created-pipelines.bin")] {
            all.extend(created::pipelines(&list).unwrap_or_default());
        }
        let known = std::env::var("DUVALBR_TEST_MET").map_or(met.len() * 9 / 10, |n| n.parse().expect("a number")).min(met.len());
        let order = in_order(all, met[..known].to_vec());
        let mut kinds = [0usize; 5];
        order.iter().for_each(|(kind, _)| kinds[usize::from(*kind)] += 1);
        let at: HashMap<Name, (usize, u8)> = order.iter().enumerate().map(|(n, (kind, (p, quad)))| (name_of(p, *quad), (n, *kind))).collect();
        let (mut found, mut of_kind, mut nowhere) = (Vec::new(), [0usize; 5], 0);
        for (p, quad) in &met[known..] {
            match at.get(&name_of(p, *quad)) {
                Some(&(n, kind)) => {
                    found.push(n);
                    of_kind[usize::from(kind)] += 1;
                }
                None => nowhere += 1,
            }
        }
        found.sort_unstable();
        println!("{known} known of {}; the order has {}: {kinds:?} by kind", met.len(), order.len());
        println!("{} came later: {of_kind:?} by kind, {nowhere} not in it", met.len() - known);
        for most in [8_000, 12_000, 16_000, 24_000, 32_000, 48_000, 64_000, 100_000] {
            println!("  among the first {most:6}: {}", found.partition_point(|&n| n < most));
        }
    }

    /// What [`super::super::preload`] costs: `DUVALBR_TEST_MOST` states, what lists name first. (See [`of_a_run`]: the second run says it.)
    #[test]
    #[ignore = "needs the pack and the list a run of the game kept"]
    fn what_a_fuller_start_costs() {
        let gpu = crate::render::testgpu::Gpu::get().expect("a card");
        let (pipelines, drawn) = of_a_run(&gpu.device);
        let most = std::env::var("DUVALBR_TEST_MOST").map_or(4 * KEPT, |v| v.parse().expect("a number"));
        let pipelines = pipelines.at_most(most);
        let all = created::pipelines(&crate::render::pack::tests::real().with_extension("pipelines")).unwrap();
        let mut named = drawn;
        named.extend(often(OFTEN, &all, &named));
        let began = Instant::now();
        let more = crate::render::preload::likely(all, named.clone(), most.saturating_sub(named.len()));
        println!("{} by name, {} more ({} of compute), put in order in {:.0} ms", named.len(), more.len(), more.iter().filter(|(p, _)| p.compute.is_some()).count(), began.elapsed().as_secs_f64() * 1000.0);
        let before = memory(&gpu.device).0;
        for (what, some) in [("by name", &named), ("more", &more)] {
            let began = Instant::now();
            let made: Vec<_> = some.iter().map(|(p, quad)| pipelines.prepare(p, *quad)).collect();
            made.iter().for_each(|m| _ = m.wait(Duration::from_secs(600)));
            let s = pipelines.stats();
            println!("{what}: {:.1} s; {} made, {} from disk, {} failed: {:.0} MiB of ordinary memory", began.elapsed().as_secs_f64(), s.made, s.from_disk, s.failed, memory(&gpu.device).0 - before);
        }
        println!("{}", pipelines.kept());
    }

    /// What another player's or day's run (`DUVALBR_TEST_NEXT`: its folder) drew with that a start with the lists of `DUVALBR_TEST_KEPT` and [`OFTEN`]
    /// does not make ahead by those alone, and how early in [`in_order`] it stands: how much more a start has to make to have it.
    #[test]
    #[ignore = "needs the lists two runs of the game kept"]
    fn what_a_fuller_start_would_have_had() {
        let folder = |name: &str| std::path::PathBuf::from(std::env::var(name).expect("the folder of a run"));
        let met = |of: &std::path::Path| met_in(&std::fs::read(of.join(FILE)).expect("the list of a run"));
        let (own, next) = (folder("DUVALBR_TEST_KEPT"), folder("DUVALBR_TEST_NEXT"));
        let mut all = created::pipelines(&crate::render::pack::tests::real().with_extension("pipelines")).unwrap();
        all.extend(created::pipelines(&own.join("created.bin")).unwrap_or_default());
        let mut drawn = if std::env::var("DUVALBR_TEST_NEW").is_ok() { Vec::new() } else { met(&own) };
        drawn.extend(often(OFTEN, &all, &drawn));
        let known = drawn.len();
        let order = in_order(all, drawn);
        let mut kinds = [0usize; 5];
        order.iter().for_each(|(kind, _)| kinds[usize::from(*kind)] += 1);
        let at: HashMap<Name, usize> = order.iter().enumerate().map(|(n, (_, (p, quad)))| (name_of(p, *quad), n)).collect();
        let next = met(&next);
        let mut found: Vec<usize> = next.iter().filter_map(|(p, quad)| at.get(&name_of(p, *quad)).copied()).collect();
        found.sort_unstable();
        println!("{known} are made ahead by name, {kinds:?} by kind; the other run drew with {}, {} of them in no list", next.len(), next.len() - found.len());
        println!("  had by name: {}", found.partition_point(|&n| n < known));
        let mut dense: HashMap<String, (usize, usize)> = HashMap::new();
        let hits: HashSet<usize> = found.iter().copied().collect();
        for (i, (tier, (p, quad))) in order.iter().enumerate().skip(known) {
            let k = kind(p).map_or("compute".into(), |k| format!("{k:?}"));
            let of = dense.entry(format!("{tier} {k} {quad}")).or_default();
            *of = (of.0 + usize::from(hits.contains(&i)), of.1 + 1);
        }
        let mut dense: Vec<_> = dense.into_iter().filter(|(_, n)| n.0 > 0).collect();
        dense.sort_by_key(|(_, (hit, all))| std::cmp::Reverse(hit * 1_000_000 / all));
        dense.iter().take(45).for_each(|(k, (hit, all))| println!("    {hit:4} of {all:6}: {k}"));
        for most in [8_000, 12_000, 16_000, 24_000, 32_000, 48_000, 64_000, 96_000, 200_000] {
            println!("  had among the first {most:6}: {}", found.partition_point(|&n| n < most));
        }
    }

    /// The kinds of pipelines ([`kind`]) in the game's list, and how many of each were drawn with, whole and with the quad mask (`DUVALBR_TEST_KEPT`).
    #[test]
    #[ignore = "needs the lists a run of the game kept"]
    fn what_fades_by_kind() {
        let folder = std::path::PathBuf::from(std::env::var("DUVALBR_TEST_KEPT").expect("the folder of a run"));
        let file = std::fs::read(folder.join(FILE)).expect("the list of a run");
        let real = crate::render::pack::tests::real();
        let pack = crate::render::pack::Pack::open(&real).unwrap();
        let mut kinds = HashMap::<_, [usize; 5]>::new();
        for p in created::pipelines(&real.with_extension("pipelines")).unwrap() {
            let Some(k) = kind(&p) else { continue };
            let n = kinds.entry(k).or_default();
            n[0] += 1;
            n[1] += usize::from(p.pixel.is_none_or(|h| pack.has(h, crate::render::desc::Stage::Quad)));
            n[2] += usize::from(p.graphics.as_ref().is_some_and(|g| g.samples.Count == 4));
        }
        for ((p, quad), _) in Said::of(&file).met {
            if let Some(k) = kind(&p) {
                kinds.entry(k).or_default()[3 + usize::from(quad)] += 1;
            }
        }
        let mut kinds: Vec<_> = kinds.into_iter().collect();
        kinds.sort_by_key(|(_, n)| std::cmp::Reverse((n[4], n[0])));
        println!("(mesh, pixel, targets, depth): listed, with a program for the mask, of four samples, drawn whole, drawn with the mask");
        kinds.iter().for_each(|(k, n)| println!("{k:?}: {n:?}"));
    }

    #[test]
    fn what_is_seen_through_waits_no_longer_than_the_world() {
        let glass = || {
            let mut p = Pipeline { compute: None, mesh: Some(1), pixel: Some(2), graphics: Some(created::plain()), ..Pipeline::compute(0, 0) };
            let g = p.graphics.as_mut().unwrap();
            (g.targets.NumRenderTargets, g.targets.RTFormats[0].0, g.depth_format.0) = (1, 26, WORLD_DEPTH);
            (g.depth.DepthEnable, g.depth.DepthWriteMask.0) = (true.into(), 0);
            g.blend.RenderTarget[0].BlendEnable = true.into();
            p
        };
        let seen = |p: &Pipeline| see_through(p, &kind(p).unwrap());
        assert!(seen(&glass()) && every_frame(&glass()));
        let but = |change: fn(&mut Pipeline)| {
            let mut p = glass();
            change(&mut p);
            seen(&p)
        };
        // What fills the screen; a shadow; an atlas; what is solid; what writes the depth.
        assert!(!but(|p| (p.mesh, p.vertex) = (None, Some(1))));
        assert!(!but(|p| p.graphics.as_mut().unwrap().depth_format.0 = 55));
        assert!(!but(|p| p.graphics.as_mut().unwrap().depth.DepthEnable = false.into()));
        assert!(!but(|p| p.graphics.as_mut().unwrap().blend.RenderTarget[0].BlendEnable = false.into()));
        assert!(!but(|p| p.graphics.as_mut().unwrap().depth.DepthWriteMask.0 = 1));
        assert!(!but(|p| p.graphics.as_mut().unwrap().targets.NumRenderTargets = 0));
    }

    /// Every kind of pass a run drew in (`DUVALBR_TEST_KEPT`): how many pipelines, how many of them blend, how many write depth, and those whose pixel
    /// program is one of `DUVALBR_TEST_PIXELS` (hashes with commas between).
    #[test]
    #[ignore = "needs the lists a run of the game kept"]
    fn what_passes_a_run_drew_in() {
        let folder = std::path::PathBuf::from(std::env::var("DUVALBR_TEST_KEPT").expect("the folder of a run"));
        let file = std::fs::read(folder.join(FILE)).expect("the list of a run");
        let asked: HashSet<u64> = std::env::var("DUVALBR_TEST_PIXELS").unwrap_or_default().split(',').filter_map(|h| u64::from_str_radix(h.trim(), 16).ok()).collect();
        let mut kinds = HashMap::<_, ([usize; 3], Vec<String>)>::new();
        for ((p, quad), _) in Said::of(&file).met {
            let (Some(k), Some(g)) = (kind(&p), p.graphics.as_ref()) else { continue };
            let blends = g.blend.RenderTarget.iter().any(|t| t.BlendEnable.as_bool());
            let writes = g.depth.DepthEnable.as_bool() && g.depth.DepthWriteMask.0 != 0;
            let (n, named) = kinds.entry(k).or_default();
            n[0] += 1;
            n[1] += usize::from(blends);
            n[2] += usize::from(writes);
            if p.pixel.is_some_and(|h| asked.contains(&h)) {
                named.push(format!("{:016x}+{:016x} quad {quad} blends {blends} writes {writes}", p.mesh.or(p.vertex).unwrap_or(0), p.pixel.unwrap_or(0)));
            }
        }
        let mut kinds: Vec<_> = kinds.into_iter().collect();
        kinds.sort_by_key(|(_, (n, _))| std::cmp::Reverse(n[0]));
        println!("(mesh, pixel, targets, depth): pipelines, of them blending, writing depth");
        for (k, (n, named)) in &kinds {
            println!("{k:?}: {n:?}");
            named.iter().for_each(|w| println!("    {w}"));
        }
    }

    #[test]
    fn driving_and_met_states_precede_speculation_without_displacing_local_draws() {
        let met = &created::met()[0];
        let generic = Pipeline::compute(1, 0);
        let compute = Pipeline::compute(0x310a75ecf7e2c0e6, 0);
        let mesh = Pipeline {
            compute: None, mesh: Some(0x7cee7c6ff5849172), pixel: Some(0x498ee7c94137af1e),
            graphics: Some(created::plain()), ..Pipeline::compute(0, 0)
        };
        let other = Pipeline { pixel: Some(1), ..mesh.clone() };
        let names = name_of(&generic, false).to_le_bytes();
        let all = [&generic, met, &other, &compute, &mesh, met, &compute];
        let keys = |pace, own: &[Wanted]| frequent(&names, all, own, pace).iter().map(|(p, q)| name_of(p, *q)).collect::<Vec<_>>();
        assert_eq!(keys(true, &[]), [&compute, &mesh, met, &generic].map(|p| name_of(p, false)));
        assert_eq!(keys(true, &[(compute.clone(), false), (met.clone(), false)]), [&mesh, &generic].map(|p| name_of(p, false)));
        assert_eq!(keys(false, &[]), [name_of(&generic, false)]);
        assert!(frequent(&[], [&other], &[], true).is_empty(), "no missing met descriptions or partial pairs");
    }

    #[test]
    fn spare_slots_use_only_cached_states_of_the_same_programs_and_mask() {
        let variant = |bias| {
            let mut graphics = created::plain();
            // Masked draws normalize the sample mask. The clamp is stored bit for bit.
            graphics.rasterizer.DepthBiasClamp = bias as f32;
            Pipeline { compute: None, mesh: Some(2), pixel: Some(3), graphics: Some(graphics), ..Pipeline::compute(0, 0) }
        };
        let seen = [(variant(0), true)];
        let queued = [(variant(1), true)];
        let wrong = Pipeline { pixel: Some(9), ..variant(2) };
        let mut all = vec![wrong, variant(0), variant(1), variant(2), variant(3), variant(3)];
        all.extend((4..100).map(variant));
        let check = |n| companions(&all, &seen, &queued, n, |p, q| q && p.graphics.as_ref().unwrap().rasterizer.DepthBiasClamp != 2.0);
        assert!(check(0).is_empty());
        assert_eq!(check(1000).len(), 64);
        let keys: Vec<_> = check(2).into_iter().map(|(p, q)| name_of(&p, q)).collect();
        assert_eq!(keys, [3, 4].map(|m| name_of(&variant(m), true)));
        assert!(companions(&all, &seen, &queued, 64, |_, _| false).is_empty());
        let mut equivalent = variant(0);
        equivalent.graphics.as_mut().unwrap().sample_mask = 7;
        assert!(companions([&equivalent], &seen, &queued, 64, |_, _| true).is_empty());
    }

    #[test]
    fn opening_priorities_use_existing_slots_before_the_history_fills_them() {
        let limit = KEPT * 3 / 4;
        let history: Vec<_> = (1..=limit).map(|i| (Pipeline::compute(i as u64, 0), false)).collect();
        let lookup = || (vec![(Pipeline::compute(0, 0), false); 4], vec![(Pipeline::compute(99, 0), false)]);
        let run = |guard, capacity: usize, count| {
            let mut submitted = Vec::new();
            let (personal, priority, general) = queue_opening(&history[..count], guard, |batch, offset| {
                assert_eq!(submitted.len(), offset);
                submitted.extend(batch.iter().take(capacity - offset).map(|(p, _)| p.compute.unwrap()));
                submitted.len()
            }, lookup);
            assert_eq!(submitted.len(), personal + priority.len());
            assert_eq!(general.len(), 1);
            assert_eq!(submitted.iter().filter(|&&x| x == 0).count(), priority.len());
            assert!(submitted.iter().copied().filter(|&x| x != 0).eq(1..=personal as u64));
            (personal, priority.len())
        };
        assert_eq!(run(true, limit, limit), (limit - 4, 4));
        assert_eq!(run(true, limit, 3), (3, 4));
        assert_eq!(run(true, limit, 0), (0, 4));
        assert_eq!(run(true, KEPT / 2 + 1, limit), (KEPT / 2, 1));
        assert_eq!(run(true, 1, limit), (1, 0));
        assert_eq!(run(false, limit, limit), (limit, 0));
    }

    #[test]
    #[ignore = "needs the engine catalog (DUVALBR_TEST_LIST)"]
    fn four_disk_stalls_fit_the_opening_with_or_without_history() {
        let all = created::pipelines(&created::real()).unwrap();
        let pairs = [
            (0x4212796ebece9dc0, 0x149e9a1203ecddb3), (0x46b46ab93a6a860d, 0x8d122d5cf671569a),
            (0x2cfee8b170a0c2a6, 0xd864ccf932d3345d), (0x589d875e0fa1e75e, 0x6e9e6af077418e4b),
        ];
        let targets: Vec<_> = all.iter().filter(|p| p.mesh.zip(p.pixel).is_some_and(|pair| pairs.contains(&pair)))
            .map(|p| (p.clone(), false)).collect();
        assert_eq!(targets.len(), pairs.len());
        let ids: HashSet<_> = targets.iter().map(|(p, q)| name_of(p, *q)).collect();
        assert_eq!(ids.len(), 4);
        assert!(ids.iter().all(|n| SLOW_DRAWS.contains(n)));
        for seen in [0, 2, 4] {
            let mut history: Vec<_> = (1..=KEPT).map(|i| (Pipeline::compute(i as u64, 0), false)).collect();
            history.extend_from_slice(&targets[..seen]);
            prioritize_waits(&mut history);
            let mut found = Vec::new();
            let (personal, early, _) = queue_opening(&history, true, |batch, offset| {
                let n = batch.len().min(KEPT * 3 / 4 - offset);
                found.extend(batch[..n].iter().map(|(p, q)| name_of(p, *q)).filter(|n| ids.contains(n)));
                offset + n
            }, || frequent_split(OFTEN, all.iter().chain(created::met()), &history, true, true));
            assert_eq!(found.len(), 4);
            assert_eq!(found.into_iter().collect::<HashSet<_>>(), ids);
            assert_eq!(personal + early.len(), KEPT * 3 / 4);
        }
    }

    #[test]
    fn rc3_draw_waits_prioritize_only_the_missing_whole_states() {
        let driving = Pipeline {
            compute: None, mesh: Some(0x00fbb3129528954a), pixel: Some(0xb1562aaf361bf3d5),
            graphics: Some(created::plain()), ..Pipeline::compute(0, 0)
        };
        let interior = Pipeline { mesh: Some(0x564f01913edd3343), pixel: Some(0x2f713af317cbcab7), ..driving.clone() };
        let other = Pipeline { pixel: interior.pixel, ..driving.clone() };
        let mut variant = driving.clone();
        variant.graphics.as_mut().unwrap().sample_mask = 7;
        let all = [&other, &driving, &interior, &variant, &driving];
        let own = [(driving.clone(), false), (interior.clone(), true)];
        let names = name_of(&interior, false).to_le_bytes();
        let keys = |pace, guard| {
            let (priority, others) = frequent_split(&names, all, &own, pace, guard);
            [priority, others].map(|list| list.iter().map(|(p, q)| name_of(p, *q)).collect::<Vec<_>>())
        };
        let whole = name_of(&interior, false);
        assert_eq!(keys(true, true), [vec![whole, name_of(&variant, false)], vec![]]);
        assert_eq!(keys(true, false), [vec![], vec![whole]]);
        assert_eq!(keys(false, true), keys(true, false));
    }

    #[test]
    #[ignore = "needs the engine catalog (DUVALBR_TEST_LIST)"]
    fn slow_draws_match_the_catalog_once_and_yield_to_own_draws() {
        let all = created::pipelines(&created::real()).unwrap();
        let slow: HashSet<_> = SLOW_DRAWS.iter().copied().collect();
        assert_eq!(slow.len(), SLOW_DRAWS.len());
        // One recorded state comes from the supplemental catalog used at startup.
        let matching: Vec<_> = all.iter().chain(created::met())
            .filter(|of| [false, true].into_iter().any(|q| slow.contains(&name_of(of, q)))).collect();
        let first = SLOW_DRAWS[0];
        let own = [matching.iter().find_map(|p| [false, true].into_iter()
            .find(|&q| name_of(p, q) == first).map(|q| ((*p).clone(), q))).unwrap()];
        let names: Vec<_> = SLOW_DRAWS.iter().flat_map(|n| n.to_le_bytes()).collect();
        let expected: Vec<_> = SLOW_DRAWS.iter().copied().filter(|&key| key != first).collect();
        let late: Vec<_> = created::met().iter().map(|p| name_of(p, false)).filter(|n| expected.contains(n)).collect();
        let keys = |list: &[Wanted]| list.iter().map(|(p, q)| name_of(p, *q)).collect::<Vec<_>>();
        let mut history = vec![(Pipeline::compute(1, 0), false), own[0].clone(), (Pipeline::compute(2, 0), false)];
        prioritize_waits(&mut history);
        assert_eq!(keys(&history)[0], first);
        assert_eq!((history[1].0.compute, history[2].0.compute), (Some(1), Some(2)));
        for (pace, guard) in [(true, true), (true, false), (false, true)] {
            let (priority, others) = frequent_split(&names, matching.iter().copied().cycle().take(matching.len() * 2), &own, pace, guard);
            let mut early = if pace { late.clone() } else { Vec::new() };
            let rest: Vec<_> = expected.iter().copied().filter(|n| !early.contains(n)).collect();
            if pace && guard {
                early.extend(&rest);
                assert!(others.is_empty());
            } else {
                assert_eq!(keys(&others), rest);
            }
            assert_eq!(keys(&priority), early);
            assert_eq!(priority.len() + others.len(), slow.len() - 1);
            println!("{} known waits, {} from supplemental catalog, {} early, {} general, one already drawn",
                slow.len(), late.len(), priority.len(), others.len());
        }
    }

    #[test]
    #[ignore = "needs the engine catalog (DUVALBR_TEST_LIST)"]
    fn rc3_draw_waits_in_the_engine_catalog() {
        let all = created::pipelines(&created::real()).unwrap();
        let pairs = [(0x00fbb3129528954a, 0xb1562aaf361bf3d5), (0x564f01913edd3343, 0x2f713af317cbcab7)];
        let mut states = HashSet::new();
        for pair in pairs {
            let found: HashSet<_> = all.iter().filter(|p| p.mesh.zip(p.pixel) == Some(pair)).map(|p| name_of(p, false)).collect();
            assert!(!found.is_empty(), "{pair:x?}");
            states.extend(found);
        }
        let (priority, others) = often_split(OFTEN, all.iter().chain(created::met()), &[]);
        let keys = |list: &[Wanted]| list.iter().map(|(p, q)| name_of(p, *q)).collect::<HashSet<_>>();
        let early = keys(&priority);
        let late = keys(&others);
        let guard = super::super::preload::paced() && super::super::dlss_inputs::says("LARP_PC_STUTTER_GUARD");
        println!("guard={guard}: {} catalog entries, {} priority, {} of {} reported states in priority, {} in general list",
            all.len(), early.len(), states.intersection(&early).count(), states.len(), states.intersection(&late).count());
        assert_eq!(states.intersection(&early).count(), if guard { states.len() } else { 0 });
        assert!(states.is_disjoint(&late));
        assert_eq!(early.len(), priority.len());
    }

    #[test]
    #[ignore = "needs the engine catalog (DUVALBR_TEST_LIST)"]
    fn reported_driving_stalls_fit_even_the_shorter_frequent_list() {
        let all = created::pipelines(&created::real()).unwrap();
        let wanted = frequent(OFTEN, all.iter().chain(created::met()), &[], true);
        let first: HashSet<_> = wanted.iter().take(688).map(|(p, q)| name_of(p, *q)).collect();
        let reported: HashSet<_> = all.iter().filter(|p| driving(p, true)).map(|p| name_of(p, false)).collect();
        let late: HashSet<_> = created::met().iter().map(|p| name_of(p, false)).collect();
        println!("{} driving states, {} late-created states", reported.len(), late.len());
        assert!(reported.len() >= 18 && reported.is_subset(&first) && late.is_subset(&first));
        assert_eq!(wanted.iter().map(|(p, q)| name_of(p, *q)).collect::<HashSet<_>>().len(), wanted.len());
    }

    #[test]
    fn what_others_drew_with_is_found_by_its_name() {
        let all = [compute(7), pair(1, 2), pair(3, 4)].map(|w| of(&w));
        let named = [(&all[2], true), (&all[0], false), (&all[1], false), (&of(&pair(8, 9)), false)];
        let names: Vec<u8> = named.iter().flat_map(|(p, quad)| name_of(p, *quad).to_le_bytes()).collect();
        assert_eq!(hashes(&often(&names, &all, &[])), [(3, 4, true), (7, 0, false), (1, 2, false)]);
        // (What this PC has drawn with itself is known already, in that form.)
        assert_eq!(hashes(&often(&names, &all, &[(all[0].clone(), false), (all[2].clone(), false)])), [(3, 4, true), (1, 2, false)]);
        let own: HashSet<_> = OFTEN.as_chunks::<16>().0.iter().collect();
        assert!(OFTEN.len().is_multiple_of(16) && own.len() == OFTEN.len() / 16 && own.len() > 3000);
    }

    /// What the classic version calls a pipeline in its lists (`crates/larp-gpu/src/pipeline/make.rs`, `key_of`; `host.rs`, `describe`).
    /// (Its list has the programs in the engine's order, which is one of two.)
    fn classic(p: &Pipeline, pixel_first: bool) -> String {
        use windows::Win32::Graphics::Direct3D12::*;
        let mut sum = blake3::Hasher::new();
        let mut programs = [("compute", p.compute), ("vertex", p.vertex), ("mesh", p.mesh), ("pixel", p.pixel)];
        if pixel_first {
            programs.reverse();
        }
        for (stage, hash) in programs {
            hash.iter().for_each(|h| _ = sum.update(stage.as_bytes()).update(format!("{h:016x}").as_bytes()));
        }
        if let Some(g) = &p.graphics {
            let d = &g.depth;
            let depth = D3D12_DEPTH_STENCIL_DESC {
                DepthEnable: d.DepthEnable,
                DepthWriteMask: d.DepthWriteMask,
                DepthFunc: d.DepthFunc,
                StencilEnable: d.StencilEnable,
                StencilReadMask: d.StencilReadMask,
                StencilWriteMask: d.StencilWriteMask,
                FrontFace: d.FrontFace,
                BackFace: d.BackFace,
            };
            let bias = g.rasterizer.DepthBias;
            let rasterizer = D3D12_RASTERIZER_DESC { DepthBias: if g.depth_format.0 == 118 { bias.saturating_mul(256) } else { bias }, ..g.rasterizer };
            let bounds = if d.DepthBoundsTestEnable.as_bool() { " depth-bounds" } else { "" };
            let input = |i: &crate::render::desc::Input| {
                let name = std::ffi::CStr::from_bytes_until_nul(&i.name).unwrap();
                format!("{name:?} {} {} {} {} {} {}", i.index, i.format.0, i.slot, i.offset, i32::from(i.per_instance), i.step)
            };
            let inputs: Vec<String> = g.inputs.iter().map(input).collect();
            let text = format!(
                "{:?} {} {rasterizer:?} {depth:?}{bounds} {inputs:?} {} {} {:?} {} {:?}",
                g.blend, g.sample_mask, g.strip_cut.0, g.topology, g.targets, g.depth_format.0, g.samples
            );
            sum.update(text.as_bytes());
        }
        sum.finalize().to_hex()[..32].to_owned()
    }

    /// `DUVALBR_TEST_CLASSIC`: a folder of the classic version's lists (`created-pipelines.bin`, `drawn-pipelines.txt`, `drawn-runs.txt`), `DUVALBR_TEST_KEPT`:
    /// one of this renderer's (`drawn.bin`); several of either with `;` between. What they and the list so far have goes into the list.
    #[test]
    #[ignore = "writes a file of the source, from the lists runs of the game kept"]
    fn what_was_drawn_with_is_written_down_for_others() {
        let folders = |name: &str| std::env::var(name).unwrap_or_default().split(';').filter(|f| !f.is_empty()).map(std::path::PathBuf::from).collect::<Vec<_>>();
        let mut times = HashMap::<Name, (usize, usize)>::new();
        for folder in folders("DUVALBR_TEST_CLASSIC") {
            let read = |file: &str| std::fs::read_to_string(folder.join(file)).unwrap_or_default();
            // (In how many runs each was drawn with; the older list says only that it was.)
            let mut drawn = HashMap::<String, usize>::new();
            read("drawn-pipelines.txt").lines().for_each(|l| _ = drawn.entry(l.trim().to_owned()).or_default());
            read("drawn-runs.txt").lines().filter_map(|l| l.split_once(' ')).for_each(|(key, _)| *drawn.entry(key.to_owned()).or_default() += 1);
            let (all, mut found) = (drawn.len(), 0);
            for p in created::pipelines(&folder.join("created-pipelines.bin")).expect("the classic version's list") {
                let whole = [false, true].map(|first| classic(&p, first));
                let masked = whole.each_ref().map(|key| blake3::hash(format!("{key} quad mask").as_bytes()).to_hex()[..32].to_owned());
                for (key, quad) in whole.map(|key| (key, false)).into_iter().chain(masked.map(|key| (key, true))) {
                    if let Some(runs) = drawn.remove(&key) {
                        found += 1;
                        times.entry(name_of(&p, quad)).or_default().0 += runs + 1;
                    }
                }
            }
            println!("{found} of {all} that {} names are found", folder.display());
        }
        for folder in folders("DUVALBR_TEST_KEPT") {
            let have = std::fs::read(folder.join(FILE)).expect("the list of a run");
            let said = Said::of(&have);
            println!("{} in {}", said.met.len(), folder.display());
            said.met.iter().for_each(|((p, quad), _)| times.entry(name_of(p, *quad)).or_default().0 += 1);
        }
        for (i, name) in OFTEN.as_chunks::<16>().0.iter().enumerate() {
            times.entry(Name::from_le_bytes(*name)).or_default().1 = OFTEN.len() - i;
        }
        let mut names: Vec<_> = times.into_iter().collect();
        names.sort_unstable_by_key(|(name, (runs, before))| (std::cmp::Reverse((*runs, *before)), *name));
        let bytes: Vec<u8> = names.iter().flat_map(|(n, _)| n.to_le_bytes()).collect();
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/often.bin"), bytes).unwrap();
        println!("{} names", names.len());
    }

    /// How much of the preparation the compute programs are, and what the list of what is often drawn with finds.
    #[test]
    #[ignore = "needs the pack and its list"]
    fn what_comes_first_before_play() {
        let gpu = crate::render::testgpu::Gpu::get().expect("a card");
        let real = crate::render::pack::tests::real();
        let pack = std::sync::Arc::new(crate::render::pack::Pack::open(&real).unwrap());
        let pipelines = Pipelines::new(&gpu.device, pack.clone(), 0).unwrap();
        let all = created::pipelines(&real.with_extension("pipelines")).unwrap();
        let found = often(OFTEN, &all, &[]);
        let quads = found.iter().filter(|(_, quad)| *quad).count();
        println!("{} of the {} often drawn with are found, {quads} of them with the mask, {} of compute", found.len(), OFTEN.len() / 16, found.iter().filter(|(p, _)| p.compute.is_some()).count());
        let work = |all: &mut dyn Iterator<Item = &Pipeline>| all.fold((0, 0u64), |(n, ms), p| (n + 1, ms + u64::from(pipelines.work(p))));
        println!("compute programs of the pack: {:?} (how many, ms of a thread)", work(&mut crate::render::prepare::alone(&pack).iter()));
        println!("of the engine's list: {:?}; often: {:?}", work(&mut all.iter().filter(|p| p.compute.is_some())), work(&mut found.iter().map(|(p, _)| p).filter(|p| p.compute.is_some())));
        let mut kinds: HashMap<_, usize> = HashMap::new();
        found.iter().filter(|(p, quad)| *quad && !may_fade(p)).for_each(|(p, _)| *kinds.entry(kind(p)).or_default() += 1);
        println!("fades, but is not known as the world's: {kinds:?}");
        for (what, first) in [("alone", Vec::new()), ("with those often drawn with", found.clone())] {
            let order = in_order(all.clone(), first);
            println!("a first start prepares, {what}: {} forms, {} with the mask", order.len(), order.iter().filter(|(_, (_, quad))| *quad).count());
        }
        let mut seen = HashSet::new();
        println!("all pairs of programs: {:?}", work(&mut all.iter().filter(|p| seen.insert([p.compute, p.mesh, p.vertex, p.pixel]))));
    }

    /// (`start.rs` makes all of the pack's ahead, and leaves out by name what this PC drew with.)
    #[test]
    fn a_compute_program_of_the_pack_has_the_name_of_the_engines() {
        assert_eq!(name_of(&Pipeline::compute(7, 0), false), name_of(&of(&compute(7)), false));
        assert_ne!(name_of(&Pipeline::compute(8, 0), false), name_of(&of(&compute(7)), false));
        let all = [7, 8, 9].map(|hash| Pipeline::compute(hash, 0)).to_vec();
        assert_eq!(hashes(&rest_of_compute(all, &[(of(&compute(8)), false)])), [(7, 0, false), (9, 0, false)]);
    }

    #[test]
    fn a_full_drawn_queue_drops_only_hints_and_leaves_new_names_retryable() {
        let (to_write, waiting) = sync_channel(1);
        let drawn = Drawn {
            known: RwLock::default(), to_write: Some(to_write), writer: None, asynchronous: true, skipped: Arc::default(),
        };
        let note = |hash| drawn.note(&of(&compute(hash)), false, &compute(hash));
        note(1);
        note(1);
        note(2);
        drawn.lately(&[1]);
        assert_eq!((drawn.len(), drawn.skipped.load(Relaxed)), (1, 2));
        assert_eq!(waiting.try_recv().unwrap().entry.bytes(), record(&compute(1), 0));
        note(2);
        assert_eq!(waiting.try_recv().unwrap().entry.bytes(), record(&compute(2), 0));
        drop(waiting);
        note(3);
        assert_eq!(drawn.len(), 2);
    }

    /// A first drive in the world, after a run that only saw the menu: all it met is there at the next start, before what others drew with.
    #[test]
    fn what_a_first_drive_met_is_made_ahead_at_the_next_start() {
        let at = folder("drawn-first-drive");
        let _ = std::fs::remove_dir_all(&at);
        let drive = |hashes: std::ops::Range<u64>| {
            let (mut drawn, before) = Drawn::open(&at).unwrap();
            // (Each is on its way to the file before the next: how full the queue may be is another test's.)
            drawn.asynchronous = false;
            hashes.for_each(|hash| drawn.note(&of(&compute(hash)), false, &compute(hash)));
            before
        };
        assert!(drive(1..20).is_empty());
        assert_eq!(drive(20..4252).len(), 19);
        let before = drive(0..0);
        assert_eq!(hashes(&before), (1..4252).map(|hash| (hash, 0, false)).collect::<Vec<_>>());
        let others: Vec<_> = (4000..4300).map(|hash| of(&compute(hash))).collect();
        let names: Vec<u8> = others.iter().flat_map(|p| name_of(p, false).to_le_bytes()).collect();
        assert_eq!(hashes(&frequent(&names, &others, &before, true)), (4252..4300).map(|hash| (hash, 0, false)).collect::<Vec<_>>());
        std::fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn racing_notes_write_once_before_recency_in_both_modes() {
        let at = folder("drawn-workers");
        for asynchronous in [false, true] {
            let (mut drawn, _) = Drawn::open(&at).unwrap();
            drawn.asynchronous = asynchronous;
            let words = compute(14);
            let p = of(&words);
            std::thread::scope(|scope| {
                for _ in 0..8 {
                    scope.spawn(|| drawn.note(&p, false, &words));
                }
            });
            drawn.lately(&[name_of(&p, false)]);
            drop(drawn);
            let bytes = std::fs::read(at.join(FILE)).unwrap();
            let said = Said::of(&bytes);
            assert_eq!(said.lists, [(1, vec![0])]);
            assert_eq!(bytes.len(), TAG.len() + BEFORE * 2 + words.len() + 32);
            std::fs::remove_dir_all(&at).unwrap();
        }
    }

    #[test]
    fn what_was_drawn_with_is_known_the_next_time() {
        let at = folder("drawn");
        let (drawn, before) = Drawn::open(&at).expect("a list");
        assert!(before.is_empty() && drawn.len() == 0);
        for (words, quad) in [(compute(7), false), (pair(1, 2), false), (pair(1, 2), true), (compute(7), false)] {
            drawn.note(&of(&words), quad, &words);
        }
        assert_eq!(drawn.len(), 3);
        drop(drawn);
        let all = [(7, 0, false), (1, 2, false), (1, 2, true)];
        let (drawn, before) = Drawn::open(&at).expect("a list");
        assert_eq!(hashes(&before), all);
        // What is known is not written again.
        drawn.note(&of(&compute(7)), false, &compute(7));
        drop(drawn);
        let path = at.join(FILE);
        let len = std::fs::metadata(&path).unwrap().len();
        // Killed while it wrote the last one: the others stay, and what comes goes behind them.
        OpenOptions::new().write(true).open(&path).unwrap().set_len(len - 1).unwrap();
        let (drawn, before) = Drawn::open(&at).expect("a list");
        assert_eq!(hashes(&before), all[..2]);
        drawn.note(&of(&pair(1, 2)), true, &pair(1, 2));
        drop(drawn);
        assert_eq!((hashes(&Drawn::open(&at).expect("a list").1), std::fs::metadata(&path).unwrap().len()), (all.to_vec(), len));
        // Something else under its name begins anew.
        std::fs::write(&path, b"something else").unwrap();
        assert!(Drawn::open(&at).expect("a list").1.is_empty());
        assert_eq!(std::fs::read(&path).unwrap(), TAG);
        let _ = std::fs::remove_dir_all(&at);
    }

    #[test]
    fn what_was_drawn_with_last_comes_first() {
        let at = folder("lately");
        let names = |all: &[u64]| all.iter().map(|&h| name_of(&of(&compute(h)), false)).collect::<Vec<_>>();
        let open = || {
            let (drawn, all) = Drawn::open(&at).expect("a list");
            (drawn, all.iter().map(|(p, _)| p.compute.unwrap()).collect::<Vec<_>>())
        };
        let note = |d: &Drawn, all: &[u64]| all.iter().for_each(|&h| d.note(&of(&compute(h)), false, &compute(h)));
        let (drawn, _) = open();
        note(&drawn, &[1, 2, 3, 4, 5]);
        drawn.lately(&[]);
        drawn.lately(&names(&[5, 2]));
        note(&drawn, &[6]);
        // (Nobody described 99.)
        drawn.lately(&names(&[3, 99, 6]));
        note(&drawn, &[7]);
        drop(drawn);
        let path = at.join(FILE);
        let have = std::fs::read(&path).unwrap();
        assert_eq!(open().1, [3, 6, 7, 5, 2, 1, 4]);
        assert_eq!(std::fs::read(&path).unwrap(), have, "nothing was to be done");
        // A version that knows no lists reads each record as a description, and passes over what is none.
        let (mut rest, mut kinds) = (&have[TAG.len()..], Vec::new());
        while let Some((words, kind)) = one(rest) {
            rest = &rest[BEFORE + words.len()..];
            kinds.push((kind, created::pipeline(words).is_ok()));
        }
        assert!(rest.is_empty() && kinds.iter().all(|(kind, reads)| (*kind != USED) == *reads), "{kinds:?}");
        // Too much of lists: the file is written anew in the order they say. What was met then and not drawn with since goes behind.
        let (drawn, _) = open();
        drawn.lately(&vec![names(&[3])[0]; LISTS / 16 + 1]);
        drop(drawn);
        assert!(std::fs::metadata(&path).unwrap().len() > LISTS as u64);
        let order = [3, 6, 5, 2, 1, 4, 7];
        let (drawn, all) = open();
        assert_eq!(all, order);
        assert!(std::fs::metadata(&path).unwrap().len() < 1000 && !path.with_extension("new").exists());
        note(&drawn, &[8, 3]);
        drop(drawn);
        assert_eq!(open().1, [&order[..], &[8]].concat());
        let _ = std::fs::remove_dir_all(&at);
    }

    #[test]
    fn what_is_near_to_what_was_drawn_with_is_compiled_first() {
        let all = [pair(8, 9), pair(1, 9), compute(7), pair(1, 4), pair(1, 2), pair(3, 4)].map(|w| of(&w));
        let drawn = vec![(of(&pair(1, 2)), true), (of(&pair(3, 4)), false)];
        // (In one form drawn with, in the other not yet.)
        let whole = [(1, 2, true), (3, 4, false), (1, 4, false), (1, 2, false), (1, 9, false), (8, 9, false), (7, 0, false)];
        // One faded, so all of its kind may; a compute program draws nothing.
        let masked = [(3, 4, true), (1, 4, true), (1, 9, true), (8, 9, true)];
        let fast = in_order_fast(all.to_vec(), drawn.clone());
        let came = in_order(all.to_vec(), drawn);
        let names = |order: &[(u8, Wanted)]| order.iter().map(|(tier, (p, quad))| (*tier, name_of(p, *quad))).collect::<Vec<_>>();
        assert_eq!(names(&came), names(&fast));
        assert!(came.is_sorted_by_key(|(when, _)| *when));
        let hashes = |came: Vec<(u8, Wanted)>| hashes(&came.into_iter().map(|(_, of)| of).collect::<Vec<_>>());
        assert_eq!(hashes(came), [&whole[..], &masked].concat());
        // Nothing did, or only what draws into something else.
        assert_eq!(hashes(in_order(vec![of(&pair(1, 2))], Vec::new())), [(1, 2, false)]);
        let mut other = of(&pair(3, 4));
        other.graphics.as_mut().unwrap().depth_format.0 = 20;
        assert_eq!(hashes(in_order(vec![of(&pair(1, 2))], vec![(other, true)])), [(3, 4, true), (1, 2, false)]);
        // The world's fade in a first start, too.
        let mut world = of(&pair(5, 6));
        let g = world.graphics.as_mut().unwrap();
        g.targets.NumRenderTargets = 3;
        g.targets.RTFormats[..3].iter_mut().zip(WORLD[2]).for_each(|(to, f)| to.0 = *f);
        g.depth_format.0 = WORLD_DEPTH;
        assert_eq!(hashes(in_order(vec![of(&pair(1, 2)), world], Vec::new())), [(1, 2, false), (5, 6, false), (5, 6, true)]);
    }

    #[test]
    fn driving_entries_precede_general_often_list() {
        let stall = of(&compute(0x2208774ed8919ab6));
        let general = of(&compute(0x1234));
        let names = name_of(&general, false).to_le_bytes();
        let (priority, others) = frequent_split(&names, [&general, &stall], &[], true, true);
        assert_eq!(hashes(&priority), [(0x2208774ed8919ab6, 0, false)]);
        assert_eq!(hashes(&others), [(0x1234, 0, false)]);
        let (priority, others) = frequent_split(&names, [&general, &stall], &[], false, true);
        assert!(priority.is_empty());
        assert_eq!(hashes(&others), [(0x1234, 0, false)]);
    }
}
