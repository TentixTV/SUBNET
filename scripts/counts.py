# Draws res/counts.png: the red bubbles with a number that sit on the app icon in the taskbar.
import os
from PIL import Image, ImageDraw, ImageFont
here = os.path.dirname(os.path.abspath(__file__))
res = os.path.join(here, "../crates/subnet-native")
S, K = 32, 8
sheet = Image.new("RGBA", (S * 10, S * 10))
for n in range(1, 101):
    t = str(n) if n < 100 else "99+"
    im = Image.new("RGBA", (S * K, S * K))
    d = ImageDraw.Draw(im)
    d.ellipse((0, 0, S * K - 1, S * K - 1), fill=(242, 63, 67, 255))
    size = {1: 25, 2: 20, 3: 14}[len(t)] * K
    f = ImageFont.truetype("C:/Windows/Fonts/seguibl.ttf", size)
    d.text((S * K / 2, S * K / 2), t, font=f, fill="white", anchor="mm")
    i = n - 1
    sheet.paste(im.resize((S, S), Image.LANCZOS), (i % 10 * S, i // 10 * S))
sheet.save(os.path.join(res, "res/counts.png"), optimize=True)
