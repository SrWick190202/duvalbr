// Original DUVALBR changes © 2026 SrWick190202. See ATTRIBUTION.md, section 7(b).
//! What the card's compiler made of pipelines, on disk (`docs/PC_RENDER.md`, "Pipelines before play").
//!
//! The compiler takes a fifth of a second for programs it has not seen, for some several seconds; given what came of them the last time it
//! takes some thousandths. The driver keeps such things of its own accord, but no more of them than it likes and no longer. The game has
//! more than 80,000 pipelines, so they are kept here: [`CODE`] has what was made ("blobs"), one behind the other; [`LIST`] has an entry for
//! each, with its name, its place and sums over both. Both files begin with the same [`HEAD`] bytes, which name the card, its driver and
//! the build of Direct3D: nothing of another one's is of use, and with another they begin anew.
//!
//! Both are written at their ends only, a blob before its entry. So what a run leaves that is killed is whole up to some entry, and what
//! stands behind that one is cut off when the files are opened next. Of two entries with a name the later counts.
//! Concurrent pipeline index lookups adapted from Ememas07/tequila (GPL-3.0-or-later).
use std::fs::{File, OpenOptions};
use std::hash::Hasher;
use std::os::windows::fs::{FileExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::{Acquire, Relaxed, Release}};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, RwLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Graphics::Direct3D12::ID3D12Device;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter1, IDXGIDevice, IDXGIFactory4};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{CreateFileMappingW, FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, PAGE_READONLY, UnmapViewOfFile};
use windows::core::{Interface, w};

use super::fast::{Map, Sum};
use super::prepare::Access;
use crate::system::{Patience, roomy};

pub(super) const CODE: &str = "pipelines.bin";
pub(super) const LIST: &str = "pipelines.list";
const TAG: &[u8; 8] = b"HPCPIPE1";
/// The bytes in front, in both files.
pub(super) const HEAD: usize = 64;
/// An entry: the blob's name (16), its place in the file and its length (8 each), its sum, and the sum of all that (8 each).
const ENTRY: usize = 48;
/// Blobs that wait to be written, at the most. Whoever has one more waits.
const WAITING: usize = 256;
const FAST_WAITING: usize = 2048;
const QUEUED_BYTES: usize = 64 << 20;
const READ_ENTRIES: usize = 65_536;
const BATCH_BYTES: usize = 4 << 20;
const BATCH_ENTRIES: usize = 256;
/// Others may read the files, not write them.
const SHARE_READ: u32 = 1;

pub(super) type Name = u128;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    at: u64,
    len: u64,
    sum: u64,
}

/// The validated prefix at startup. Both writer modes append beyond this view, even for replacements.
struct Prefix {
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    len: usize,
}

// SAFETY: the view is read-only, the file denies other writers and only its owner unmaps it.
unsafe impl Send for Prefix {}
// SAFETY: all readers borrow the view and the writer never modifies the mapped bytes.
unsafe impl Sync for Prefix {}

impl Prefix {
    fn map(code: &File, end: u64) -> windows::core::Result<Self> {
        // SAFETY: after recovery the file is exactly `end` bytes long. Use the writer's handle
        // so SHARE_READ can still exclude any other writer. The view retains the mapping.
        unsafe {
            let mapping = CreateFileMappingW(HANDLE(code.as_raw_handle()), None, PAGE_READONLY, 0, 0, None)?;
            let view = MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, end as usize);
            let error = view.Value.is_null().then(windows::core::Error::from_thread);
            let _ = CloseHandle(mapping);
            if let Some(why) = error {
                return Err(why);
            }
            Ok(Self { view, len: end as usize })
        }
    }

    fn get(&self, place: Place) -> Option<&[u8]> {
        let end = place.at.checked_add(place.len)?;
        if end > self.len as u64 {
            return None;
        }
        // SAFETY: this range is wholly within the immutable view, which outlives the borrow.
        Some(unsafe { std::slice::from_raw_parts(self.view.Value.cast::<u8>().add(place.at as usize), place.len as usize) })
    }
}

impl Drop for Prefix {
    fn drop(&mut self) {
        // SAFETY: the writer has joined and the view has no remaining readers.
        if let Err(why) = unsafe { UnmapViewOfFile(self.view) } {
            tracing::warn!(%why, "PC renderer: could not unmap the pipeline cache");
        }
    }
}

/// See the module.
pub(crate) struct Compiled {
    prefix: Option<Prefix>,
    code: Arc<File>,
    known: Arc<RwLock<Map<Name, Place>>>,
    shared_reads: bool,
    /// Names of blobs that wait to be written.
    coming: Arc<Coming>,
    /// (Gone first when this goes: then the writer writes what waits and ends.)
    to_write: Option<Sink>,
    writer: Option<JoinHandle<()>>,
    counts: Arc<Counts>,
}

struct Sink {
    send: SyncSender<Pending>,
    budget: Option<Arc<Budget>>,
}
#[derive(Default)]
struct Budget {
    bytes: Mutex<usize>,
    room: Condvar,
}

struct Permit(Arc<Budget>, usize);

impl Budget {
    fn reserve(self: &Arc<Self>, capacity: usize) -> Permit {
        // An exceptionally large blob must be able to go through by itself.
        let charge = capacity.min(QUEUED_BYTES);
        let mut used = self.room.wait_while(lock(&self.bytes), |used| *used + charge > QUEUED_BYTES).unwrap_or_else(PoisonError::into_inner);
        *used += charge;
        Permit(self.clone(), charge)
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        *lock(&self.0.bytes) -= self.1;
        self.0.room.notify_all();
    }
}

struct Pending {
    name: Name,
    blob: Vec<u8>,
    sum: Option<u64>,
    _permit: Option<Permit>,
}

/// A replacement can arrive before the previous blob of the same name has been written.
struct Coming {
    names: Access<Map<Name, usize>>,
    coming_len: AtomicUsize,
}

