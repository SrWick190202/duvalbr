//! Each stub is run by itself, outside the game: with the registers it would find, and with every place it may go on to made a stop that says which
//! one was reached and with what. With what the engine can handle, a stub must leave what the engine's own instructions leave (those are run the same
//! way, from the program: `DUVALBR_TEST_PROGRAM`); with what ends a run today it must take the way out.
use std::arch::global_asm;
use std::collections::BTreeSet;
use std::sync::atomic::AtomicU64;
use std::sync::{Mutex, MutexGuard};

use iced_x86::{Decoder, DecoderOptions, FlowControl, Instruction, OpKind};
use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree};

use super::*;

const RAX: usize = 0;
const RCX: usize = 1;
const RDX: usize = 2;
const RBX: usize = 3;
const RSP: usize = 4;
const RBP: usize = 5;
const RSI: usize = 6;
const RDI: usize = 7;
const R8: usize = 8;
const R9: usize = 9;
const R10: usize = 10;
const R11: usize = 11;
const R12: usize = 12;
const R13: usize = 13;
const R14: usize = 14;
const R15: usize = 15;

#[repr(C, align(16))]
#[derive(Clone, Copy, Debug)]
struct Regs {
    r: [u64; 16],
    x: [[u32; 4]; 16],
    entry: u64,
    left_at: u64,
}

// `faults_test_run(regs)` takes the registers from `regs` and jumps to its entry; a stop (a call) comes to `faults_test_stop`, which writes
// them back and returns to the test. One at a time: the pointers are static.
global_asm!(
    ".data",
    ".balign 16",
    "faults_test_regs: .quad 0",
    "faults_test_rsp: .quad 0",
    "faults_test_entry: .quad 0",
    "faults_test_rax: .quad 0",
    ".text",
    ".globl faults_test_run",
    "faults_test_run:",
    "push rbx", "push rbp", "push rsi", "push rdi", "push r12", "push r13", "push r14", "push r15",
    "sub rsp, 168",
    "movups [rsp], xmm6", "movups [rsp+16], xmm7", "movups [rsp+32], xmm8", "movups [rsp+48], xmm9", "movups [rsp+64], xmm10",
    "movups [rsp+80], xmm11", "movups [rsp+96], xmm12", "movups [rsp+112], xmm13", "movups [rsp+128], xmm14", "movups [rsp+144], xmm15",
    "mov [rip+faults_test_regs], rcx",
    "mov [rip+faults_test_rsp], rsp",
    "mov rax, [rcx+384]",
    "mov [rip+faults_test_entry], rax",
    "movups xmm0, [rcx+128]", "movups xmm1, [rcx+144]", "movups xmm2, [rcx+160]", "movups xmm3, [rcx+176]",
    "movups xmm4, [rcx+192]", "movups xmm5, [rcx+208]", "movups xmm6, [rcx+224]", "movups xmm7, [rcx+240]",
    "movups xmm8, [rcx+256]", "movups xmm9, [rcx+272]", "movups xmm10, [rcx+288]", "movups xmm11, [rcx+304]",
    "movups xmm12, [rcx+320]", "movups xmm13, [rcx+336]", "movups xmm14, [rcx+352]", "movups xmm15, [rcx+368]",
    "mov rax, [rcx]", "mov rdx, [rcx+16]", "mov rbx, [rcx+24]", "mov rsp, [rcx+32]", "mov rbp, [rcx+40]", "mov rsi, [rcx+48]",
    "mov rdi, [rcx+56]", "mov r8, [rcx+64]", "mov r9, [rcx+72]", "mov r10, [rcx+80]", "mov r11, [rcx+88]", "mov r12, [rcx+96]",
    "mov r13, [rcx+104]", "mov r14, [rcx+112]", "mov r15, [rcx+120]", "mov rcx, [rcx+8]",
    "jmp qword ptr [rip+faults_test_entry]",
    ".globl faults_test_stop",
    "faults_test_stop:",
    "mov [rip+faults_test_rax], rax",
    "mov rax, [rip+faults_test_regs]",
    "mov [rax+8], rcx",
    "mov rcx, [rsp]",
    "mov [rax+392], rcx",
    "mov rcx, [rip+faults_test_rax]",
    "mov [rax], rcx",
    "lea rcx, [rsp+8]",
    "mov [rax+32], rcx",
    "mov [rax+16], rdx", "mov [rax+24], rbx", "mov [rax+40], rbp", "mov [rax+48], rsi", "mov [rax+56], rdi", "mov [rax+64], r8",
    "mov [rax+72], r9", "mov [rax+80], r10", "mov [rax+88], r11", "mov [rax+96], r12", "mov [rax+104], r13", "mov [rax+112], r14",
    "mov [rax+120], r15",
    "movups [rax+128], xmm0", "movups [rax+144], xmm1", "movups [rax+160], xmm2", "movups [rax+176], xmm3",
    "movups [rax+192], xmm4", "movups [rax+208], xmm5", "movups [rax+224], xmm6", "movups [rax+240], xmm7",
    "movups [rax+256], xmm8", "movups [rax+272], xmm9", "movups [rax+288], xmm10", "movups [rax+304], xmm11",
    "movups [rax+320], xmm12", "movups [rax+336], xmm13", "movups [rax+352], xmm14", "movups [rax+368], xmm15",
    "mov rsp, [rip+faults_test_rsp]",
    "movups xmm6, [rsp]", "movups xmm7, [rsp+16]", "movups xmm8, [rsp+32]", "movups xmm9, [rsp+48]", "movups xmm10, [rsp+64]",
    "movups xmm11, [rsp+80]", "movups xmm12, [rsp+96]", "movups xmm13, [rsp+112]", "movups xmm14, [rsp+128]", "movups xmm15, [rsp+144]",
    "add rsp, 168",
    "pop r15", "pop r14", "pop r13", "pop r12", "pop rdi", "pop rsi", "pop rbp", "pop rbx",
    "ret",
);

