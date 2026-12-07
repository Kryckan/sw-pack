# Draws the SW Pack icon: a blue tile with a white box (an assembly) and a zipper.
# Original artwork made for this project, released with it under MIT.
from PIL import Image, ImageDraw
S = 1024
img = Image.new('RGBA', (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(img)
m = 64
d.rectangle([m, m, S - m, S - m], fill=(15, 98, 254, 255))
w = (255, 255, 255, 255)
# isometric box
cx, top, r, h = S // 2, 250, 260, 300
t = [(cx, top), (cx + r, top + r // 2), (cx, top + r), (cx - r, top + r // 2)]
lw = 34
d.line(t + [t[0]], fill=w, width=lw, joint='curve')
d.line([t[3], (t[3][0], t[3][1] + h), (cx, t[2][1] + h), (t[1][0], t[1][1] + h), t[1]], fill=w, width=lw, joint='curve')
d.line([t[2], (cx, t[2][1] + h)], fill=w, width=lw)
# zipper down the front-left face
for i in range(6):
    y = t[2][1] + 30 + i * 46
    x0 = cx - 120 + (i % 2) * 24
    d.rectangle([x0, y, x0 + 56, y + 22], fill=w)
for s in (1024, 512, 256, 128, 64, 32, 16):
    img.resize((s, s), Image.LANCZOS).save(f'/home/user/swpack/packaging/icons/icon-{s}.png')
img.resize((256, 256), Image.LANCZOS).save('/home/user/swpack/packaging/icons/sw-pack.ico', sizes=[(16,16),(32,32),(48,48),(64,64),(128,128),(256,256)])