impl Coming {
    fn new(fast: bool) -> Self {
        Self { names: Access::new(Map::default(), fast), coming_len: AtomicUsize::new(0) }
    }

    fn begin(&self, name: Name) {
        self.names.write(|names| {
            *names.entry(name).or_default() += 1;
            self.coming_len.fetch_add(1, Release);
        });
    }

    fn end(&self, name: Name) {
        self.finish(std::iter::once(name));
    }

    fn finish(&self, done: impl Iterator<Item = Name>) {
        self.names.write(|names| {
            let mut drained = 0;
            for name in done {
                let Some(count) = names.get_mut(&name) else {
                    // It was never counted in, so the number of those that wait must not go down for it either.
                    tracing::warn!("PC renderer: a pipeline was written that nobody waited for: {name:032x}");
                    continue;
                };
                drained += 1;
                *count -= 1;
                if *count == 0 {
                    names.remove(&name);
                }
            }
            // Publish a drained queue only after the writer has updated the on-disk index.
            self.coming_len.fetch_sub(drained, Release);
        });
    }

    fn contains(&self, name: Name, shared_reads: bool) -> bool {
        (!shared_reads || self.coming_len.load(Acquire) != 0) && self.names.read(|names| names.contains_key(&name))
    }
}

#[derive(Default)]
struct Counts {
    found: AtomicU64,
    refused: AtomicU64,
    damaged: AtomicU64,
    written: AtomicU64,
    bytes: AtomicU64,
    not_written: AtomicU64,
}

/// Which build of Direct3D this process runs with: when it was built and how large it is. (Windows has one, a program may bring a newer one
/// along, and neither takes what the other wrote.) Zero before there is a device.
fn runtime() -> [u8; 8] {
    // SAFETY: a loaded module begins with its headers, and this one stays loaded for as long as there is a device.
    unsafe {
        let Ok(core) = GetModuleHandleW(w!("D3D12Core.dll")) else { return [0; 8] };
        let at = |offset: usize| core.0.cast::<u8>().add(offset).cast::<u32>().read_unaligned();
        let head = at(0x3c) as usize;
        let mut of = [0; 8];
        of[..4].copy_from_slice(&at(head + 8).to_le_bytes());
        of[4..].copy_from_slice(&at(head + 0x50).to_le_bytes());
        of
    }
}

/// The bytes both files begin with, for the card a device is of, the driver it has now and the Direct3D that made it.
pub(super) fn card(device: &ID3D12Device) -> Result<[u8; HEAD], String> {
    // SAFETY: plain queries.
    let (of, driver) = unsafe {
        let factory: IDXGIFactory4 = CreateDXGIFactory1().map_err(|e| format!("the list of cards: {e}"))?;
        let adapter: IDXGIAdapter1 = factory.EnumAdapterByLuid(device.GetAdapterLuid()).map_err(|e| format!("the device's card: {e}"))?;
        (adapter.GetDesc1().map_err(|e| format!("the card's description: {e}"))?, adapter.CheckInterfaceSupport(&IDXGIDevice::IID).unwrap_or(0))
    };
    let mut head = [0; HEAD];
    head[..8].copy_from_slice(TAG);
    for (i, word) in [of.VendorId, of.DeviceId, of.SubSysId, of.Revision].into_iter().enumerate() {
        head[8 + 4 * i..][..4].copy_from_slice(&word.to_le_bytes());
    }
    head[24..32].copy_from_slice(&driver.to_le_bytes());
    head[32..40].copy_from_slice(&runtime());
    Ok(head)
}

fn sum(bytes: &[u8]) -> u64 {
    let mut s = Sum::default();
    s.write(bytes);
    s.write_usize(bytes.len());
    s.finish()
}

/// A name for some bytes: FNV-1a in 128 bits. More can be added to one that is there.
pub(super) fn name(from: Name, bytes: &[u8]) -> Name {
    bytes.iter().fold(from, |n, &b| (n ^ Name::from(b)).wrapping_mul(0x0100_0000_0000_0000_0000_013b))
}

/// Where names begin.
pub(super) const NAMELESS: Name = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;

fn entry(name: Name, p: Place) -> [u8; ENTRY] {
    let mut e = [0; ENTRY];
    e[..16].copy_from_slice(&name.to_le_bytes());
    for (i, n) in [p.at, p.len, p.sum].into_iter().enumerate() {
        e[16 + 8 * i..][..8].copy_from_slice(&n.to_le_bytes());
    }
    let all = sum(&e[..40]);
    e[40..].copy_from_slice(&all.to_le_bytes());
    e
}

fn read_entry(e: &[u8; ENTRY]) -> Option<(Name, Place)> {
    let (name, rest) = e.split_first_chunk()?;
    let [at, len, of_blob, all] = *rest.as_chunks().0 else { return None };
    let place = Place { at: u64::from_le_bytes(at), len: u64::from_le_bytes(len), sum: u64::from_le_bytes(of_blob) };
    (u64::from_le_bytes(all) == sum(&e[..40])).then(|| (Name::from_le_bytes(*name), place))
}

fn write_all(file: &File, mut bytes: &[u8], mut at: u64) -> std::io::Result<()> {
    while !bytes.is_empty() {
        let n = file.seek_write(bytes, at)?;
        if n == 0 {
            return Err(std::io::ErrorKind::WriteZero.into());
        }
        (bytes, at) = (&bytes[n..], at + n as u64);
    }
    Ok(())
}