unsafe extern "win64" {
    fn faults_test_run(regs: *mut Regs);
    fn faults_test_stop();
}

const _: () = assert!(std::mem::offset_of!(Regs, x) == 128 && std::mem::offset_of!(Regs, entry) == 384 && std::mem::offset_of!(Regs, left_at) == 392);

/// Where the code under test and the way to the stop lie: the end of the program, which nothing here needs.
const AT: usize = 0xB00_0000;
const RELAY: usize = 0xB00_1000;

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// Room as large as the program, empty but for the pages used, and a stack.
struct Rig {
    base: usize,
    stack: Vec<u64>,
    ours: bool,
    _turn: MutexGuard<'static, ()>,
}

impl Rig {
    fn new() -> Self {
        let turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: memory of the test's own.
        let base = unsafe { VirtualAlloc(std::ptr::null(), super::super::image::BYTES, MEM_RESERVE, PAGE_EXECUTE_READWRITE) } as usize;
        assert_ne!(base, 0);
        Self { base, stack: vec![0; 0x1000], ours: true, _turn: turn }.with_relay()
    }

    /// In the program itself, laid out by the test.
    fn over(base: usize) -> Self {
        let turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        Self { base, stack: vec![0; 0x1000], ours: false, _turn: turn }.with_relay()
    }

    fn with_relay(self) -> Self {
        self.put(RELAY, &absolute_jump(faults_test_stop as *const () as usize));
        self
    }

    fn put(&self, rva: usize, bytes: &[u8]) {
        // SAFETY: inside the room, committed here.
        unsafe {
            assert!(!VirtualAlloc((self.base + rva) as *const _, bytes.len(), MEM_COMMIT, PAGE_EXECUTE_READWRITE).is_null());
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), (self.base + rva) as *mut u8, bytes.len());
        }
    }

    fn stop(&self, rva: usize) {
        let mut code = [0xE8; 5];
        code[1..].copy_from_slice(&(RELAY as i32 - (rva as i32 + 5)).to_le_bytes());
        self.put(rva, &code);
    }

    /// Where the stack stands: 16-byte aligned, with room on both sides.
    fn rsp(&self) -> u64 {
        ((self.stack.as_ptr() as u64) + 0x4000) & !15
    }

    fn on_stack(&mut self, at: usize) -> &mut u64 {
        let first = (self.rsp() as usize - self.stack.as_ptr() as usize) / 8;
        &mut self.stack[first + at / 8]
    }

    /// Every register has a value of its own.
    fn regs(&self) -> Regs {
        let mut r = std::array::from_fn(|i| 0x1111_0000_2222_0000 + i as u64);
        r[RSP] = self.rsp();
        Regs { r, x: std::array::from_fn(|i| std::array::from_fn(|j| (1.5 + i as f32 * 4.0 + j as f32).to_bits())), entry: 0, left_at: 0 }
    }

    /// Runs `code` with these registers: the place it left to.
    fn run(&self, code: &[u8], mut regs: Regs) -> (usize, Regs) {
        self.put(AT, code);
        regs.entry = (self.base + AT) as u64;
        // SAFETY: the code ends at one of the stops, and the stack is the test's own.
        unsafe { faults_test_run(&mut regs) };
        assert_eq!(regs.r[RSP], self.rsp(), "the stack is where it was");
        (regs.left_at as usize - 5 - self.base, regs)
    }

    /// Runs the engine's instructions in their own place: the first of the stops they reach.
    fn run_at(&self, rva: usize, mut regs: Regs) -> (usize, Regs) {
        regs.entry = (self.base + rva) as u64;
        // SAFETY: as in `run`.
        unsafe { faults_test_run(&mut regs) };
        assert_eq!(regs.r[RSP], self.rsp(), "the stack is where it was");
        (regs.left_at as usize - 5 - self.base, regs)
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        // SAFETY: the room taken in `new`.
        if self.ours {
            unsafe { VirtualFree(self.base as *mut _, 0, MEM_RELEASE) };
        }
    }
}

/// The same but for the registers named (by number; 16 and up are the xmm ones).
fn assert_same(ours: &Regs, own: &Regs, but: &[usize]) {
    for i in (0..16).filter(|i| !but.contains(i)) {
        assert_eq!(ours.r[i], own.r[i], "register {i}: {:#x} and {:#x}", ours.r[i], own.r[i]);
    }
    for i in (0..16).filter(|i| !but.contains(&(i + 16))) {
        assert_eq!(ours.x[i], own.x[i], "xmm{i}");
    }
}

fn stub(fix: &Fix, rva: usize) -> &[u8] {
    match &fix.edits.iter().find(|e| e.rva == rva).expect("a change there").new {
        New::Jump(code) | New::Call(code) | New::Bytes(code) => code,
        _ => panic!("no code of its own"),
    }
}

fn address<T>(of: &T) -> u64 {
    std::ptr::from_ref(of) as u64
}

// ---- Someone without a physical body ----

/// A component of `0x930` bytes, with its body's address at `+0x928`.
fn component(body: u64) -> Vec<u64> {
    let mut c = vec![0u64; 0x930 / 8];
    c[0x928 / 8] = body;
    c
}

