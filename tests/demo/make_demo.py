"""Writes a small, made-up set of SolidWorks-like files for trying SW Pack.

The files are not real SolidWorks documents: they only hold what SW Pack reads
(the component list and a preview picture), in the same section layout. All
names, paths and pictures are invented for this project.

    python3 make_demo.py <output folder>

Creates "<output>/Projects" and "<output>/Shared library" (use both as search
folders). One assembly misses a part on purpose, to show how that is reported.
"""
import io
import os
import struct
import sys
import zlib

from PIL import Image, ImageDraw

MARK = bytes([0x14, 0x00, 0x06, 0x00, 0x08, 0x00])


def section(name, data, compress=True):
    raw = data
    if compress:
        c = zlib.compressobj(9, zlib.DEFLATED, -15)
        raw = c.compress(data) + c.flush()
    n = bytes(((b << 4) | (b >> 4)) & 0xFF for b in name.encode())
    return MARK + struct.pack('<5I', 0, 0, len(raw), len(data), len(n)) + n + raw


def preview(kind, hue):
    """An isometric block (part) or a group of blocks (assembly), 640x480."""
    img = Image.new('RGB', (640, 480), (255, 255, 255))
    d = ImageDraw.Draw(img)
    top, left, right = [tuple(int(c * f) for c in hue) for f in (1.0, 0.8, 0.62)]
    blocks = [(320, 200, 120, 90)] if kind == 'part' else [(250, 230, 90, 60), (390, 200, 80, 110), (320, 300, 140, 40)]
    for cx, cy, r, h in blocks:
        t = [(cx, cy - r // 2), (cx + r, cy), (cx, cy + r // 2), (cx - r, cy)]
        d.polygon(t, fill=top, outline=(40, 40, 40))
        d.polygon([t[3], t[2], (t[2][0], t[2][1] + h), (t[3][0], t[3][1] + h)], fill=left, outline=(40, 40, 40))
        d.polygon([t[2], t[1], (t[1][0], t[1][1] + h), (t[2][0], t[2][1] + h)], fill=right, outline=(40, 40, 40))
    b = io.BytesIO()
    img.save(b, 'PNG')
    return b.getvalue()


def write(path, kind, refs=(), hue=(150, 170, 200), drawing_of=None):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    out = b'DEMO'
    if refs:
        me = 'C:\\CAD\\' + os.path.basename(path)
        xml = '<?xml version="1.0"?><swComponents><swFile swDocType="2" swPath="%s"/>' % me
        xml += ''.join('<swFile swDocType="1" swPath="%s"/>' % r for r in refs)
        xml += '</swComponents>'
        out += section('swXmlContents/COMPINSTANCETREE', xml.encode())
    if drawing_of:
        # Drawings keep the model path as UTF-16 text, which SW Pack scans for.
        out += section('Header2', drawing_of.encode('utf-16-le'), compress=False)
    if kind != 'drawing':
        out += section('PreviewPNG', preview(kind, hue), compress=False)
    with open(path, 'wb') as f:
        f.write(out)


def main(root):
    P = os.path.join(root, 'Projects')
    L = os.path.join(root, 'Shared library')
    W = 'C:\\CAD\\Projects\\'
    WL = 'C:\\CAD\\Shared library\\'
    lib = {
        'Fasteners/M12 hex bolt.SLDPRT': (160, 160, 160),
        'Fasteners/M12 nut.SLDPRT': (150, 150, 150),
        'Valves/DN50 ball valve.SLDPRT': (200, 60, 60),
        'Motors/Gear motor 0.75 kW.SLDPRT': (60, 120, 200),
    }
    for rel, hue in lib.items():
        write(os.path.join(L, rel), 'part', hue=hue)

    def asm(rel, parts, hue):
        refs = []
        for p in parts:
            refs.append((WL + p[4:].replace('/', '\\')) if p.startswith('LIB:') else (W + p.replace('/', '\\')))
        write(os.path.join(P, rel), 'asm', refs, hue)

    # Pump station: a sub-assembly, own parts and library parts.
    for rel, hue in {
        'Pump station/Parts/PS-101 Base plate.SLDPRT': (120, 140, 160),
        'Pump station/Parts/PS-102 Pump housing.SLDPRT': (60, 110, 190),
        'Pump station/Frame/PS-111 Beam.SLDPRT': (130, 130, 130),
        'Pump station/Frame/PS-112 Leg.SLDPRT': (130, 130, 130),
    }.items():
        write(os.path.join(P, rel), 'part', hue=hue)
    asm('Pump station/Frame/PS-110 Frame.SLDASM', ['Pump station/Frame/PS-111 Beam.SLDPRT', 'Pump station/Frame/PS-112 Leg.SLDPRT', 'LIB:Fasteners/M12 hex bolt.SLDPRT'], (130, 140, 150))
    asm('Pump station/PS-100 Pump station.SLDASM', ['Pump station/Frame/PS-110 Frame.SLDASM', 'Pump station/Parts/PS-101 Base plate.SLDPRT', 'Pump station/Parts/PS-102 Pump housing.SLDPRT', 'LIB:Valves/DN50 ball valve.SLDPRT', 'LIB:Motors/Gear motor 0.75 kW.SLDPRT'], (70, 120, 200))

    # Filter unit: one library part is missing on purpose.
    for rel, hue in {'Filter unit/FU-201 Tank.SLDPRT': (90, 160, 120), 'Filter unit/FU-202 Lid.SLDPRT': (90, 150, 110)}.items():
        write(os.path.join(P, rel), 'part', hue=hue)
    asm('Filter unit/FU-200 Filter unit.SLDASM', ['Filter unit/FU-201 Tank.SLDPRT', 'Filter unit/FU-202 Lid.SLDPRT', 'LIB:Valves/DN50 ball valve.SLDPRT', 'LIB:Fasteners/M16 hex bolt.SLDPRT'], (90, 160, 120))

    # Conveyor: complete.
    for rel, hue in {'Conveyor/CV-301 Belt.SLDPRT': (60, 60, 60), 'Conveyor/CV-302 Roller.SLDPRT': (170, 170, 170), 'Conveyor/CV-303 Side frame.SLDPRT': (220, 160, 40)}.items():
        write(os.path.join(P, rel), 'part', hue=hue)
    asm('Conveyor/CV-300 Conveyor.SLDASM', ['Conveyor/CV-301 Belt.SLDPRT', 'Conveyor/CV-302 Roller.SLDPRT', 'Conveyor/CV-303 Side frame.SLDPRT', 'LIB:Motors/Gear motor 0.75 kW.SLDPRT', 'LIB:Fasteners/M12 nut.SLDPRT'], (220, 160, 40))

    # Drawings, for Pack and Go.
    write(os.path.join(P, 'Pump station/Drawings/DR-PS-100 Pump station.SLDDRW'), 'drawing', drawing_of=W + 'Pump station\\PS-100 Pump station.SLDASM')
    write(os.path.join(P, 'Pump station/Drawings/DR-PS-101 Base plate.SLDDRW'), 'drawing', drawing_of=W + 'Pump station\\Parts\\PS-101 Base plate.SLDPRT')
    write(os.path.join(P, 'Conveyor/DR-CV-300 Conveyor.SLDDRW'), 'drawing', drawing_of=W + 'Conveyor\\CV-300 Conveyor.SLDASM')


if __name__ == '__main__':
    main(sys.argv[1] if len(sys.argv) > 1 else 'demo')
