"""ZB Downloader v12.4 app icon: charcoal tile, coral arrow dropping into a cream tray."""
import sys
from PIL import Image, ImageDraw, ImageFilter, ImageChops

S = 1024


def vgrad(w, h, top, bottom):
    g = Image.new("RGB", (1, h))
    for y in range(h):
        t = y / (h - 1)
        g.putpixel((0, y), tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)))
    return g.resize((w, h))


def dgrad(w, h, c1, c2):
    g = Image.new("RGB", (w, h))
    px = g.load()
    for y in range(h):
        for x in range(0, w, 4):
            t = (x + y) / (w + h - 2)
            c = tuple(round(a + (b - a) * t) for a, b in zip(c1, c2))
            for k in range(4):
                if x + k < w:
                    px[x + k, y] = c
    return g


def soften(mask, r):
    """Round the corners of a hard-edged shape mask."""
    return mask.filter(ImageFilter.GaussianBlur(r)).point(lambda v: 255 if v > 127 else 0)


def render(detail=True):
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))

    # Tile
    tile = Image.new("L", (S, S), 0)
    ImageDraw.Draw(tile).rounded_rectangle((40, 40, 984, 984), radius=232, fill=255)
    border = vgrad(S, S, (92, 86, 78), (52, 49, 45))
    img.paste(border, (0, 0), tile)
    inner = Image.new("L", (S, S), 0)
    ImageDraw.Draw(inner).rounded_rectangle((52, 52, 972, 972), radius=220, fill=255)
    img.paste(vgrad(S, S, (50, 47, 43), (27, 25, 23)), (0, 0), inner)

    # Coral glow behind the arrow (subtle depth)
    if detail:
        glow = Image.new("L", (S, S), 0)
        ImageDraw.Draw(glow).ellipse((262, 300, 762, 800), fill=70)
        glow = glow.filter(ImageFilter.GaussianBlur(90))
        img.paste(Image.new("RGB", (S, S), (217, 119, 87)), (0, 0), ImageChops.multiply(glow, inner))

    # Tray (cream U)
    tray = Image.new("L", (S, S), 0)
    d = ImageDraw.Draw(tray)
    d.rounded_rectangle((232, 790, 792, 872), radius=41, fill=255)
    d.rounded_rectangle((232, 640, 314, 872), radius=41, fill=255)
    d.rounded_rectangle((710, 640, 792, 872), radius=41, fill=255)
    img.paste(vgrad(S, S, (250, 246, 238), (222, 214, 200)), (0, 0), tray)

    # Arrow
    arrow = Image.new("L", (S, S), 0)
    d = ImageDraw.Draw(arrow)
    d.rounded_rectangle((430, 170, 594, 520), radius=40, fill=255)
    d.polygon([(268, 470), (756, 470), (512, 742)], fill=255)
    arrow = soften(arrow, 16)
    # dark cut-out gap between arrow tip and tray reads better at small sizes
    gap = arrow.filter(ImageFilter.MaxFilter(41))
    img.paste((32, 30, 27, 255), (0, 0), ImageChops.multiply(gap, tray))
    img.paste(dgrad(S, S, (242, 156, 122), (196, 92, 62)), (0, 0), arrow)

    # Top highlight on the arrow
    if detail:
        hl = Image.new("L", (S, S), 0)
        ImageDraw.Draw(hl).rectangle((0, 0, S, 300), fill=60)
        hl = ImageChops.multiply(hl.filter(ImageFilter.GaussianBlur(60)), arrow)
        img.paste((255, 255, 255), (0, 0), hl)
    return img


def main(out_ico, out_png):
    big = render(True)
    small = render(False)
    sizes = [256, 128, 64, 48, 40, 32, 24, 20, 16]
    frames = []
    for s in sizes:
        src = big if s >= 48 else small
        im = src.resize((s, s), Image.LANCZOS)
        if s <= 32:  # crisp up small sizes
            im = im.filter(ImageFilter.UnsharpMask(radius=0.6, percent=60, threshold=0))
        frames.append(im)
    frames[0].save(out_ico, format="ICO", sizes=[(s, s) for s in sizes], append_images=frames[1:])
    big.resize((512, 512), Image.LANCZOS).save(out_png)
    # preview strip
    strip = Image.new("RGBA", (sum(sizes) + 20 * len(sizes), 276), (25, 24, 22, 255))
    x = 10
    for im in frames:
        strip.paste(im, (x, (276 - im.size[1]) // 2), im)
        x += im.size[0] + 20
    strip.save(out_png.replace(".png", "_sizes.png"))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