#[test]
fn legs_without_a_body_take_the_engines_own_way_round() {
    let rig = Rig::new();
    let fix = leg_ik::fix(rig.base);
    let mut body = [0u32; 16];
    body[10] = 7.25f32.to_bits();
    let (with, without) = (component(body.as_ptr() as u64), component(0));
    // (Where it is checked, the register with the state, on, round.)
    for (rva, state, on, round) in [
        (0x202_15C5, RSI, 0x202_15D0, 0x202_16DD),
        (0x340_A363, RDI, 0x340_A36A, 0x340_A386),
        (0x00D_6243, RSI, 0x00D_624A, 0x00D_6262),
        (0x00D_16FF, RDI, 0x00D_1706, 0x00D_171F),
    ] {
        rig.stop(on);
        rig.stop(round);
        for (component, to) in [(with.as_ptr() as u64, on), (without.as_ptr() as u64, round), (0, round)] {
            let of = [0u64, component];
            let mut regs = rig.regs();
            regs.r[state] = of.as_ptr() as u64;
            let (left, after) = rig.run(stub(&fix, rva), regs);
            assert_eq!(left, to, "+{rva:#x}");
            assert_same(&after, &regs, &[RAX]);
        }
    }
    // (The helper: not if `al` says so, not without a component, not without its body.)
    rig.stop(0x00C_AA34);
    rig.stop(0x00C_AA93);
    for (al, component, to) in
        [(0, with.as_ptr() as u64, 0x00C_AA34), (1, with.as_ptr() as u64, 0x00C_AA93), (0, 0, 0x00C_AA93), (0, without.as_ptr() as u64, 0x00C_AA93)]
    {
        let mut regs = rig.regs();
        regs.r[RAX] = al;
        regs.r[R14] = component;
        let (left, after) = rig.run(stub(&fix, 0x00C_AA2A), regs);
        assert_eq!(left, to);
        assert_same(&after, &regs, &[]);
    }
}

#[test]
fn a_body_lost_on_the_way_counts_as_no_height() {
    let rig = Rig::new();
    let fix = leg_ik::fix(rig.base);
    let without = component(0);
    for (rva, on, xmm) in [(0x340_A482, 0x340_A48E, 11), (0x00D_181C, 0x00D_1828, 10)] {
        rig.stop(on);
        let mut regs = rig.regs();
        regs.r[RAX] = without.as_ptr() as u64;
        let (left, after) = rig.run(stub(&fix, rva), regs);
        assert_eq!((left, after.x[xmm]), (on, [0; 4]));
        assert_same(&after, &regs, &[RAX, 16 + xmm]);
    }
    for (rva, on, by) in [(0x202_1659, 0x202_166A, 6), (0x00D_644C, 0x00D_645D, 7)] {
        rig.stop(on);
        let mut regs = rig.regs();
        regs.r[RAX] = without.as_ptr() as u64;
        let (left, after) = rig.run(stub(&fix, rva), regs);
        let f = |i: usize| f32::from_bits(regs.x[i][0]);
        assert_eq!((left, f32::from_bits(after.x[0][0])), (on, f(by) * f(1) - f(0)));
    }
    rig.stop(0x00C_AA91);
    let mut regs = rig.regs();
    regs.r[R14] = without.as_ptr() as u64;
    let (left, after) = rig.run(stub(&fix, 0x00C_AA76), regs);
    assert_eq!((left, after.x[7]), (0x00C_AA91, after.x[0]));
    rig.stop(0x202_6FE3);
    rig.stop(0x202_6FE9);
    for component in [0, without.as_ptr() as u64] {
        let mut regs = rig.regs();
        regs.r[RAX] = component;
        let (left, after) = rig.run(stub(&fix, 0x202_6FD2), regs);
        assert_eq!(left, 0x202_6FE9);
        assert_same(&after, &regs, &[RAX]);
    }
}

// ---- Pairs of bodies ----

/// The engine's table of bodies, as far as the pairs use it.
struct Level {
    level: Vec<u64>,
    _bodies: Vec<Vec<u64>>,
    _table: Vec<[u64; 2]>,
}

impl Level {
    /// Three bodies: 0 can move, 1 is fixed, 2 is gone; generation 5 each.
    fn new() -> Self {
        let mut bodies: Vec<Vec<u64>> = (0..2).map(|_| vec![0u64; 0x160 / 8]).collect();
        bodies[0][0x20 / 8] = 0xAAA0;
        bodies[1][0x20 / 8] = 0xBBB0;
        bodies[1][0x150 / 8] = 3 << 48;
        let table = vec![[bodies[0].as_ptr() as u64, 5], [bodies[1].as_ptr() as u64, 5], [0, 5]];
        let mut level = vec![0u64; 8];
        level[4] = (table.len() as u64) << 32;
        level[5] = table.as_ptr() as u64;
        Self { level, _bodies: bodies, _table: table }
    }
    fn at(&self) -> u64 {
        self.level.as_ptr() as u64
    }
}

const fn handle(index: u32, generation: u32) -> u32 {
    index | generation << 16
}

/// A pair of `0x90` bytes: two handles, and whether it is to be tested.
fn pair(first: u32, second: u32, tested: bool) -> [u32; 0x24] {
    let mut p = [0u32; 0x24];
    (p[0], p[1]) = (first, second);
    p[0x68 / 4] = if tested { 4 } else { 0 };
    p
}

/// Pairs one of whose bodies cannot be had: another generation, out of the table, gone, and the link of a free list.
const LOST: [(u32, u32); 7] = [
    (handle(0, 4), handle(1, 5)),
    (handle(0, 5), handle(1, 6)),
    (handle(3, 5), handle(1, 5)),
    (handle(0, 5), 0xFFFF),
    (0xFFFF, handle(1, 5)),
    (handle(2, 5), handle(1, 5)),
    (handle(0, 5), handle(2, 5)),
];

