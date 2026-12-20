//! Turbo-specific runtime. See REVERSE.md for the recovered control flow.
//! All routine addresses below are offsets from the executable's code hunk.
use m68k::{AddressBus, CpuCore};
const C: u32 = 0x10000;
// The compiler addresses globals and jump stubs through A4 (data + $7ffe).
const A: u32 = 0x37ffe;
const HW: u32 = 0xdff000;
const GFX: u32 = 0x5000;
const END: u32 = 0x7000;
macro_rules! files {($($n:literal),*)=>{ &[$(($n,include_bytes!(concat!(env!("OUT_DIR"),"/",$n)).as_slice())),*] }}
const FILES: &[(&str, &[u8])] = files!(
    "Ins-One_Player",
    "Ins-Two_Player",
    "gr-tiles",
    "gr-Gadgets",
    "gr-rc",
    "gr-npc",
    "gr-weapons",
    "gr-expl",
    "gr-train",
    "gr-other",
    "gr-gate",
    "gr-win",
    "gr-mph",
    "gr-plr1",
    "gr-plr2",
    "gr-title",
    "gr-credit",
    "gr-pick",
    "gr-cr",
    "maps-T1",
    "maps-T2",
    "maps-T3"
);
struct Bus(Vec<u8>);
impl Bus {
    fn w(&self, p: u32) -> u16 {
        u16::from_be_bytes(self.0[p as usize..][..2].try_into().unwrap())
    }
    fn l(&self, p: u32) -> u32 {
        u32::from_be_bytes(self.0[p as usize..][..4].try_into().unwrap())
    }
    fn put(&mut self, p: u32, v: &[u8]) {
        self.0[p as usize..][..v.len()].copy_from_slice(v)
    }
    fn text(&mut self, x: i32, y: i32, text: &[u8], color: u8) {
        use font8x8::UnicodeFonts;
        for (i, &b) in text.iter().enumerate() {
            if let Some(glyph) = font8x8::BASIC_FONTS.get(b as char) {
                for (j, row) in glyph.iter().enumerate() {
                    for k in 0..8 {
                        let u = x + i as i32 * 8 + k;
                        let v = y - 6 + j as i32;
                        if row & (1 << k) != 0 && (0..352).contains(&u) && (0..232).contains(&v) {
                            for plane in 0..10 {
                                let p = 0x40000 + plane * 10208 + (v * 44 + u / 8) as usize;
                                let mask = 128 >> (u % 8);
                                if color & (1 << (plane % 5)) != 0 {
                                    self.0[p] |= mask
                                } else {
                                    self.0[p] &= !mask
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    // A write to BLTSIZE launches a rectangular transfer. The low eight
    // bits of BLTCON0 are a truth table indexed by the A, B and C input bits.
    // The zero flag also feeds Turbo's pixel collision tests.
    fn blit(&mut self, size: u16) {
        let r = HW;
        let ctl = self.w(r + 64);
        let ctl1 = self.w(r + 66);
        let width = if size & 63 == 0 { 64 } else { size & 63 };
        let mut ptr = [80, 76, 72, 84].map(|i| self.l(r + i));
        let stride = [100, 98, 96, 102].map(|i| self.w(r + i) as i16 as u32);
        let mut val = [116, 114, 112].map(|i| self.w(r + i));
        let mut last = [0u16; 2];
        let mut nz = 0;
        let desc = ctl1 & 2 != 0;
        for _ in 0..size >> 6 {
            for x in 0..width {
                let mut v = val;
                for i in 0..3 {
                    if ctl & (0x800 >> i) != 0 {
                        v[i] = self.w(ptr[i]);
                        val[i] = v[i];
                        ptr[i] = if desc { ptr[i] - 2 } else { ptr[i] + 2 };
                    }
                    if i == 0 {
                        if x == 0 {
                            v[i] &= self.w(r + 68)
                        }
                        if x + 1 == width {
                            v[i] &= self.w(r + 70)
                        }
                    }
                    if i < 2 {
                        let shift = if i == 0 { ctl >> 12 } else { ctl1 >> 12 };
                        let old = v[i];
                        v[i] = if desc {
                            ((v[i] as u32) << shift | (last[i] as u32) >> (16 - shift)) as u16
                        } else {
                            ((v[i] as u32) >> shift | (last[i] as u32) << (16 - shift)) as u16
                        };
                        last[i] = old;
                    }
                }
                let [a, b, c] = v;
                let mut out = 0;
                for j in 0..8 {
                    if ctl & (1 << j) != 0 {
                        out |= (if j & 4 != 0 { a } else { !a })
                            & (if j & 2 != 0 { b } else { !b })
                            & (if j & 1 != 0 { c } else { !c })
                    }
                }
                nz |= out;
                if ctl & 256 != 0 {
                    self.write_word(ptr[3], out);
                    ptr[3] = if desc { ptr[3] - 2 } else { ptr[3] + 2 };
                }
            }
            for i in 0..4 {
                if ctl & (0x800 >> i) != 0 {
                    ptr[i] = if desc {
                        ptr[i].wrapping_sub(stride[i])
                    } else {
                        ptr[i].wrapping_add(stride[i])
                    }
                }
            }
        }
        for (i, o) in [80, 76, 72, 84].into_iter().enumerate() {
            self.write_long(r + o, ptr[i])
        }
        self.write_word(r + 2, if nz == 0 { 8192 } else { 0 });
    }
}
impl AddressBus for Bus {
    fn read_byte(&mut self, p: u32) -> u8 {
        self.0[p as usize]
    }
    fn read_word(&mut self, p: u32) -> u16 {
        self.w(p)
    }
    fn read_long(&mut self, p: u32) -> u32 {
        self.l(p)
    }
    fn write_byte(&mut self, p: u32, v: u8) {
        self.0[p as usize] = v
    }
    fn write_word(&mut self, p: u32, v: u16) {
        self.put(p, &v.to_be_bytes());
        if p == HW + 88 {
            self.blit(v)
        }
    }
    fn write_long(&mut self, p: u32, v: u32) {
        self.put(p, &v.to_be_bytes())
    }
}
pub struct Machine {
    m: Bus,
    c: CpuCore,
    heap: u32,
    file: usize,
    pos: usize,
    pub input: [u32; 2],
    pub delay: u32,
    course: usize,
    palette: [u16; 32],

    pub finished: bool,
    pub sounds: Vec<(usize, u16)>,
    markers: [(i16, i16); 2],
    pub playing: bool,
    menu: bool,
    pub two: bool,
}
impl Machine {
    pub fn new(two: bool, seed: u32) -> Self {
        let mut m = Bus(vec![0; 0x1000004]);
        let d = include_bytes!(concat!(env!("OUT_DIR"), "/Turbo-turbo"));
        // Only this disk revision is supported. Load the two initialized
        // hunks and apply each HUNK_RELOC32 group against its target.
        m.put(C, &d[40..0x11bc4]);
        m.put(0x30000, &d[0x11bf0..0x1371c]);
        for (seg, mut p) in [(C, 0x11bc8), (0x30000, 0x13720)] {
            let mut next = || {
                p += 4;
                u32::from_be_bytes(d[p - 4..p].try_into().unwrap())
            };
            loop {
                let n = next();
                if n == 0 {
                    break;
                }
                let base = [C, 0x30000, 0x39000][next() as usize];
                for _ in 0..n {
                    let at = seg + next();
                    m.write_long(at, base + m.l(at));
                }
            }
        }
        m.write_long(A + 0x8ce, GFX);
        m.write_long(A - 0x6774, seed);
        for i in 0..2 {
            let b = 0x8000 + i * 40;
            m.write_long(A - 0x63d0 + i * 4, b);
            m.write_word(b, 44);
            m.write_word(b + 2, 232);
            m.write_byte(b + 5, 5);
            for j in 0..5 {
                m.write_long(b + 8 + j * 4, 0x40000 + (5 * i + j) * 10208)
            }
        }
        m.write_long(A - 0x63d4, 1);
        let mut c = CpuCore::new();
        c.dar[12] = A;
        c.dar[15] = 0xeffff0;
        let mut s = Self {
            c,
            m,
            heap: 0x60000,
            file: 0,
            pos: 0,
            input: [64; 2],
            delay: 0,
            course: 0,
            palette: [0; 32],

            finished: false,
            sounds: vec![],
            markers: [(-6, -6); 2],
            playing: false,
            menu: false,
            two,
        };
        // Viewports, sprite banks, shift tables and the game object table.
        for pc in [0x11f4, 0xb6ba, 0xc834, 0x3cfa] {
            s.start(pc);
            s.run();
            assert_eq!(s.c.pc, END);
        }
        s.start(if two { 0x42c } else { 0x88 });
        s
    }
    fn start(&mut self, pc: u32) {
        self.c.prefetch_count = 0;
        self.c.pc = C + pc;
        self.c.dar[15] -= 4;
        self.m.write_long(self.c.dar[15], END);
    }
    fn ret(&mut self, d: u32) {
        let sp = self.c.dar[15];
        self.c.dar[0] = d;
        self.c.prefetch_count = 0;
        self.c.pc = self.m.l(sp);
        self.c.dar[15] += 4;
    }
    pub fn title(&mut self) {
        self.c.dar[15] = 0xeffff0;
        self.start(0x174e);
        while self.c.pc != END {
            self.run()
        }
    }
    pub fn paused(&self) -> bool {
        self.c.pc == C + 0xc378
    }
    pub fn pause(&mut self) {
        self.m.write_word(A - 0x4a08, 1)
    }
    pub fn abort(&mut self) {
        self.m.write_word(A - 0x4a08, 2)
    }
    pub fn selecting(&self) -> bool {
        self.c.pc == C + 0x1968
    }
    pub fn select(&mut self) {
        self.c.dar[15] = 0xeffff0;
        self.menu = true;
        self.start(0x18a8)
    }
    #[cfg(test)]
    pub fn choose(&mut self, two: bool) {
        self.m.write_word(A - 0x4a08, if two { 4 } else { 2 });
    }
    pub fn render(&self, out: &mut [u8]) {
        let screen = self.m.l(A - 0x5d80) as usize;
        let planes = &self.m.0[0x40000 + screen * 51040..];
        let pal = self.palette.map(|v| {
            [
                ((v >> 8) & 15) as u8 * 17,
                ((v >> 4) & 15) as u8 * 17,
                (v & 15) as u8 * 17,
                255,
            ]
        });
        for (i, chunk) in out.chunks_exact_mut(32).enumerate() {
            let [a, b, c, d, e] = [0, 1, 2, 3, 4].map(|k| planes[i + 10208 * k]);
            for (j, pixel) in chunk.chunks_exact_mut(4).enumerate() {
                let k = 7 - j;
                let idx = (a >> k & 1)
                    | ((b >> k & 1) << 1)
                    | ((c >> k & 1) << 2)
                    | ((d >> k & 1) << 3)
                    | ((e >> k & 1) << 4);
                pixel.copy_from_slice(&pal[idx as usize]);
            }
        }
        for (i, &(x, y)) in self.markers.iter().enumerate() {
            if y < 0 || self.finished {
                continue;
            }
            let sprite = self.m.l(A - if i == 0 { 0x7088 } else { 0x7068 });
            for row in 0..4 {
                let lo = self.m.w(sprite + 4 + row * 4);
                let hi = self.m.w(sprite + 6 + row * 4);
                for col in 0..16 {
                    let index = (lo >> (15 - col) & 1) | ((hi >> (15 - col) & 1) << 1);
                    if index == 0 {
                        continue;
                    }
                    let offset = ((y as usize + row as usize) * 352 + (x + 16) as usize + col) * 4;
                    out[offset..offset + 4].copy_from_slice(&pal[16 + i * 4 + index as usize]);
                }
            }
        }
    }
    // Yield on frame swaps, deliberate delays and busy waits for input.
    // Other subroutines retain their original stack and register state.
    pub fn run(&mut self) {
        if self.finished {
            return;
        }
        self.delay = 0;
        let mut trace = [0; 16];
        for n in 0..3000000 {
            let p = self.c.pc;
            if p == END {
                if self.menu {
                    self.menu = false;
                    self.two = self.c.dar[0] == 1;
                    self.start(if self.two { 0x42c } else { 0x88 });
                    continue;
                }
                return;
            }
            let pc = p.wrapping_sub(C);
            trace[n % 16] = pc;
            if !(C..C + 0x11b9c).contains(&p) && !(0x30000..0x3027c).contains(&p) {
                if p == GFX - 0x1c8 || p == GFX - 0x1ce {
                    self.ret(self.c.dar[0]);
                    continue;
                }
                panic!("pc {p:x} from {:x?} regs {:x?}", trace, self.c.dar)
            }
            if pc == 0xc378 && n > 0 {
                return;
            }
            if self.menu
                && n > 0
                && matches!(
                    pc,
                    0x1944 | 0x1950 | 0x1968 | 0x1470 | 0x147c | 0x14d6 | 0x1674 | 0x16aa
                )
            {
                return;
            }
            match pc {
                0xcf74
                | 0x100cc
                | 0x1240
                | 0x1165a
                | 0x11698
                | 0x1017c
                | 0x101f8
                | 0x103d4
                | 0x10ff6
                | 0x10126
                | 0x1024e
                | 0x102d2
                | 0x11852..=0x11b9c
                | 0x7e7a
                | 0xc4c6
                | 0xa65c
                | 0xbf0e
                | 0xbfa6
                | 0xa14
                | 0x1b7e
                | 0xb0ca => {
                    let sp = self.c.dar[15];
                    let [a, b, c, d] = [4, 8, 12, 16].map(|i| self.m.l(sp + i));
                    let m = &mut self.m;
                    let mut v = 0;
                    match pc {
                        0xcf74 => {
                            let bytes = &m.0[b as usize..];
                            let text =
                                bytes[..bytes.iter().position(|&v| v == 0).unwrap()].to_vec();
                            m.text(
                                m.w(a) as i32,
                                m.w(a + 2) as i32 + 6 + 8 * m.w(a + 14) as i32,
                                &text,
                                c as u8,
                            );
                            m.write_word(a + 14, m.w(a + 14) + 1);
                        }
                        0x100cc => {
                            let src = &FILES[self.file].1[self.pos..];
                            if !src.is_empty() {
                                let n = src
                                    .iter()
                                    .position(|&x| x == 10)
                                    .map_or(src.len(), |i| i + 1)
                                    .min(b as usize - 1);
                                m.put(a, &src[..n]);
                                m.write_byte(a + n as u32, 0);
                                self.pos += n;
                                v = a;
                            }
                        }
                        0x1165a | 0x11698 => v = 1,
                        0x1240 => {
                            let bytes = &m.0[a as usize..];
                            let text =
                                bytes[..bytes.iter().position(|&v| v == 0).unwrap()].to_vec();
                            let x = if (b as i16) < 0 {
                                176 - text.len() as i32 * 4
                            } else {
                                b as i32
                            };
                            m.text(x + 1, c as i32 + 1, &text, m.l(sp + 20) as u8);
                            m.text(x, c as i32, &text, d as u8);
                        }
                        0x101f8 => v = self.pos as u32,
                        0x1017c => self.pos = b as usize,
                        0x103d4 => {
                            let bytes = &m.0[a as usize..];
                            let name = std::str::from_utf8(
                                &bytes[..bytes.iter().position(|&b| b == 0).unwrap()],
                            )
                            .unwrap()
                            .to_lowercase()
                            .replace("turbo:", "")
                            .replace('/', "-");
                            self.file = FILES
                                .iter()
                                .position(|(s, _)| s.eq_ignore_ascii_case(&name))
                                .unwrap_or_else(|| panic!("{name}"));
                            self.pos = 0;
                            v = 1;
                        }
                        0x10126 => {
                            let len = (b * c) as usize;
                            m.put(a, &FILES[self.file].1[self.pos..self.pos + len]);
                            self.pos += len;
                            v = c;
                        }
                        0x1024e => {
                            v = u16::from_be_bytes(
                                FILES[self.file].1[self.pos..self.pos + 2]
                                    .try_into()
                                    .unwrap(),
                            ) as u32;
                            self.pos += 2;
                        }
                        0x102d2 => {
                            v = FILES[self.file].1.get(self.pos).copied().unwrap_or(255) as u32;
                            self.pos += 1;
                        }
                        0x11852 => {
                            v = self.heap;
                            self.heap += (a + 7) & !7;
                        }
                        0x1195c => {
                            for i in 0..5 {
                                let from = m.l(a + 8 + i * 4);
                                let to = m.l(d + 8 + i * 4);
                                m.0.copy_within(from as usize..from as usize + 10208, to as usize);
                                if m.l(sp + 36) == 0 {
                                    m.0[to as usize..to as usize + 10208].fill(0);
                                }
                            }
                            v = 5;
                        }
                        0x119c2 => self.markers = [(-6, -6); 2],
                        0x119e6 => v = b,
                        0x11a6a => {
                            self.markers[usize::from(b == A - 0x7068)] = (c as i16, d as i16)
                        }
                        0x11892 | 0x11990 | 0x11b30 | 0x11a8a | 0x11a4a | 0x11a7e => {}
                        0x11a2c => {
                            for i in 0..32 {
                                self.palette[i] = m.w(b + i as u32 * 2)
                            }
                        }
                        0x11b38 | 0x11a3e | 0x11b44 | 0x10ff6 | 0xc4c6 => {}
                        0xa65c => {
                            // Sample descriptors referenced by the loader at $a9d0.
                            let n = match A.wrapping_sub(a) {
                                0x6e86..=0x6ee6 => 5,
                                0x6e26..=0x6e7e => 3,
                                0x6df6..=0x6e0e => 1,
                                0x6dbe..=0x6dd6 => 0,
                                0x6d86..=0x6d9e => 6,
                                0x6c6e..=0x6c86 => 7,
                                0x6d16..=0x6d2e => 8,
                                0x6cde..=0x6cf6 | 0x6d4e..=0x6d66 => 9,
                                0x6ca6..=0x6cbe => 4,
                                0x6c4e => 10,
                                _ => 2,
                            };
                            if a != 0 && n != 10 {
                                self.sounds.push((n, m.w(a)));
                            }
                        }
                        0x1b7e => {
                            self.finished = true;
                            return;
                        }
                        0x11af0 => {
                            self.palette[b as usize] =
                                (c as u16) << 8 | (d as u16) << 4 | m.l(sp + 20) as u16
                        }
                        0x7e7a => {
                            self.delay = a;
                            self.ret(0);
                            return;
                        }
                        0xbf0e => v = self.input[1],
                        0xbfa6 => {
                            v = self.input[0];
                            if self.menu {
                                let from = m.l(sp) - C;
                                if (0x1980..=0x19dc).contains(&from) {
                                    v &= !1
                                }
                                if from == 0x14da && v & 8 == 0 {
                                    v |= 2
                                }
                            }
                        }
                        0xb0ca => {
                            self.course = a as usize;
                            self.c.step(m);
                            continue;
                        }
                        _ => panic!(
                            "hook {pc:x} @{:x} args {a:x} {b:x} {c:x} {d:x}",
                            m.l(sp) - C
                        ),
                    }
                    self.ret(v);
                }
                0x2e6 | 0x802 => {
                    self.playing = true;
                    self.c.step(&mut self.m);
                }
                0x1bfe => {
                    self.playing = false;
                    self.c.step(&mut self.m);
                }
                0xbba2 => {
                    self.c.step(&mut self.m);

                    return;
                }
                _ => {
                    self.c.step(&mut self.m);
                }
            }
        }
        panic!("loop {trace:x?}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flow() {
        let mut s = Machine::new(false, 1);
        s.select();
        for i in 0..200 {
            if i == 10 {
                s.choose(false)
            }
            s.input[0] = if i == 20 { 2 } else { 64 };
            s.run();
        }
        assert!(s.playing);
    }
    #[test]
    fn race() {
        for two in [false, true] {
            let mut s = Machine::new(two, 1);
            s.input = [68, 68];
            for i in 0..1800 {
                s.run();
                if i == 150 {
                    assert!(s.playing);
                    assert!(s.markers[0].1 > 0);
                    assert!(!s.sounds.is_empty());
                }
                if s.finished {
                    break;
                }
            }
            if !two {
                assert!(s.finished)
            }
        }
    }
}
#[cfg(test)]
mod paths {
    use super::*;
    #[test]
    fn instructions() {
        let mut s = Machine::new(false, 1);
        s.title();
        s.select();
        for i in 0..85 {
            if i == 10 {
                s.choose(true)
            }
            s.input[0] = match i {
                16..=19 => 72,
                20 => 8,
                33 => 65,
                44 => 68,
                55 => 0,
                _ => 64,
            };
            s.run();
            if i == 30 {
                assert_eq!(s.c.pc, C + 0x16aa);
            }
        }
        assert!(s.two && !s.menu);
    }
    #[test]
    fn endings() {
        for two in [false, true] {
            for winner in [0, 1, 2] {
                if !two && winner == 2 {
                    continue;
                }
                let mut s = Machine::new(two, 2);
                while !s.playing {
                    s.run()
                }
                s.pause();
                s.run();
                assert_eq!(s.c.pc, C + 0xc378);
                s.pause();
                s.run();
                if winner == 0 {
                    s.abort()
                } else {
                    // Inject near-finish odometer readings, leaving the decision to the game.
                    let p = s.m.l(A - if winner == 1 { 0x641a } else { 0x6416 });
                    s.m.write_long(p + 12, 130 * 384);
                }
                for _ in 0..500 {
                    if s.finished {
                        break;
                    }
                    s.run()
                }
                assert!(s.finished, "two={two} winner={winner}");
            }
        }
    }
    #[test]
    fn traffic() {
        for seed in [0, 1, 2, 3, 5, 91] {
            let mut s = Machine::new(seed % 2 == 1, seed);
            for i in 0..640 {
                s.input = [
                    if i % 20 < 10 { 6 } else { 12 },
                    if i % 30 < 15 { 12 } else { 6 },
                ];
                s.run();
            }
            assert!(s.playing);
        }
    }
}
