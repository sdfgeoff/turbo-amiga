// The supplied disk uses Amiga OFS. Follow the data-block chain of each
// requested file, checking its owner and sequence before copying the payload.
use std::{env, fs, path::PathBuf};
fn num(b: &[u8], i: usize) -> usize {
    u32::from_be_bytes(b[i..i + 4].try_into().unwrap()) as usize
}
fn main() {
    let path = "Turbo (1988)(MicroIllusions)[cr PNA].adf";
    println!("cargo:rerun-if-changed={path}");
    let disk = fs::read(path).expect("Place the original Turbo ADF beside Cargo.toml");
    assert_eq!(disk.len(), 901120);
    let block = |i: usize| &disk[i * 512..i * 512 + 512];
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for (parent, names) in [
        ("Turbo","turbo"),("Ins","One_Player Two_Player"),("maps", "T1 T2 T3"),
        ("gr", "title cm tiles weapons rc npc expl train Gadgets mph gate other win pick plr1 plr2 credit cr"),
        ("sounds", "expl missile Damage.snd TearOut.snd siren bell scream bass car ungk"),
    ] {
        for name in names.split_whitespace() {
            let label = |b: &[u8], n: &str| {
                b[432] as usize == n.len() && &b[433..433 + n.len()] == n.as_bytes()
            };
            let id = (2..1760)
                .find(|&i| {
                    let b = block(i);
                    num(b, 0) == 2
                        && num(b, 508) == 0xfffffffd
                        && label(b, name)
                        && (parent=="Turbo" || label(block(num(b, 500)), parent))
                })
                .unwrap_or_else(|| panic!("Missing {parent}/{name}"));
            let header = block(id);
            let mut next = num(header, 16);
            let mut data = vec![];
            let mut seq = 1;
            while next != 0 {
                let b = block(next);
                assert_eq!((num(b, 0), num(b, 4), num(b, 8)), (8, id, seq));
                seq += 1;
                data.extend_from_slice(&b[24..24 + num(b, 12)]);
                next = num(b, 16);
            }
            assert_eq!(data.len(), num(header, 324));
            fs::write(out.join(format!("{parent}-{name}")), data).unwrap();
        }
    }
}