#[test]
fn a_pair_whose_body_is_gone_is_left_out() {
    let mut rig = Rig::new();
    let fix = ccd_pairs::fix(rig.base);
    let level = Level::new();
    rig.put(0xABB_F348, &level.at().to_le_bytes());
    for rva in [0x2FE_BB0, 0x2FF_164, 0x51C_3534, 0x51C_3539, 0x51C_3556, 0x51C_360D] {
        rig.stop(rva);
    }
    let test = |rig: &Rig, p: &[u32; 0x24], level: u64| {
        let mut regs = rig.regs();
        (regs.r[RAX], regs.r[RDX], regs.r[R14]) = (u64::from(p[1]), level, p.as_ptr() as u64);
        rig.run(stub(&fix, 0x2FE_B48), regs)
    };
    let good = pair(handle(0, 5), handle(1, 5), true);
    let (left, after) = test(&rig, &good, level.at());
    assert_eq!((left, after.r[R12], after.r[R13], after.r[R15]), (0x2FE_BB0, 0, level._table[0][0], level._table[1][0]));
    assert_eq!((*rig.on_stack(0x88), *rig.on_stack(0x90)), (level._table[0][0], level._table[1][0]));
    assert_eq!(test(&rig, &pair(handle(0, 5), handle(1, 5), false), level.at()).0, 0x2FF_164);
    assert_eq!(test(&rig, &good, 0).0, 0x2FF_164);
    let process = |rig: &Rig, p: &[u32; 0x24], hit: u64| {
        let mut regs = rig.regs();
        (regs.r[RAX], regs.r[RSI]) = (hit, p.as_ptr() as u64);
        rig.run(stub(&fix, 0x51C_34DC), regs)
    };
    let (left, after) = process(&rig, &good, 1);
    assert_eq!((left, after.r[RAX], after.r[RDX], after.r[R8] & 0xFF), (0x51C_3556, 1, 0xAAA0, 1));
    let (left, after) = process(&rig, &pair(handle(1, 5), handle(0, 5), true), 2);
    assert_eq!((left, after.r[RAX], after.r[RDX], after.r[R8] & 0xFF), (0x51C_3556, 2, 0xAAA0, 1));
    let (left, after) = process(&rig, &pair(handle(0, 5), handle(0, 5), true), 1);
    assert_eq!((left, after.r[RDX], after.r[R8]), (0x51C_3556, 0, 0));
    for (first, second) in LOST {
        let p = pair(first, second, true);
        assert_eq!(test(&rig, &p, level.at()).0, 0x2FF_164, "{first:#x} {second:#x}");
        assert_eq!(process(&rig, &p, 1).0, 0x51C_3539, "{first:#x} {second:#x}");
        // (Without a hit the bodies are not asked for; the pair is still given back.)
        let (left, after) = process(&rig, &p, 0);
        assert_eq!((left, after.r[RCX]), (0x51C_3534, p.as_ptr() as u64));
    }
    for (index, to) in [(2, 0x51C_360D), (3, 0x51C_3539), (0xFFFF, 0x51C_3539)] {
        let mut regs = rig.regs();
        (regs.r[RCX], regs.r[RSI]) = (u64::from(handle(index, 5)), level.at());
        assert_eq!(rig.run(stub(&fix, 0x51C_3608), regs).0, to);
    }
}

#[test]
fn a_walk_over_the_pairs_ends_at_the_lists_end() {
    let rig = Rig::new();
    let fix = ccd_pairs::fix(rig.base);
    rig.stop(0x573_839);
    rig.stop(0x573_86C);
    // Entry 0 is the end; 3 leads to 2, 2 to 1, 1 to 0.
    let mut pairs = vec![0u8; 4 * 0x90];
    for i in 1..4usize {
        pairs[i * 0x90 + 0x4E] = i as u8 - 1;
    }
    let walk = |from: u64, at: u64, to: u64| {
        let mut regs = rig.regs();
        (regs.r[RAX], regs.r[R14], regs.r[RBX], regs.r[RBP]) = (to, at, pairs.as_ptr() as u64, from);
        rig.run(stub(&fix, 0x573_81C), regs)
    };
    for (from, at, to, entry) in [(3, 0, 0, 3), (3, 0, 1, 2), (3, 0, 2, 1), (2, 1, 2, 1)] {
        let (left, after) = walk(from, at, to);
        assert_eq!((left, after.r[RBP], after.r[R14]), (0x573_839, entry, to));
    }
    for (from, at, to) in [(3, 0, 3), (3, 0, 900), (0, 0, 0), (0, 0, 5)] {
        assert_eq!(walk(from, at, to).0, 0x573_86C);
    }
}

// ---- What hangs on an object that breaks ----