fn read_all(file: &File, bytes: &mut [u8], mut at: u64) -> std::io::Result<()> {
    let mut done = 0;
    while done < bytes.len() {
        let n = file.seek_read(&mut bytes[done..], at)?;
        if n == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        (done, at) = (done + n, at + n as u64);
    }
    Ok(())
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// DUVALBR changes © 2026 SrWick190202. See ATTRIBUTION.md, section 7(b).
// Keep the original, contiguous list readable by earlier releases. A new
// name can point to an existing main entry. No reference may replace a
// main entry, even after a rollback or a driver refusing a cached blob.
pub(super) const REFS: &str = "pipelines.refs";
const SLOTS: usize = 4096;
struct Sharing {
    refs: Option<File>,
    end: u64,
    // Bounded hints for the writer only. No per-frame work, no retained blobs.
    recent: Vec<Option<(Name, Place)>>,
    // Only the separate preparation process indexes distant matches as well.
    older: Option<Map<u64, (Name, Place)>>,
}

fn reference(name: Name, owner: Name, place: Place) -> [u8; ENTRY] {
    let mut row = entry(owner, place);
    let owner_sum: [u8; 8] = row[40..].try_into().unwrap();
    row[..16].copy_from_slice(&name.to_le_bytes());
    row[16..32].copy_from_slice(&owner.to_le_bytes());
    row[32..40].copy_from_slice(&owner_sum);
    let all = sum(&row[..40]);
    row[40..].copy_from_slice(&all.to_le_bytes());
    row
}

impl Sharing {
    fn load(&mut self, file: File, head: &[u8; HEAD], reset: bool, writable: bool, known: &mut Map<Name, Place>) -> std::io::Result<()> {
        let len = file.metadata()?.len();
        let mut have = [0; HEAD];
        if !reset && len >= HEAD as u64 {
            read_all(&file, &mut have, 0)?;
        }
        if reset || len < HEAD as u64 || have != *head {
            if !writable { return Ok(()); }
            file.set_len(0)?;
            write_all(&file, head, 0)?;
        } else {
            let mut buf = vec![0; ENTRY * 1024];
            'scan: while len - self.end >= ENTRY as u64 {
                let n = (len - self.end).min(buf.len() as u64) as usize;
                read_all(&file, &mut buf[..n], self.end)?;
                for row in buf[..n].as_chunks::<ENTRY>().0 {
                    if read_entry(row).is_none() { break 'scan; }
                    let name = Name::from_le_bytes(row[..16].try_into().unwrap());
                    let owner = Name::from_le_bytes(row[16..32].try_into().unwrap());
                    if let Some(&place) = known.get(&owner)
                        && *row == reference(name, owner, place)
                    {
                        known.entry(name).or_insert(place);
                    }
                    self.end += ENTRY as u64;
                }
            }
            if writable && self.end != len { file.set_len(self.end)?; }
        }
        if writable { self.refs = Some(file); }
        Ok(())
    }

    fn remember(&mut self, name: Name, place: Place) {
        let slot = &mut self.recent[place.sum as usize % SLOTS];
        if let Some((old, p)) = slot.replace((name, place))
            && let Some(older) = &mut self.older
        {
            older.insert(p.sum, (old, p));
        }
    }

    // A matching sum is only a hint. Compare the bytes in the current batch
    // or on disk, without allocating another copy of a large pipeline.
    fn identical(&self, code: &File, end: u64, batch: &[u8], blob: &[u8], checksum: u64) -> Option<(Name, Place)> {
        let (owner, p) = self.recent[checksum as usize % SLOTS]
            .filter(|(_, p)| p.sum == checksum)
            .or_else(|| self.older.as_ref()?.get(&checksum).copied())?;
        if p.sum != checksum || p.len != blob.len() as u64 { return None; }
        if p.at >= end {
            let start = (p.at - end) as usize;
            if batch.get(start..start.checked_add(blob.len())?)? != blob { return None; }
        } else {
            let mut scratch = [0u8; 16384];
            let mut at = p.at;
            for chunk in blob.chunks(scratch.len()) {
                let b = &mut scratch[..chunk.len()];
                read_all(code, b, at).ok()?;
                if b != chunk { return None; }
                at += chunk.len() as u64;
            }
        }
        Some((owner, p))
    }
}

struct Files<'a> {
    code: &'a File,
    list: &'a File,
    end: u64,
    list_end: u64,
    sharing: Sharing,
}

impl Files<'_> {
    fn write_batches(&mut self, waiting: Receiver<Pending>, folder: &Path, known: &RwLock<Map<Name, Place>>, coming: &Coming, counts: &Counts, fast: bool) {
        let mut code = Vec::new();
        let mut list = Vec::new();
        let mut refs = Vec::new();
        let mut places = Vec::new();
        let mut next = None;
        let (mut room, mut since_check, mut intact) = (true, 16, true);
        while let Some(first) = next.take().or_else(|| waiting.recv().ok()) {
            code.clear();
            list.clear();
            refs.clear();
            places.clear();
            let mut add = |item: &Pending, batch: &[u8]| {
                let checksum = item.sum.unwrap_or_else(|| sum(&item.blob));
                if let Some((owner, place)) = self.sharing.identical(self.code, self.end, batch, &item.blob, checksum) {
                    let previous = places.iter().rev().find(|&&(n, _)| n == item.name).map(|&(_, p)| p)
                        .or_else(|| known.read().unwrap_or_else(PoisonError::into_inner).get(&item.name).copied());
                    if previous == Some(place) || previous.is_none() && self.sharing.refs.is_some() {
                        if previous.is_none() { refs.extend_from_slice(&reference(item.name, owner, place)); }
                        places.push((item.name, place));
                        return false;
                    }
                }
                let place = Place { at: self.end + batch.len() as u64, len: item.blob.len() as u64, sum: checksum };
                self.sharing.remember(item.name, place);
                list.extend_from_slice(&entry(item.name, place));
                places.push((item.name, place));
                true
            };
            let copy = add(&first, &[]);
            let bytes = if !fast || first.blob.len() >= BATCH_BYTES {
                // During play write directly, with no batch buffer or timer.
                if copy { &first.blob[..] } else { &[] }
            } else {
                if copy { code.extend_from_slice(&first.blob); }
                let until = Instant::now() + Duration::from_millis(8);
                for _ in 1..BATCH_ENTRIES {
                    let item = waiting.try_recv().ok().or_else(|| waiting.recv_timeout(until.saturating_duration_since(Instant::now())).ok());
                    let Some(item) = item else { break };
                    if item.blob.len() > BATCH_BYTES - code.len() {
                        next = Some(item);
                        break;
                    }
                    if add(&item, &code) { code.extend_from_slice(&item.blob); }
                }
                &code[..]
            };
            if since_check >= 16 {
                room = roomy(folder);
                since_check = 0;
            }
            since_check += places.len();
            // Publish references last. A crash can only lose the uncommitted suffix.
            let append = || {
                write_all(self.code, bytes, self.end)?;
                write_all(self.list, &list, self.list_end)?;
                if let Some(file) = &self.sharing.refs { write_all(file, &refs, self.sharing.end)?; }
                Ok::<_, std::io::Error>(())
            };
            let written = intact && room && match append() {
                Ok(()) => true,
                Err(why) => {
                    tracing::warn!(%why, "PC renderer: could not write a pipeline batch");
                    intact = self.list.set_len(self.list_end).is_ok();
                    if let Some(file) = self.sharing.refs.take() {
                        let _ = file.set_len(self.sharing.end);
                    }
                    false
                }
            };
            if written {
                self.end += bytes.len() as u64;
                self.list_end += list.len() as u64;
                self.sharing.end += refs.len() as u64;
                known.write().unwrap_or_else(PoisonError::into_inner).extend(places.iter().copied());
                counts.written.fetch_add(places.len() as u64, Relaxed);
                counts.bytes.fetch_add(bytes.len() as u64, Relaxed);
            } else {
                self.sharing.recent.fill(None);
                if let Some(older) = &mut self.sharing.older { older.clear(); }
                counts.not_written.fetch_add(places.len() as u64, Relaxed);
            }
            coming.finish(places.iter().map(|&(name, _)| name));
        }
    }
}

