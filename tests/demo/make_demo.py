"""Writes a small, made-up set of SolidWorks-like files for trying SW Pack.

The files are not real SolidWorks documents: they only hold what SW Pack reads
(the component list with sizes and positions, simple 3D shapes in the stored
graphics, and a preview picture), in the same section layout. All names,
paths, shapes and pictures are invented for this project.

    python3 make_demo.py <output folder>

Creates "<output>/Projects" and "<output>/Shared library" (use both as search
folders). One assembly misses a part on purpose, to show how that is reported.
"""
import io
import math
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


def render(faces, hue, w=640, h=480):
    """Shaded isometric picture of the shapes, like SolidWorks saves."""
    ca, sa = math.cos(math.pi / 4), math.sin(math.pi / 4)
    cb, sb = math.cos(math.radians(35.264)), math.sin(math.radians(35.264))

    def view(p):
        x = p[0] * ca + p[2] * sa
        z = -p[0] * sa + p[2] * ca
        return (x, p[1] * cb - z * sb, p[1] * sb + z * cb)

    tris = []
    for strips, pts, nrm in faces:
        k = 0
        for n in strips:
            for i in range(n - 2):
                a, b, c = k + i, k + i + 1, k + i + 2
                tris.append(([view(pts[a]), view(pts[b]), view(pts[c])], view(nrm[a])))
            k += n
    xs = [p[0] for t, _ in tris for p in t]
    ys = [p[1] for t, _ in tris for p in t]
    sc = 0.85 * min(w / (max(xs) - min(xs)), h / (max(ys) - min(ys)))
    cx, cy = (max(xs) + min(xs)) / 2, (max(ys) + min(ys)) / 2
    img = Image.new('RGB', (w, h), (255, 255, 255))
    d = ImageDraw.Draw(img)
    light = (-0.35, 0.75, 0.55)
    ln = math.sqrt(sum(v * v for v in light))
    for t, n in sorted(tris, key=lambda tn: sum(p[2] for p in tn[0])):
        nl = math.sqrt(sum(v * v for v in n)) or 1
        f = 0.45 + 0.55 * abs(sum(n[i] * light[i] for i in range(3)) / nl / ln)
        col = tuple(int(c * f) for c in hue)
        d.polygon([((p[0] - cx) * sc + w / 2, h / 2 - (p[1] - cy) * sc) for p in t], fill=col)
    b = io.BytesIO()
    img.save(b, 'PNG')
    return b.getvalue()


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


# ---- simple 3D shapes, in metres, stored like SolidWorks stores part graphics

def box(sx, sy, sz, at=(0, 0, 0)):
    x0, y0, z0 = at[0] - sx / 2, at[1], at[2] - sz / 2
    x1, y1, z1 = x0 + sx, y0 + sy, z0 + sz
    quads = [((x0, y0, z0), (x1, y0, z0), (x0, y0, z1), (x1, y0, z1), (0, -1, 0)),
             ((x0, y1, z0), (x0, y1, z1), (x1, y1, z0), (x1, y1, z1), (0, 1, 0)),
             ((x0, y0, z0), (x0, y1, z0), (x1, y0, z0), (x1, y1, z0), (0, 0, -1)),
             ((x0, y0, z1), (x1, y0, z1), (x0, y1, z1), (x1, y1, z1), (0, 0, 1)),
             ((x0, y0, z0), (x0, y0, z1), (x0, y1, z0), (x0, y1, z1), (-1, 0, 0)),
             ((x1, y0, z0), (x1, y1, z0), (x1, y0, z1), (x1, y1, z1), (1, 0, 0))]
    return [([4], list(q[:4]), [q[4]] * 4) for q in quads]