#[test]
fn a_bone_the_skeleton_no_longer_has_is_left_out() {
    let mut rig = Rig::new();
    let fix = attachments::fix(rig.base);
    for rva in [0x131_A8C2, 0x131_A902, 0x131_A938, 0x131_AB2A] {
        rig.stop(rva);
    }
    // Two parts, of three and two bones; a bone's number is at +0x1c of its 0x50 bytes.
    let bones: Vec<Vec<u32>> = [vec![10, 11, 12], vec![20, 21]]
        .iter()
        .map(|ids: &Vec<u32>| {
            let mut all = vec![0u32; ids.len() * 0x14];
            ids.iter().enumerate().for_each(|(i, id)| all[i * 0x14 + 7] = *id);
            all
        })
        .collect();
    let parts: Vec<Vec<u64>> = bones
        .iter()
        .map(|b| {
            let mut part = vec![0u64; 0x70 / 8];
            part[0x28 / 8] = b.as_ptr() as u64;
            part[0x68 / 8] = ((b.len() / 0x14) as u64) << 32;
            part
        })
        .collect();
    let skeleton = |parts_of: &[u64], count: u32, total: u32| {
        let mut s = vec![0u64; 0x1E0 / 8];
        s[2] = u64::from(count) << 32;
        s[3..3 + parts_of.len()].copy_from_slice(parts_of);
        s[0x1D0 / 8] = u64::from(total) << 32;
        s
    };
    let both = [parts[0].as_ptr() as u64, parts[1].as_ptr() as u64];
    let bone = |rig: &mut Rig, skeleton: u64, index: i32| {
        *rig.on_stack(0x70) = (index as u32 as u64) << 32;
        let mut regs = rig.regs();
        regs.r[RAX] = skeleton;
        rig.run(stub(&fix, 0x131_A8EB), regs)
    };
    let whole = skeleton(&both, 2, 5);
    for (index, id) in [10, 11, 12, 20, 21].into_iter().enumerate() {
        let (left, after) = bone(&mut rig, address(&whole[0]), index as i32);
        assert_eq!((left, after.r[RCX]), (0x131_A902, id));
    }
    for index in [-1, 5, 900, i32::MIN] {
        assert_eq!(bone(&mut rig, address(&whole[0]), index).0, 0x131_AB2A, "{index}");
    }
    assert_eq!(bone(&mut rig, 0, 0).0, 0x131_AB2A);
    // (Shrunk: the second part's address is still there, but no longer counted; an empty part; counts that cannot be.)
    for (s, index) in [
        (skeleton(&both, 1, 3), 3),
        (skeleton(&both, 1, 5), 4),
        (skeleton(&[both[0], 0], 2, 5), 3),
        (skeleton(&both, 0, 5), 0),
        (skeleton(&both, 49, 5), 0),
        (skeleton(&both, 2, 0), 0),
    ] {
        assert_eq!(bone(&mut rig, address(&s[0]), index).0, 0x131_AB2A);
    }
    for (a, b, to) in [(0x5000, 0x6000, 0x131_A8C2), (0, 0x6000, 0x131_AB2A), (0x5000, 0, 0x131_AB2A)] {
        *rig.on_stack(0x68) = 0x7777;
        *rig.on_stack(0x78) = 0;
        *rig.on_stack(0x80) = b;
        let mut regs = rig.regs();
        regs.r[RCX] = a;
        let (left, after) = rig.run(stub(&fix, 0x131_A8B8), regs);
        assert_eq!(left, to);
        if to == 0x131_A8C2 {
            assert_eq!((after.r[RAX], *rig.on_stack(0x78)), (0x7777, a));
        }
    }
    for (skeleton, to) in [(0x5000, 0x131_A938), (0, 0x131_AB2A)] {
        *rig.on_stack(0x78) = 21;
        let mut regs = rig.regs();
        regs.r[RAX] = skeleton;
        let (left, after) = rig.run(stub(&fix, 0x131_A930), regs);
        assert_eq!(left, to);
        if to == 0x131_A938 {
            assert_eq!((after.r[RCX], after.r[R8]), (skeleton, 21));
        }
    }
}

// ---- What swings on a body ----

static REBUILT: Mutex<Vec<[u64; 6]>> = Mutex::new(Vec::new());

extern "win64" fn rebuild(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64) {
    REBUILT.lock().unwrap().push([a, b, c, d, e, f]);
    // (The tables lie at +0x68 and +0x78; the second one's address changes.)
    // SAFETY: the object of the test below.
    unsafe { ((a + 0x18) as *mut u64).write(0x9999) };
}

#[test]
fn stale_tables_are_made_again_before_they_are_read() {
    let rig = Rig::new();
    let fix = hair_and_cloth::fix(rig.base);
    rig.stop(0x4F0_1517);
    rig.put(0x509_0B80, &absolute_jump(rebuild as *const () as usize));
    let child = vec![0u64; 0x210 / 8];
    for (dirty, child) in [(false, 0), (true, 0), (true, child.as_ptr() as u64)] {
        let mut object = vec![0u64; 0x210 / 8];
        object[0x78 / 8] = 6;
        object[0x80 / 8] = 0x4444;
        object[0xE8 / 8] = child;
        object[0x200 / 8] = if dirty { 0x43 << 32 } else { 0x03 << 32 };
        let at = object.as_ptr() as u64;
        let mut regs = rig.regs();
        regs.r[RCX] = at;
        REBUILT.lock().unwrap().clear();
        let (left, after) = rig.run(stub(&fix, 0x4F0_1507), regs);
        assert_eq!(left, 0x4F0_1517);
        assert_eq!((after.r[RSI], after.r[RDI], after.r[RBX]), (regs.r[R8], regs.r[RDX], 6));
        assert_eq!((after.r[RBP], after.r[R12], after.r[R13], after.r[R15]), (regs.r[RBP], regs.r[R12], regs.r[R13], regs.r[R15]));
        assert_eq!(after.r[R14], if dirty { 0x9999 } else { 0x4444 });
        // SAFETY: the object above, which the stub wrote to.
        assert_eq!(unsafe { ((at + 0x200) as *const u64).read_volatile() }, 0x03 << 32);
        let calls = REBUILT.lock().unwrap().clone();
        let of_child = if child == 0 { 0 } else { child + 0xC8 };
        let wanted = if dirty { vec![[at + 0x68, at + 0x88, at + 0x98, at + 0xA8, at + 0xC8, of_child]] } else { vec![] };
        assert_eq!(calls, wanted);
    }
}