impl Compiled {
    /// The files of a folder, for the card and driver `head` names ([`card`]). An error: somebody else writes them, or they cannot be.
    pub(crate) fn open(folder: &Path, head: [u8; HEAD]) -> Result<Compiled, String> {
        Self::open_with(folder, head, super::prepare::fast())
    }

    fn open_with(folder: &Path, head: [u8; HEAD], fast: bool) -> Result<Compiled, String> {
        Self::open_files(folder, head, fast, false)
    }

    /// Only gameplay can use an existing index without a writer. Standalone preparation
    /// must still fail if it cannot persist the missing entries.
    pub(super) fn for_play(folder: &Path, head: [u8; HEAD]) -> Result<Compiled, String> {
        Self::open_files(folder, head, super::prepare::fast(), true)
    }

    pub(super) fn writable(&self) -> bool {
        self.to_write.is_some()
    }

    fn open_files(folder: &Path, head: [u8; HEAD], fast: bool, allow_reader: bool) -> Result<Compiled, String> {
        std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let patience = Patience::of(Duration::from_secs(2));
        let file = |name: &str| {
            let path = folder.join(name);
            let open = || OpenOptions::new().read(true).write(true).create(true).truncate(false).share_mode(SHARE_READ).open(&path);
            patience.with(open).map_err(|e| format!("{}: {e}", path.display()))
        };
        let read = |name: &str| File::open(folder.join(name)).map_err(|e| format!("{name}: {e}"));
        let pair = file(CODE).and_then(|code| file(LIST).map(|list| (code, list)));
        let (code, list, writable) = match pair {
            Ok((code, list)) => (code, list, true),
            Err(why) if allow_reader => {
                let pair = read(CODE).and_then(|code| read(LIST).map(|list| (code, list)));
                let (code, list) = pair.map_err(|e| format!("{why}, reading also failed: {e}"))?;
                (code, list, false)
            }
            Err(why) => return Err(why),
        };
        let of = |e: std::io::Error| format!("the kept pipelines in {}: {e}", folder.display());
        let matches = |f: &File| {
            let mut have = [0; HEAD];
            match read_all(f, &mut have, 0) {
                Ok(()) => Ok(have == head),
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => Ok(false),
                Err(e) => Err(of(e)),
            }
        };
        // An I/O error is not evidence of a different driver. Leave both files alone in that case.
        let reset = [matches(&code)?, matches(&list)?] != [true; 2];
        if reset {
            if !writable { return Err("read-only pipeline cache is incomplete or belongs to another driver".into()); }
            for f in [&code, &list] {
                f.set_len(0).and_then(|()| write_all(f, &head, 0)).map_err(of)?;
            }
        }
        let code_len = code.metadata().map_err(of)?.len();
        let list_len = list.metadata().map_err(of)?.len();
        let (mut list_end, mut end) = (HEAD as u64, HEAD as u64);
        if code_len < end || list_len < list_end { return Err("pipeline cache changed while opening".into()); }
        let count = (list_len - list_end) / ENTRY as u64;
        // Pre-size for the whole index, but bound speculative allocation for a damaged or sparse list.
        let capacity = count.min(code_len - end).min(1 << 20) as usize;
        let mut known = Map::with_capacity_and_hasher(capacity, Default::default());
        let mut sharing = Sharing {
            refs: None, end: HEAD as u64, recent: vec![None; if writable { SLOTS } else { 0 }],
            older: (writable && (fast || super::prepare::only_compiles().is_some())).then(Map::default),
        };
        let mut entries = vec![0; count.min(READ_ENTRIES as u64) as usize * ENTRY];
        'scan: while list_len.saturating_sub(list_end) >= ENTRY as u64 {
            let bytes = (list_len - list_end).min(entries.len() as u64) as usize;
            let batch = &mut entries[..bytes - bytes % ENTRY];
            read_all(&list, batch, list_end).map_err(of)?;
            for e in batch.as_chunks::<ENTRY>().0 {
                let Some((name, p)) = read_entry(e) else { break 'scan };
                if p.at != end || p.len == 0 || p.len > code_len.saturating_sub(end) {
                    break 'scan;
                }
                if writable { sharing.remember(name, p); }
                known.insert(name, p);
                end += p.len;
                list_end += ENTRY as u64;
            }
        }
        if (list_end, end) != (list_len, code_len) {
            tracing::warn!("PC renderer: incomplete pipeline cache in {}, keeping {} whole entries", folder.display(), (list_end - HEAD as u64) / ENTRY as u64);
        }
        if writable && end != code_len { code.set_len(end).map_err(of)?; }
        if writable && list_end != list_len { list.set_len(list_end).map_err(of)?; }
        let refs = if writable { file(REFS).ok() } else { None };
        let append_refs = refs.is_some();
        if let Some(refs) = refs.or_else(|| read(REFS).ok())
            && let Err(why) = sharing.load(refs, &head, reset, append_refs, &mut known)
        {
            tracing::warn!(%why, "PC renderer: using standalone pipeline entries");
        }
        let shared_reads = super::dlss_inputs::says("LARP_PC_PSO_SHARED_READS");
        if !writable {
            // A shared reader cannot pin an immutable view. Check the pair again after the
            // scan, then use checked file reads for every requested blob.
            if !matches(&code)? || !matches(&list)? { return Err("pipeline cache changed while reading".into()); }
            tracing::info!("PC renderer: using {} cached pipelines read-only for this session", known.len());
            return Ok(Compiled {
                prefix: None, code: Arc::new(code), known: Arc::new(RwLock::new(known)), shared_reads,
                coming: Arc::new(Coming::new(fast)), to_write: None, writer: None, counts: Arc::default(),
            });
        }
        let prefix = if end >= 4096 && end <= isize::MAX as u64 && super::dlss_inputs::says("LARP_PC_COMPILED_MMAP") {
            Prefix::map(&code, end).inspect_err(|why| {
                tracing::warn!(%why, "PC renderer: could not map the pipeline cache, using file reads");
            }).ok()
        } else {
            None
        };

        let (code, known, counts) = (Arc::new(code), Arc::new(RwLock::new(known)), Arc::<Counts>::default());
        let coming = Arc::new(Coming::new(fast));
        let thread = std::thread::Builder::new().name("pipelines kept".into());
        let (send, waiting) = sync_channel(if fast { FAST_WAITING } else { WAITING });
        let to_write = Sink { send, budget: fast.then(Arc::default) };
        let writer = {
            let (code, known, coming, counts) = (code.clone(), known.clone(), coming.clone(), counts.clone());
            let folder = folder.to_owned();
            thread.spawn(move || {
                let mut files = Files { code: &code, list: &list, end, list_end, sharing };
                files.write_batches(waiting, &folder, &known, &coming, &counts, fast);
            })
        };
        let writer = writer.map_err(|e| format!("a thread for pipelines: {e}"))?;
        Ok(Compiled { prefix, code, known, shared_reads, coming, to_write: Some(to_write), writer: Some(writer), counts })
    }

