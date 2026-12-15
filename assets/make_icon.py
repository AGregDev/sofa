"""Draws Sofa's icon (amber field: a graphite couch on an amber tile) with Pillow:

    python assets/make_icon.py

Writes assets/icon.png (512 px) and assets/icon.ico (16 to 256 px). Every size is drawn
from the shapes below at 8x and scaled down, so small sizes stay sharp instead of being
shrunk from the 512 px image.
"""
import os
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
AMBER = (240, 162, 75, 255)      # theme().accent in Graphite, 0xf0a24b
GRAPHITE = (31, 29, 26, 255)     # the couch
BACK = (74, 48, 24, 255)         # its back, a shade of the couch
SS = 8                           # supersampling
K = 1.15                         # the couch's scale in the tile
DY = -24                         # and its lift, so it sits optically centred


def draw(size):
    s = size * SS / 512          # shapes are laid out on a 512 grid
    im = Image.new("RGBA", (size * SS, size * SS), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)

    def at(v, k=K):              # the couch is drawn K times larger, about the centre
        return ((v - 256) * k + 256) * s

    def box(x0, y0, x1, y1, r, fill):
        d.rounded_rectangle((at(x0), at(y0 + DY), at(x1), at(y1 + DY)), radius=r * K * s, fill=fill)

    def disc(cx, cy, r, fill):
        d.ellipse((at(cx - r), at(cy - r + DY), at(cx + r), at(cy + r + DY)), fill=fill)

    d.rounded_rectangle((0, 0, 512 * s, 512 * s), radius=120 * s, fill=AMBER)
    box(190, 196, 322, 288, 30, BACK)                 # back
    for cx in (136, 376):                             # arms
        disc(cx, 270, 40, GRAPHITE)
        box(cx - 40, 270, cx + 40, 336, 0, GRAPHITE)
    box(96, 300, 416, 372, 36, GRAPHITE)              # seat
    return im.resize((size, size), Image.LANCZOS)


if __name__ == "__main__":
    draw(512).save(os.path.join(HERE, "icon.png"))
    sizes = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]
    big = draw(256)
    big.save(os.path.join(HERE, "icon.ico"), sizes=[(n, n) for n in sizes],
             append_images=[draw(n) for n in sizes if n != 256])
    print("icon.png, icon.ico written")