#[test]
fn an_array_that_moved_marks_the_tables() {
    let rig = Rig::new();
    let fix = hair_and_cloth::fix(rig.base);
    rig.stop(0x1FC_984D);
    rig.stop(0x1D3_DB11);
    let parent = vec![0u64; 0x210 / 8];
    let dirty = |of: &Vec<u64>| {
        // SAFETY: an object of this test's, which a stub wrote to.
        unsafe { ((of.as_ptr() as usize + 0x204) as *const u8).read_volatile() }
    };
    for (rva, field, value, to) in [(0x1FC_9847, 0xC8, RBX, 0x1FC_984D), (0x1D3_DB0B, 0x98, RAX, 0x1D3_DB11)] {
        let mut object = vec![0u64; 0x210 / 8];
        for with_parent in [false, true] {
            object[0xF0 / 8] = if with_parent { parent.as_ptr() as u64 } else { 0 };
            object[0x200 / 8] = 0;
            let mut regs = rig.regs();
            regs.r[RDI] = object.as_ptr() as u64 + field;
            let (left, after) = rig.run(stub(&fix, rva), regs);
            assert_eq!((left, dirty(&object)), (to, 0x40));
            // SAFETY: as above.
            let written = unsafe { ((object.as_ptr() as usize + field as usize) as *const [u64; 2]).read_volatile() };
            assert_eq!((written[0] as u32, written[1]), (regs.r[RSI] as u32, regs.r[value]));
            assert_same(&after, &regs, &[RAX]);
            assert_eq!(dirty(&parent), if field == 0xC8 && with_parent { 0x40 } else { dirty(&parent) });
        }
    }
    assert_eq!(dirty(&parent), 0x40);
}

// ---- An area cleared while it is filled ----

static ORDERED: Mutex<Vec<(u64, u64)>> = Mutex::new(Vec::new());

extern "win64" fn add_dependency(node: u64, flag: u64) {
    ORDERED.lock().unwrap().push((node, flag & 0xFFFF_FFFF));
}

extern "win64" fn current_node() -> u64 {
    0xC0DE
}

#[test]
fn a_slot_is_shown_once_it_is_whole_and_the_clearing_waits() {
    let mut rig = Rig::new();
    let fix = world_clear::fix(rig.base);
    // A call of the stub, then the stop.
    let call = |code: &[u8]| {
        let mut all = vec![0xE8, 16, 0, 0, 0, 0xFF, 0x15, 0x02, 0, 0, 0, 0xEB, 0x08];
        all.extend_from_slice(&(faults_test_stop as *const () as u64).to_le_bytes());
        all.extend_from_slice(code);
        all
    };
    let flags = [0x20_0000u32; 8];
    let pool = [0u64, 0, 0, 0, 0, flags.as_ptr() as u64, 0x1_FFFF];
    rig.put(0xA04_EC10, &(pool.as_ptr() as u64).to_le_bytes());
    let entry = [0u64; 2];
    let mut regs = rig.regs();
    (regs.r[RCX], regs.r[RDX]) = (entry.as_ptr() as u64, 3);
    let (_, after) = rig.run(&call(stub(&fix, 0xE5_1040)), regs);
    // SAFETY: the two arrays above, which the stub wrote to.
    let (entry, flags) = unsafe { (std::ptr::read_volatile(&entry), std::ptr::read_volatile(&flags)) };
    assert_eq!((entry[0], flags[3], flags[2]), (3, 0x21_FFFF, 0x20_0000));
    assert_same(&after, &regs, &[RAX, R8]);

    rig.put(0x190_2FD0, &absolute_jump(add_dependency as *const () as usize));
    rig.put(0x12E_C1F0, &absolute_jump(current_node as *const () as usize));
    *rig.on_stack(0x50) = 0x1313;
    let regs = rig.regs();
    let (_, after) = rig.run(&call(stub(&fix, 0x2E1_DD38)), regs);
    assert_eq!((after.r[RAX], ORDERED.lock().unwrap().clone()), (0xC0DE, vec![(0x1313, 1)]));
    for kept in [RBX, RBP, RSI, RDI, R12, R13, R14, R15] {
        assert_eq!(after.r[kept], regs.r[kept]);
    }
}

// ---- Pools ----

#[test]
fn every_event_is_given_once_and_the_upper_ones_are_not_lost() {
    let mask = AtomicU64::new((1 << 40) - 1);
    let given: BTreeSet<usize> = (0..40).map(|_| event_slots::alloc_slot(&mask, 0x1000, 8, 40)).collect();
    assert_eq!(given, (0..40).map(|i| 0x1000 + i * 8).collect());
    assert_eq!(mask.load(std::sync::atomic::Ordering::Relaxed), 0);
    // Empty: it waits for the one that is given back.
    std::thread::scope(|s| {
        let waits = s.spawn(|| event_slots::alloc_slot(&mask, 0x1000, 8, 40));
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert!(!waits.is_finished());
        mask.fetch_or(1 << 33, std::sync::atomic::Ordering::AcqRel);
        assert_eq!(waits.join().unwrap(), 0x1000 + 33 * 8);
    });
}

#[test]
fn a_full_pool_of_jobs_goes_on_in_slots_of_ours() {
    async_jobs::check_the_overflow();
}