    // Keep the index locked only for the lookup. File reads and checksums can run concurrently in both modes.
    fn lookup<T>(&self, read: impl FnOnce(&Map<Name, Place>) -> T) -> T {
        if self.shared_reads {
            read(&self.known.read().unwrap_or_else(|e| e.into_inner()))
        } else {
            read(&self.known.write().unwrap_or_else(|e| e.into_inner()))
        }
    }

    /// Something is kept under a name, or will be soon.
    pub(crate) fn has(&self, name: Name) -> bool {
        self.coming.contains(name, self.shared_reads) || self.lookup(|known| known.contains_key(&name))
    }

    /// What was made under a name.
    pub(super) fn get(&self, name: Name) -> Option<Vec<u8>> {
        let place = self.lookup(|known| known.get(&name).copied())?;
        let mut blob = Vec::new();
        if let Err(why) = blob.try_reserve_exact(place.len as usize) {
            tracing::warn!("PC renderer: cannot read {} bytes of a kept pipeline: {why}", place.len);
            return None;
        }
        let read = if let Some(bytes) = self.prefix.as_ref().and_then(|p| p.get(place)) {
            blob.extend_from_slice(bytes);
            true
        } else {
            blob.resize(place.len as usize, 0);
            read_all(&self.code, &mut blob, place.at).is_ok()
        };
        if !read || sum(&blob) != place.sum {
            self.counts.damaged.fetch_add(1, Relaxed);
            return None;
        }
        self.counts.found.fetch_add(1, Relaxed);
        Some(blob)
    }

    /// The driver did not take what was kept: it is made anew, and that is kept in its place.
    pub(super) fn refused(&self) {
        self.counts.refused.fetch_add(1, Relaxed);
    }