def cyl(r, h, at=(0, 0, 0), n=32):
    """Upright cylinder (along Y) standing on `at`."""
    cx, cy, cz = at
    side, sn, top, bot = [], [], [], []
    for i in range(n + 1):
        a = 2 * math.pi * i / n
        x, z = math.cos(a), math.sin(a)
        side += [(cx + r * x, cy, cz + r * z), (cx + r * x, cy + h, cz + r * z)]
        sn += [(x, 0, z), (x, 0, z)]
    for i in range(n // 2 + 1):
        for k in ((i, n - i) if 0 < i < n // 2 else (i,)):
            a = 2 * math.pi * k / n
            top.append((cx + r * math.cos(a), cy + h, cz + r * math.sin(a)))
            bot.append((cx + r * math.cos(a), cy, cz + r * math.sin(a)))
    return [([len(side)], side, sn), ([len(top)], top, [(0, 1, 0)] * len(top)), ([len(bot)], bot, [(0, -1, 0)] * len(bot))]


def faces_bytes(faces):
    out = b''
    for strips, pts, nrm in faces:
        out += struct.pack('<4I', 4, 8, 2, len(strips)) + struct.pack('<%dI' % len(strips), *strips)
        for arr in (pts, nrm):
            out += struct.pack('<4I', 12, 100, 2, len(arr)) + b''.join(struct.pack('<3f', *p) for p in arr)
    return out


def bbox(faces):
    pts = [p for _, ps, _ in faces for p in ps]
    return [min(p[i] for p in pts) for i in range(3)] + [max(p[i] for p in pts) for i in range(3)]


SHAPES = {}   # saved path -> faces (parts)
KIDS = {}     # saved path -> [(child saved path, (x, y, z))] (assemblies)


def shape_of(path):
    """The shapes of a part, or of an assembly put together from its parts."""
    if path in SHAPES:
        return SHAPES[path]
    out = []
    for c, (x, y, z) in KIDS.get(path, []):
        for s, ps, ns in shape_of(c):
            out.append((s, [(p[0] + x, p[1] + y, p[2] + z) for p in ps], ns))
    return out


def tree_xml(me, kids):
    """The component tree with sizes and positions, as SolidWorks writes it."""
    files, models, ids = [], [], {}

    def fid(path):
        if path not in ids:
            ids[path] = 3 * (len(ids) + 1)
            kind = 'ASSEMBLY' if path.lower().endswith('.sldasm') else 'PART'
            files.append('<swFile id="%d" swDocType="%s" swPath="%s"/>' % (ids[path], kind, path))
        return ids[path]

    def faces_of(path):
        if path in SHAPES:
            return SHAPES[path]
        out = []
        for c, (x, y, z) in KIDS.get(path, []):
            for s, ps, ns in faces_of(c):
                out.append((s, [(p[0] + x, p[1] + y, p[2] + z) for p in ps], ns))
        return out

    def refs(kids):
        return ''.join('<swReference swModelRef="%d" swSuppressed="NO" swTransform="1 0 0 0 0 1 0 0 0 0 1 0 %g %g %g 1"/>' % (fid(c) + 1, x, y, z) for c, (x, y, z) in kids)

    fid(me)
    done = set()

    def model(path):
        if path in done:
            return
        done.add(path)
        for c, _ in KIDS.get(path, []):
            model(c)
        f = faces_of(path)
        bb = ' swBoundingBox="%s"' % ' '.join('%g' % v for v in bbox(f)) if f else ''
        name = path.rsplit('\\', 1)[-1].rsplit('.', 1)[0]
        models.append('<swModel id="%d" swName="%s" swConfigurationName="Default" swFileRef="%d"%s>%s</swModel>' % (fid(path) + 1, name, fid(path), bb, refs(KIDS.get(path, []))))

    for c, _ in kids:
        model(c)
    return ('<?xml version="1.0"?><swSolidWorks><swHeader>' + ''.join(files) + '</swHeader><swModelList>' + ''.join(models)
            + '</swModelList>' + refs(kids) + '</swSolidWorks>')


def display_lists(kids):
    """Graphics of every part used, each after a UTF-16 record with its path."""
    out, seen = b'DL', set()

    def walk(path):
        if path in seen:
            return
        seen.add(path)
        if path in SHAPES:
            nonlocal out
            out += b'\x01' + path.encode('utf-16-le') + bytes(9) + faces_bytes(SHAPES[path])
        for c, _ in KIDS.get(path, []):
            walk(c)

    for c, _ in kids:
        walk(c)
    return out


def write(path, kind, refs=(), hue=(150, 170, 200), drawing_of=None, me=None):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    out = b'DEMO'
    if refs:
        out += section('swXmlContents/COMPINSTANCETREE', tree_xml(me, refs).encode())
        out += section('Contents/DisplayLists', display_lists(refs))
    if drawing_of:
        # Drawings keep the model path as UTF-16 text, which SW Pack scans for.
        out += section('Header2', drawing_of.encode('utf-16-le'), compress=False)
    if kind != 'drawing':
        f = shape_of(me) if me else []
        out += section('PreviewPNG', render(f, hue) if f else preview(kind, hue), compress=False)
    with open(path, 'wb') as f:
        f.write(out)


def main(root):
    P = os.path.join(root, 'Projects')
    L = os.path.join(root, 'Shared library')
    W = 'C:\\CAD\\Projects\\'
    WL = 'C:\\CAD\\Shared library\\'

    def saved(p):
        return (WL + p[4:].replace('/', '\\')) if p.startswith('LIB:') else (W + p.replace('/', '\\'))

    def hexbolt(d, l):
        return cyl(d / 2, l, n=16) + cyl(d * 0.9, d * 0.65, (0, l, 0), n=6)

    shapes = {
        'LIB:Fasteners/M12 hex bolt.SLDPRT': hexbolt(0.012, 0.06),
        'LIB:Fasteners/M16 hex bolt.SLDPRT': hexbolt(0.016, 0.08),
        'LIB:Fasteners/M12 nut.SLDPRT': cyl(0.0105, 0.01, n=6),
        'LIB:Valves/DN50 ball valve.SLDPRT': cyl(0.03, 0.18) + box(0.09, 0.09, 0.09, (0, 0.045, 0)) + box(0.012, 0.12, 0.012, (0, 0.09, 0)),
        'LIB:Motors/Gear motor 0.75 kW.SLDPRT': box(0.2, 0.16, 0.16) + cyl(0.07, 0.25, (0, 0.16, 0)) + box(0.08, 0.06, 0.08, (0.09, 0.2, 0)),
        'LIB:Pumps/Dosing pump DP-40.SLDPRT': box(0.32, 0.04, 0.26) + cyl(0.09, 0.28, (-0.05, 0.04, 0)) + box(0.12, 0.16, 0.14, (0.1, 0.04, 0)),
        'Pump station/Parts/PS-101 Base plate.SLDPRT': box(1.2, 0.02, 0.8),
        'Pump station/Parts/PS-102 Pump housing.SLDPRT': cyl(0.16, 0.35) + box(0.4, 0.05, 0.3),
        'Pump station/Frame/PS-111 Beam.SLDPRT': box(1.2, 0.08, 0.08),
        'Pump station/Frame/PS-112 Leg.SLDPRT': box(0.08, 0.6, 0.08),
        'Filter unit/FU-201 Tank.SLDPRT': cyl(0.35, 1.1, n=48),
        'Filter unit/FU-202 Lid.SLDPRT': cyl(0.37, 0.03, n=48),
        'Conveyor/CV-301 Belt.SLDPRT': box(2.4, 0.01, 0.5),
        'Conveyor/CV-302 Roller.SLDPRT': box(0.06, 0.06, 0.52),
        'Conveyor/CV-303 Side frame.SLDPRT': box(2.5, 0.15, 0.01),
    }
    for k, v in shapes.items():
        SHAPES[saved(k)] = v
    lib = {
        'Fasteners/M12 hex bolt.SLDPRT': (160, 160, 160),
        'Fasteners/M12 nut.SLDPRT': (150, 150, 150),
        'Valves/DN50 ball valve.SLDPRT': (200, 60, 60),
        'Motors/Gear motor 0.75 kW.SLDPRT': (60, 120, 200),
    }
    for rel, hue in lib.items():
        write(os.path.join(L, rel), 'part', hue=hue, me=saved('LIB:' + rel))

    def asm(rel, parts, hue):
        kids = [(saved(p), pos) for p, pos in parts]
        KIDS[saved(rel)] = kids
        write(os.path.join(P, rel), 'asm', kids, hue, me=saved(rel))

    # Pump station: a sub-assembly, own parts and library parts.
    for rel, hue in {
        'Pump station/Parts/PS-101 Base plate.SLDPRT': (120, 140, 160),
        'Pump station/Parts/PS-102 Pump housing.SLDPRT': (60, 110, 190),
        'Pump station/Frame/PS-111 Beam.SLDPRT': (130, 130, 130),
        'Pump station/Frame/PS-112 Leg.SLDPRT': (130, 130, 130),
    }.items():
        write(os.path.join(P, rel), 'part', hue=hue, me=saved(rel))
    asm('Pump station/Frame/PS-110 Frame.SLDASM', [
        ('Pump station/Frame/PS-111 Beam.SLDPRT', (0, 0.6, -0.36)), ('Pump station/Frame/PS-111 Beam.SLDPRT', (0, 0.6, 0.36)),
        ('Pump station/Frame/PS-112 Leg.SLDPRT', (-0.56, 0, -0.36)), ('Pump station/Frame/PS-112 Leg.SLDPRT', (0.56, 0, -0.36)),
        ('Pump station/Frame/PS-112 Leg.SLDPRT', (-0.56, 0, 0.36)), ('Pump station/Frame/PS-112 Leg.SLDPRT', (0.56, 0, 0.36)),
        ('LIB:Fasteners/M12 hex bolt.SLDPRT', (-0.56, 0.62, -0.36)), ('LIB:Fasteners/M12 hex bolt.SLDPRT', (0.56, 0.62, 0.36))], (130, 140, 150))
    asm('Pump station/PS-100 Pump station.SLDASM', [
        ('Pump station/Frame/PS-110 Frame.SLDASM', (0, 0, 0)), ('Pump station/Parts/PS-101 Base plate.SLDPRT', (0, 0.68, 0)),
        ('Pump station/Parts/PS-102 Pump housing.SLDPRT', (-0.25, 0.7, 0)), ('LIB:Valves/DN50 ball valve.SLDPRT', (0.1, 0.7, 0.2)),
        ('LIB:Motors/Gear motor 0.75 kW.SLDPRT', (0.35, 0.7, -0.1))], (70, 120, 200))

    # Filter unit: two library files are missing on purpose, a pump and a bolt.
    for rel, hue in {'Filter unit/FU-201 Tank.SLDPRT': (90, 160, 120), 'Filter unit/FU-202 Lid.SLDPRT': (90, 150, 110)}.items():
        write(os.path.join(P, rel), 'part', hue=hue, me=saved(rel))
    asm('Filter unit/FU-200 Filter unit.SLDASM', [
        ('Filter unit/FU-201 Tank.SLDPRT', (0, 0, 0)), ('Filter unit/FU-202 Lid.SLDPRT', (0, 1.1, 0)),
        ('LIB:Valves/DN50 ball valve.SLDPRT', (0.4, 0.1, 0)), ('LIB:Pumps/Dosing pump DP-40.SLDPRT', (0.7, 0, 0.2)),
        ('LIB:Fasteners/M16 hex bolt.SLDPRT', (0.3, 1.13, 0)), ('LIB:Fasteners/M16 hex bolt.SLDPRT', (-0.3, 1.13, 0)),
        ('LIB:Fasteners/M16 hex bolt.SLDPRT', (0, 1.13, 0.3)), ('LIB:Fasteners/M16 hex bolt.SLDPRT', (0, 1.13, -0.3))], (90, 160, 120))

    # Conveyor: complete.
    for rel, hue in {'Conveyor/CV-301 Belt.SLDPRT': (60, 60, 60), 'Conveyor/CV-302 Roller.SLDPRT': (170, 170, 170), 'Conveyor/CV-303 Side frame.SLDPRT': (220, 160, 40)}.items():
        write(os.path.join(P, rel), 'part', hue=hue, me=saved(rel))
    asm('Conveyor/CV-300 Conveyor.SLDASM', [
        ('Conveyor/CV-301 Belt.SLDPRT', (0, 0.4, 0)), ('Conveyor/CV-302 Roller.SLDPRT', (-1.2, 0.37, 0)), ('Conveyor/CV-302 Roller.SLDPRT', (1.2, 0.37, 0)),
        ('Conveyor/CV-303 Side frame.SLDPRT', (0, 0.3, -0.27)), ('Conveyor/CV-303 Side frame.SLDPRT', (0, 0.3, 0.27)),
        ('LIB:Motors/Gear motor 0.75 kW.SLDPRT', (1.3, 0.2, 0.4)), ('LIB:Fasteners/M12 nut.SLDPRT', (1.3, 0.45, -0.3))], (220, 160, 40))

    # Drawings, for Pack and Go.
    write(os.path.join(P, 'Pump station/Drawings/DR-PS-100 Pump station.SLDDRW'), 'drawing', drawing_of=W + 'Pump station\\PS-100 Pump station.SLDASM')
    write(os.path.join(P, 'Pump station/Drawings/DR-PS-101 Base plate.SLDDRW'), 'drawing', drawing_of=W + 'Pump station\\Parts\\PS-101 Base plate.SLDPRT')
    write(os.path.join(P, 'Conveyor/DR-CV-300 Conveyor.SLDDRW'), 'drawing', drawing_of=W + 'Conveyor\\CV-300 Conveyor.SLDASM')


if __name__ == '__main__':
    main(sys.argv[1] if len(sys.argv) > 1 else 'demo')