#[test]
fn an_interior_without_bounds_is_an_empty_one() {
    assert_eq!(interiors::guarded(0x1000), 0x1070);
    // SAFETY: the bounds that stand in.
    let [min, max] = unsafe { (interiors::guarded(0) as *const [[f32; 4]; 2]).read() };
    assert_eq!(interiors::guarded(0) % 16, 0);
    assert!((0..3).all(|i| min[i] > max[i]));
}

// ---- All of them ----

fn decode(bytes: &[u8], at: u64) -> Vec<Instruction> {
    Decoder::with_ip(64, bytes, at, DecoderOptions::NONE).into_iter().collect()
}

fn near_target(i: &Instruction) -> Option<u64> {
    matches!(i.op0_kind(), OpKind::NearBranch64 | OpKind::NearBranch32).then(|| i.near_branch_target())
}

/// The code of a stub, instruction by instruction: its own branches lead to instructions of its own, and what it goes on to outside.
fn ways_out(code: &[u8], at: u64) -> Vec<u64> {
    let (mut starts, mut targets, mut out, mut pos) = (BTreeSet::new(), Vec::new(), Vec::new(), 0);
    while pos < code.len() {
        let mut decoder = Decoder::with_ip(64, &code[pos..], at + pos as u64, DecoderOptions::NONE);
        let i = decoder.decode();
        assert!(!i.is_invalid(), "+{pos:#x}");
        starts.insert(i.ip());
        pos += i.len();
        if let Some(to) = near_target(&i) {
            targets.push(to);
        }
        if i.flow_control() == FlowControl::IndirectBranch {
            // (Always `jmp [rip+0]`, and then the address.)
            assert_eq!(code[pos - 6..pos], [0xFF, 0x25, 0, 0, 0, 0]);
            out.push(u64::from_le_bytes(code[pos..pos + 8].try_into().unwrap()));
            pos += 8;
        }
    }
    for to in targets {
        assert!(starts.contains(&to), "a branch of the stub's to {:#x}", to - at);
    }
    out
}

/// The function of the program that has this place, by its own table.
fn function_of(info: &larp_pe::ImageInfo, base: usize, rva: usize) -> Option<(usize, usize)> {
    let table = info.sections.iter().find(|s| s.name.starts_with(".pdata")).expect("a table of functions");
    // SAFETY: the section lies in the program laid out at `base`.
    let entries = unsafe { std::slice::from_raw_parts((base + table.rva as usize) as *const [u32; 3], table.virtual_size as usize / 12) };
    let after = entries.partition_point(|e| e[0] as usize <= rva && e[0] != 0);
    let [begin, end, _] = *entries.get(after.checked_sub(1)?)?;
    (rva < end as usize).then_some((begin as usize, end as usize))
}

#[test]
#[ignore = "needs the game's program (DUVALBR_TEST_PROGRAM)"]
fn the_places_are_whole_instructions_nothing_else_jumps_into() {
    let laid = super::super::program_tests::lay_out();
    let base = laid.base;
    let code = |from: usize, to: usize| {
        // SAFETY: in the program just laid out.
        unsafe { std::slice::from_raw_parts((base + from) as *const u8, to - from) }
    };
    for fix in FIXES.map(|f| f(base)) {
        for (rva, bytes) in fix.anchors.iter().copied().chain(fix.edits.iter().map(|e| (e.rva, e.old))) {
            assert_eq!(code(rva, rva + bytes.len()), bytes, "{}: +{rva:#x}", fix.name);
        }
        for edit in &fix.edits {
            let (rva, end) = (edit.rva, edit.rva + edit.old.len());
            let Some((from, to)) = function_of(&laid.info, base, rva) else {
                assert!(matches!(edit.new, New::Function(_)), "{}: +{rva:#x} is in no function", fix.name);
                continue;
            };
            let all = decode(code(from, to), from as u64);
            let starts: BTreeSet<u64> = all.iter().map(Instruction::ip).collect();
            assert!(starts.contains(&(rva as u64)) && (end == to || starts.contains(&(end as u64))), "{}: +{rva:#x} cuts an instruction", fix.name);
            for i in &all {
                let own = (rva as u64..end as u64).contains(&i.ip());
                if let Some(target) = near_target(i).filter(|_| !own) {
                    assert!(!(rva as u64 + 1..end as u64).contains(&target), "{}: +{:#x} jumps into +{rva:#x}", fix.name, i.ip());
                }
            }
            if let New::Jump(stub) | New::Call(stub) = &edit.new {
                for out in ways_out(stub, 0x1000) {
                    let out = out - base as u64;
                    let (from, to) = function_of(&laid.info, base, out as usize).expect("a function");
                    assert!(decode(code(from, to), from as u64).iter().any(|i| i.ip() == out), "{}: on to +{out:#x}, inside an instruction", fix.name);
                }
            }
        }
    }
}