    /// Keeps what was made. It is written soon.
    pub(super) fn put(&self, name: Name, blob: Vec<u8>) {
        if blob.is_empty() {
            self.counts.not_written.fetch_add(1, Relaxed);
            return;
        }
        self.coming.begin(name);
        let sent = match &self.to_write {
            Some(sink) => {
                let checksum = sink.budget.as_ref().map(|_| sum(&blob));
                let permit = sink.budget.as_ref().map(|budget| budget.reserve(blob.capacity()));
                sink.send.send(Pending { name, blob, sum: checksum, _permit: permit }).is_ok()
            }
            None => false,
        };
        if !sent {
            self.coming.end(name);
            self.counts.not_written.fetch_add(1, Relaxed);
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.lookup(Map::len)
    }

    pub(super) fn not_written(&self) -> u64 {
        self.counts.not_written.load(Relaxed)
    }

    pub(crate) fn line(&self) -> String {
        let c = &self.counts;
        let n = |v: &AtomicU64| v.load(Relaxed);
        format!(
            "{} kept on disk; {} found there ({} refused by the driver, {} damaged), {} written ({} MiB), {} not",
            self.len(),
            n(&c.found),
            n(&c.refused),
            n(&c.damaged),
            n(&c.written),
            n(&c.bytes) >> 20,
            n(&c.not_written)
        )
    }

    /// No producers remain. Include failures from the last buffered batch.
    pub(super) fn close(&mut self) -> bool {
        drop(self.to_write.take());
        if let Some(w) = self.writer.take() && w.join().is_err() {
            tracing::warn!("PC renderer: pipeline writer panicked");
            return false;
        }
        self.not_written() == 0
    }
}

impl Drop for Compiled {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// An empty folder of its own for a test.
    pub(in crate::render) fn folder(name: &str) -> std::path::PathBuf {
        let at = std::env::temp_dir().join("duvalbr_pc_render_test").join(format!("{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        at
    }

    fn blob(n: u8, len: usize) -> Vec<u8> {
        (0..len).map(|i| (i as u8).wrapping_mul(13) ^ n).collect()
    }

    #[test]
    fn startup_prefix_survives_appends_and_releases_the_file_on_drop() {
        use std::io::Seek;
        let at = folder("compiled-mapped");
        let head = [3; HEAD];
        let old = blob(1, 65_537);
        let end = (HEAD + old.len()) as u64;
        let mapped = super::super::dlss_inputs::says("LARP_PC_COMPILED_MMAP");
        for fast in [false, true] {
            let open = || Compiled::open_with(&at, head, fast).unwrap();
            {
                let cache = open();
                assert!(cache.prefix.is_none());
                cache.put(1, old.clone());
            }
            let mut cache = open();
            assert_eq!(cache.prefix.as_ref().map(|p| p.len as u64), mapped.then_some(end));
            // On Windows seek_read advances this handle's file pointer. A mapped hit must not.
            let mut handle = &*cache.code;
            handle.rewind().unwrap();
            assert_eq!(cache.get(1).as_ref(), Some(&old));
            assert_eq!(handle.stream_position().unwrap(), if mapped { 0 } else { end });
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    for n in 2..=64 {
                        cache.put(n, blob(n as u8, 4097));
                    }
                });
                for _ in 0..32 {
                    assert_eq!(cache.get(1).as_ref(), Some(&old));
                }
            });
            cache.put(1, blob(99, 39));
            assert!(cache.close());
            assert_eq!(cache.prefix.as_ref().map(|p| p.len as u64), mapped.then_some(end));
            assert_eq!(cache.get(1), Some(blob(99, 39)));
            assert!((2..=64).all(|n| cache.get(n) == Some(blob(n as u8, 4097))));
            drop(cache);
            {
                let cache = open();
                assert_eq!(cache.get(1), Some(blob(99, 39)));
                assert_eq!(cache.get(64), Some(blob(64, 4097)));
            }
            // Windows refuses truncation while a view is still mapped.
            File::create(at.join(CODE)).unwrap();
            std::fs::remove_dir_all(&at).unwrap();
        }
    }

    #[test]
    fn identical_blobs_share_one_copy_and_old_readers_keep_a_contiguous_pair() {
        for fast in [true, false] {
            let at = folder(if fast { "refs-batch" } else { "refs-direct" });
            let open = || Compiled::open_with(&at, [4; HEAD], fast).unwrap();
            let bytes = blob(3, 33_000);
            let size = |file: &str| std::fs::metadata(at.join(file)).unwrap().len();
            {
                let cache = open();
                for key in [1, 2, 1, 3, 2] { cache.put(key, bytes.clone()); }
            }
            assert_eq!(size(CODE), (HEAD + bytes.len()) as u64);
            assert_eq!(size(LIST), (HEAD + ENTRY) as u64);
            assert_eq!(size(REFS), (HEAD + 2 * ENTRY) as u64);
            {
                let cache = open();
                for key in 1..=3 { assert_eq!(cache.get(key).as_ref(), Some(&bytes)); }
                cache.put(4, bytes.clone());
                cache.put(2, vec![8; 123]);
            }
            assert_eq!(size(CODE), (HEAD + bytes.len() + 123) as u64);
            // A torn reference cannot discard a successful replacement or its original.
            let whole = size(REFS);
            OpenOptions::new().write(true).open(at.join(REFS)).unwrap().set_len(whole - 1).unwrap();
            {
                let cache = open();
                assert_eq!(cache.get(4), None);
                assert_eq!(cache.get(2), Some(vec![8; 123]));
                assert_eq!(cache.get(3).as_ref(), Some(&bytes));
                assert_eq!(size(REFS), whole - ENTRY as u64);
            }
            std::fs::remove_file(at.join(REFS)).unwrap();
            assert_eq!(open().len(), 2);
            assert_eq!(Compiled::open_with(&at, [5; HEAD], fast).unwrap().len(), 0);
            std::fs::remove_dir_all(at).unwrap();
        }
    }

    #[test]
    fn a_shared_reader_reuses_whole_blobs_and_aliases_without_repairing_files() {
        let at = folder("compiled-locked");
        let head = [5; HEAD];
        let bytes = blob(9, 8192);
        {
            let cache = Compiled::open(&at, head).unwrap();
            cache.put(11, bytes.clone());
            cache.put(12, bytes.clone());
        }
        let files = [CODE, LIST, REFS];
        for name in files {
            let file = OpenOptions::new().write(true).open(at.join(name)).unwrap();
            let end = file.metadata().unwrap().len();
            write_all(&file, &[42; 7], end).unwrap();
        }
        let snapshot = || files.map(|name| std::fs::read(at.join(name)).unwrap());
        let before = snapshot();
        let locked = OpenOptions::new().read(true).share_mode(SHARE_READ).open(at.join(LIST)).unwrap();
        let reader = Compiled::for_play(&at, head).unwrap();
        assert!(!reader.writable() && reader.writer.is_none() && reader.prefix.is_none());
        assert_eq!(reader.len(), 2);
        for n in [11, 12] { assert_eq!(reader.get(n).as_ref(), Some(&bytes)); }
        reader.put(13, bytes.clone());
        assert!(!reader.has(13));
        assert_eq!(reader.not_written(), 1);
        drop(reader);
        assert!(Compiled::for_play(&at, [6; HEAD]).is_err());
        assert_eq!(snapshot(), before);
        drop(locked);
        let writer = Compiled::for_play(&at, head).unwrap();
        assert!(writer.writable() && writer.get(12) == Some(bytes));
        drop(writer);
        for (a, b) in before.iter().zip(snapshot()) { assert_eq!(a.len(), b.len() + 7); }
        let refs = OpenOptions::new().read(true).share_mode(SHARE_READ).open(at.join(REFS)).unwrap();
        let writer = Compiled::for_play(&at, head).unwrap();
        assert!(writer.writable() && writer.has(12));
        drop(writer);
        drop(refs);
        std::fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn a_matching_checksum_never_reuses_damaged_bytes() {
        let at = folder("refs-damaged");
        let open = || Compiled::open_with(&at, [7; HEAD], true).unwrap();
        let good = blob(1, 65_537);
        open().put(1, good.clone());
        let file = OpenOptions::new().write(true).open(at.join(CODE)).unwrap();
        write_all(&file, &[good[65_536] ^ 1], HEAD as u64 + 65_536).unwrap();
        drop(file);
        open().put(2, good.clone());
        {
            let cache = open();
            assert!(cache.get(1).is_none());
            assert_eq!(cache.get(2), Some(good));
        }
        std::fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn batched_appends_match_direct_bytes_and_recover_only_complete_entries() {
        let direct = folder("compiled-direct");
        let fast = folder("compiled-fast");
        let head = [9; HEAD];
        let last = 2 * BATCH_ENTRIES as Name + 3;
        for (at, mode) in [(&direct, false), (&fast, true)] {
            let cache = Compiled::open_with(at, head, mode).unwrap();
            for n in 0..last {
                cache.put(n, blob(n as u8, 97 + n as usize));
            }
            cache.put(7, vec![77; BATCH_BYTES + 1]);
            cache.put(8, vec![88; 37]);
        }
        for file in [CODE, LIST] {
            assert!(std::fs::read(direct.join(file)).unwrap() == std::fs::read(fast.join(file)).unwrap());
        }
        let cut = |file: &str, bytes: usize| {
            let f = OpenOptions::new().write(true).open(fast.join(file)).unwrap();
            f.set_len(f.metadata().unwrap().len() - bytes as u64).unwrap();
        };
        let open = || Compiled::open_with(&fast, head, true).unwrap();
        cut(LIST, 1);
        {
            let cache = open();
            assert_eq!(cache.len(), last as usize);
            assert_eq!(cache.get(7).unwrap().len(), BATCH_BYTES + 1);
            assert_eq!(cache.get(8), Some(blob(8, 105)));
        }
        cut(CODE, 1);
        {
            let cache = open();
            assert_eq!(cache.get(7), Some(blob(7, 104)));
            cache.put(8, vec![9; 33]);
        }
        assert_eq!(open().get(8), Some(vec![9; 33]));
        std::fs::remove_dir_all(direct).unwrap();
        std::fs::remove_dir_all(fast).unwrap();
    }

    #[test]
    fn concurrent_coming_never_loses_a_name_during_batch_publication() {
        let at = folder("compiled-coming");
        let mut cache = Compiled::open_with(&at, [9; HEAD], true).unwrap();
        std::thread::scope(|s| {
            let cache = &cache;
            for worker in 0..8 {
                s.spawn(move || {
                    for i in 0..512 {
                        let name = worker * 512 + i;
                        cache.put(name, name.to_le_bytes().to_vec());
                        cache.put(5000, vec![worker as u8]);
                        assert!(cache.has(name) && cache.has(5000));
                    }
                });
            }
        });
        assert!(cache.close());
        assert_eq!(cache.coming.coming_len.load(Acquire), 0);
        assert!(cache.coming.names.read(Map::is_empty));
        assert_eq!((cache.len(), cache.not_written()), (4097, 0));
        assert_eq!(cache.counts.written.load(Relaxed), 8192);
        assert!((0..4096).all(|name: Name| cache.get(name).as_deref() == Some(&name.to_le_bytes()[..])));
        drop(cache);
        std::fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn the_byte_limit_allows_one_oversize_blob_and_releases_on_disconnect() {
        let budget = Arc::<Budget>::default();
        let permit = budget.reserve(QUEUED_BYTES + 1);
        assert_eq!(*lock(&budget.bytes), QUEUED_BYTES);
        drop(permit);
        let (send, receive) = sync_channel(1);
        send.send(budget.reserve(1024)).unwrap();
        drop(receive);
        assert_eq!(*lock(&budget.bytes), 0);
    }

    #[test]
    fn replacements_stay_pending_until_the_last_completion_even_on_send_failure() {
        let at = folder("compiled-pending");
        let mut cache = Compiled::open(&at, [7; HEAD]).unwrap();
        drop(cache.to_write.take());
        cache.writer.take().unwrap().join().unwrap();
        for shared in [true, false] {
            cache.shared_reads = shared;
            cache.coming.begin(1);
            cache.coming.begin(1);
            cache.coming.end(1);
            cache.put(1, vec![3]);
            assert_eq!(cache.coming.coming_len.load(Acquire), 1);
            assert!(cache.has(1) && !cache.has(2));
            cache.coming.end(1);
            assert_eq!(cache.coming.coming_len.load(Acquire), 0);
            assert!(!cache.has(1));
        }
        assert_eq!(cache.not_written(), 2);
        assert!(!cache.close());
        drop(cache);
        std::fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn both_index_modes_publish_the_same_blobs() {
        let at = folder("compiled-index");
        {
            let cache = Compiled::open(&at, [7; HEAD]).unwrap();
            cache.put(1, vec![3; 256]);
        }
        let mut cache = Compiled::open(&at, [7; HEAD]).unwrap();
        for shared in [false, true] {
            cache.shared_reads = shared;
            assert_eq!(cache.len(), 1);
            assert!(cache.has(1) && !cache.has(2));
            assert_eq!(cache.get(1), Some(vec![3; 256]));
            if shared {
                cache.lookup(|_| assert!(cache.known.try_read().is_ok()));
            }
        }
        drop(cache);
        std::fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn a_bad_append_after_a_full_batch_cannot_replace_a_valid_pipeline() {
        let at = folder("compiled-batches");
        let head = [7; HEAD];
        let open = || Compiled::open(&at, head).unwrap();
        drop(open());
        let mut code = head.to_vec();
        let mut list = head.to_vec();
        let last = READ_ENTRIES as Name;
        for n in 0..=last {
            let blob = (n as u32).to_le_bytes();
            list.extend(entry(n, Place { at: code.len() as u64, len: 4, sum: sum(&blob) }));
            code.extend(blob);
        }
        let end = code.len() as u64;
        for bad in [
            Place { at: end, len: 0, sum: sum(&[]) },
            Place { at: HEAD as u64, len: 4, sum: sum(&[0; 4]) },
            Place { at: end, len: u64::MAX, sum: 0 },
        ] {
            std::fs::write(at.join(CODE), &code).unwrap();
            std::fs::write(at.join(LIST), [&list[..], &entry(last, bad), &[1; 9]].concat()).unwrap();
            let kept = open();
            assert_eq!(kept.len(), READ_ENTRIES + 1);
            assert_eq!(kept.get(last), Some((last as u32).to_le_bytes().to_vec()));
            assert_eq!(std::fs::metadata(at.join(LIST)).unwrap().len(), list.len() as u64);
            assert_eq!(std::fs::metadata(at.join(CODE)).unwrap().len(), end);
        }
        std::fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn what_was_made_is_there_the_next_time() {
        let at = folder("compiled");
        let head = |driver: u8| {
            let mut h = [7; HEAD];
            h[30] = driver;
            h
        };
        let open = |driver| Compiled::open(&at, head(driver)).expect("the files");
        let kept = open(1);
        assert!(kept.len() == 0 && kept.get(5).is_none());
        (1..=20u8).for_each(|n| kept.put(n.into(), blob(n, 1000 * usize::from(n))));
        kept.put(3, blob(99, 77));
        kept.put(21, Vec::new());
        // Two at once would write over each other.
        assert!(Compiled::open(&at, head(1)).is_err());
        println!("{}", kept.line());
        drop(kept);

        let all = |kept: &Compiled, count: usize| {
            assert_eq!(kept.len(), count);
            for n in 1..=count as u8 {
                let want = if n == 3 { blob(99, 77) } else { blob(n, 1000 * usize::from(n)) };
                assert!(kept.has(n.into()) && kept.get(n.into()) == Some(want), "blob {n}");
            }
        };
        all(&open(1), 20);
        // A run was killed while it wrote an entry; another while it wrote a blob. What was whole before stays, what comes goes behind it.
        let size = |name: &str| std::fs::metadata(at.join(name)).unwrap().len();
        let cut = |name: &str, to: u64| OpenOptions::new().write(true).open(at.join(name)).unwrap().set_len(to).unwrap();
        cut(LIST, size(LIST) - ENTRY as u64 - 9);
        let kept = open(1);
        // (The last two entries were the third blob's second one, and half of the twentieth's.)
        assert_eq!((kept.len(), kept.get(3), kept.get(19).is_some()), (19, Some(blob(3, 3000)), true));
        kept.put(3, blob(99, 77));
        kept.put(20, blob(20, 20_000));
        drop(kept);
        cut(CODE, size(CODE) - 1);
        let kept = open(1);
        assert_eq!((kept.len(), kept.get(3)), (19, Some(blob(99, 77))));
        kept.put(20, blob(20, 20_000));
        drop(kept);
        all(&open(1), 20);

        // A blob that is not what was written is none.
        let place = open(1).lookup(|all| all[&7]);
        let code = OpenOptions::new().write(true).open(at.join(CODE)).unwrap();
        write_all(&code, &[1, 2, 3], place.at + 500).unwrap();
        drop(code);
        let kept = open(1);
        assert!(kept.get(7).is_none() && kept.get(8).is_some() && kept.counts.damaged.load(Relaxed) == 1);
        drop(kept);
        // Another driver: nothing of it is of use.
        assert_eq!(open(2).len(), 0);
        assert_eq!((size(CODE), size(LIST)), (HEAD as u64, HEAD as u64));
        let _ = std::fs::remove_dir_all(&at);
    }

    #[test]
    fn a_head_names_the_card_its_driver_and_the_build_of_direct3d() {
        let Some(gpu) = crate::render::testgpu::Gpu::get() else { return };
        let head = card(&gpu.device).unwrap();
        println!("{head:02x?}");
        assert!(head[8..32].iter().any(|&b| b != 0));
        assert!(runtime()[..4] != [0; 4] && runtime()[4..] != [0; 4]);
        assert_eq!((&head[..8], &head[32..40], &head[40..]), (&TAG[..], &runtime()[..], &[0; HEAD - 40][..]));
    }

    #[test]
    fn names_differ_with_every_byte() {
        let of = |bytes: &[u8]| name(NAMELESS, bytes);
        let base = blob(1, 1200);
        let mut names: Vec<Name> = (0..base.len()).map(|i| { let mut b = base.clone(); b[i] ^= 1; of(&b) }).collect();
        names.extend([of(&base), of(&base[1..]), of(&base[..1199]), of(&[])]);
        let all = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all);
        assert_eq!(name(of(&base[..100]), &base[100..]), of(&base));
        // The published numbers of FNV-1a.
        assert_eq!((of(b""), of(b"a")), (0x6c62272e07bb014262b821756295c58d, 0xd228cb696f1a8caf78912b704e4a8964));
    }
}
