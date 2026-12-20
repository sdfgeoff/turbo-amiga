"""List Turbo code offsets and resolve its A4 jump table. Requires Capstone 5."""
from argparse import ArgumentParser
from pathlib import Path
from struct import unpack_from
import re

from capstone import Cs, CS_ARCH_M68K, CS_MODE_M68K_000, CS_MODE_BIG_ENDIAN

parser = ArgumentParser(description=__doc__)
parser.add_argument('start', type=lambda x: int(x, 16), help='hex code offset')
parser.add_argument('end', type=lambda x: int(x, 16), help='exclusive hex offset')
args = parser.parse_args()
disk = (Path(__file__).resolve().parents[1] / 'Turbo (1988)(MicroIllusions)[cr PNA].adf').read_bytes()


def block(number):
    return disk[number * 512:(number + 1) * 512]


def longword(data, pos):
    return unpack_from('>I', data, pos)[0]


header = block(923)
assert header[432:438] == b'\x05turbo'
image = bytearray()
link = longword(header, 16)
while link:
    sector = block(link)
    assert longword(sector, 4) == 923
    image.extend(sector[24:24 + longword(sector, 12)])
    link = longword(sector, 16)
assert len(image) == 81812
code = image[40:0x11BC4]
data = image[0x11BF0:0x1371C]
cpu = Cs(CS_ARCH_M68K, CS_MODE_M68K_000 | CS_MODE_BIG_ENDIAN)
cpu.skipdata = True
for ins in cpu.disasm(bytes(code[args.start:]), args.start):
    if ins.address >= args.end:
        break
    annotation = ''
    call = re.fullmatch(r'-\$([0-9a-f]+)\(a4\)', ins.op_str)
    if call and ins.mnemonic == 'jsr':
        stub = 0x7FFE - int(call[1], 16)
        if data[stub:stub + 2] == b'\x4e\xf9':
            annotation = f' -> ${longword(data, stub + 2):05x}'
    print(f'{ins.address:05x}  {ins.mnemonic:9} {ins.op_str}{annotation}')