/// With what the engine can handle, each stub leaves what the engine's own instructions leave (but for the registers named, which the code after them
/// writes before it reads them).
#[test]
#[ignore = "needs the game's program (DUVALBR_TEST_PROGRAM)"]
fn the_stubs_leave_what_the_engine_leaves() {
    let rig = Rig::over(super::super::program_tests::lay_out().base);
    let base = rig.base;
    let both = |fix: &Fix, rva: usize, stops: &[usize], regs: Regs, but: &[usize]| {
        // SAFETY: in the program laid out; put back below.
        let was: Vec<[u8; 5]> = stops.iter().map(|s| unsafe { ((base + s) as *const [u8; 5]).read_unaligned() }).collect();
        stops.iter().for_each(|&s| rig.stop(s));
        let own = rig.run_at(rva, regs);
        let ours = rig.run(stub(fix, rva), regs);
        stops.iter().zip(&was).for_each(|(&s, was)| rig.put(s, was));
        assert_eq!(ours.0, own.0, "+{rva:#x}");
        assert_same(&ours.1, &own.1, but);
        own.0
    };
    // Legs and feet, with a body.
    let fix = leg_ik::fix(base);
    let mut body = [0u32; 16];
    body[10] = 7.25f32.to_bits();
    let with = component(body.as_ptr() as u64);
    let with = with.as_ptr() as u64;
    for (rva, state, on, round) in [
        (0x202_15C5, RSI, 0x202_15D0, 0x202_16DD),
        (0x340_A363, RDI, 0x340_A36A, 0x340_A386),
        (0x00D_6243, RSI, 0x00D_624A, 0x00D_6262),
        (0x00D_16FF, RDI, 0x00D_1706, 0x00D_171F),
    ] {
        for of in [[0u64, with], [0, 0]] {
            let mut regs = rig.regs();
            regs.r[state] = of.as_ptr() as u64;
            both(&fix, rva, &[on, round], regs, &[RAX]);
        }
    }
    for (rva, on) in [(0x202_1659, 0x202_166A), (0x340_A482, 0x340_A48E), (0x00D_644C, 0x00D_645D), (0x00D_181C, 0x00D_1828), (0x202_6FD2, 0x202_6FE3)] {
        let mut regs = rig.regs();
        regs.r[RAX] = with;
        both(&fix, rva, &[on], regs, &[]);
    }
    let mut regs = rig.regs();
    regs.r[R14] = with;
    both(&fix, 0x00C_AA76, &[0x00C_AA91], regs, &[]);
    for (al, component) in [(0, with), (1, with), (0, 0)] {
        let mut regs = rig.regs();
        (regs.r[RAX], regs.r[R14]) = (al, component);
        both(&fix, 0x00C_AA2A, &[0x00C_AA34, 0x00C_AA93], regs, &[RCX]);
    }
    // Pairs whose bodies are there.
    let fix = ccd_pairs::fix(base);
    let level = Level::new();
    rig.put(0xABB_F348, &level.at().to_le_bytes());
    for (first, second, tested) in [(0, 1, true), (1, 0, true), (0, 0, true), (0, 1, false)] {
        let p = pair(handle(first, 5), handle(second, 5), tested);
        let mut regs = rig.regs();
        (regs.r[RAX], regs.r[RDX], regs.r[R14]) = (u64::from(p[1]), level.at(), p.as_ptr() as u64);
        // (Not to be tested: only the nought counts, the rest is taken from the stack again.)
        let but: &[usize] = if tested { &[RAX, RCX, RDX, R8, R9, R11] } else { &[RAX, RCX, RDX, R8, R9, R10, R11, R12, R13, R15] };
        both(&fix, 0x2FE_B48, &[0x2FE_BB0, 0x2FF_167], regs, but);
        for hit in [1, 2] {
            let mut regs = rig.regs();
            (regs.r[RAX], regs.r[RSI]) = (hit, p.as_ptr() as u64);
            both(&fix, 0x51C_34DC, &[0x51C_3556, 0x51C_3534, 0x51C_3539], regs, &[R9, R10, R11]);
        }
    }
    for index in 0..3 {
        let mut regs = rig.regs();
        (regs.r[RCX], regs.r[RSI]) = (u64::from(handle(index, 5)), level.at());
        both(&fix, 0x51C_3608, &[0x51C_360D], regs, &[]);
    }
    let mut pairs = vec![0u8; 6 * 0x90];
    for i in 1..6usize {
        pairs[i * 0x90 + 0x4E] = i as u8 - 1;
    }
    for (from, at, to) in [(5, 0, 0), (5, 0, 1), (5, 0, 4), (3, 2, 4)] {
        let mut regs = rig.regs();
        (regs.r[RAX], regs.r[R14], regs.r[RBX], regs.r[RBP]) = (to, at, pairs.as_ptr() as u64, from);
        both(&fix, 0x573_81C, &[0x573_839], regs, &[]);
    }
}

/// Of a fix whose last part is refused nothing stays.
#[test]
fn a_fix_goes_in_whole_or_not_at_all() {
    let rig = Rig::new();
    const CODE: [u8; 8] = [0x48, 0x8B, 0x47, 0x08, 0x4C, 0x8B, 0x78, 0x40];
    rig.put(0x1000, &CODE);
    rig.put(0x2000, &CODE);
    let bytes = |rva: usize| {
        // SAFETY: put there above.
        unsafe { ((rig.base + rva) as *const [u8; 8]).read_volatile() }
    };
    let fix = |second: Edit| Fix { name: "a test", switch: "", anchors: vec![(0x1000, &CODE)], edits: vec![Edit::bytes(0x1000, &CODE, vec![0x90; 8]), second] };
    // SAFETY: the test's own memory, which nothing runs.
    unsafe {
        // (Refused: another length.)
        assert_eq!(put_in(rig.base, &fix(Edit::bytes(0x2000, &CODE, vec![0x90; 7]))), Ok(false));
        assert_eq!((bytes(0x1000), bytes(0x2000)), (CODE, CODE));
        // (Other code in the second place: nothing is tried.)
        assert_eq!(put_in(rig.base, &fix(Edit::bytes(0x2000, &[0xCC; 8], vec![0x90; 8]))), Ok(false));
        assert_eq!(bytes(0x1000), CODE);
        assert_eq!(put_in(rig.base, &fix(Edit::bytes(0x2000, &CODE, vec![0x90; 8]))), Ok(true));
        assert_eq!((bytes(0x1000), bytes(0x2000)), ([0x90; 8], [0x90; 8]));
    }
}
