#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, deterministic): diving board arc."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
A = (52, 211, 153); BG = (4, 21, 14); CARD = (10, 42, 28); TXT = (236, 253, 245); MUT = (159, 216, 191)
TITLE = 'Diving Score Calculator'; SUB = 'Middle three, times difficulty.'; N = "1755"
def font(s, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, s) if os.path.exists(p) else ImageFont.load_default()
def frame(t=1.0):
    W, H = 1200, 750; im = Image.new("RGB", (W, H), BG); d = ImageDraw.Draw(im, "RGBA")
    for i in range(28):
        d.ellipse([W-420+i*6, -260+i*4, W+80-i*2, 240-i*2], fill=A+(7,))
    d.rounded_rectangle([48, 44, W-48, H-44], 32, fill=CARD+(235,), outline=A+(120,), width=2)
    d.text((88, 80), f"ARA {N}", font=font(26, True), fill=A)
    d.text((88, 118), TITLE, font=font(44, True), fill=TXT)
    d.text((88, 182), SUB, font=font(25), fill=MUT)
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = W-330+i*78; d.rounded_rectangle([x, 78, x+62, 118], 20, fill=A+(255,) if i == 0 else CARD+(255,))
        d.text((x+16, 87), lab, font=font(20, True), fill=(5, 46, 31) if i == 0 else TXT)
    d.rounded_rectangle([120,340,520,362], 11, fill=A+(255,))
    d.rectangle([180,362,214,560], fill=MUT+(200,))
    d.arc([480,330,900,640], start=270, end=30, fill=TXT+(255,), width=6)
    for i in range(7):
        x=150+i*135; h=int((120+18*((i*37)%5))*t)
        d.rounded_rectangle([x,575-h,x+84,575], 12, fill=A+(90+int(20*i),), outline=A+(255,), width=2)
    d.text((820,330), "75.0", font=font(60,True), fill=A)
    for i, (lab, val) in enumerate([('Dive total', '75.0'), ('Kept sum', '25.0'), ('DD', '3.0')]):
        x = 88+i*348; d.rounded_rectangle([x, 612, x+316, 690], 20, fill=BG, outline=A+(110,))
        d.text((x+22, 626), lab, font=font(19), fill=MUT); d.text((x+22, 650), val, font=font(32, True), fill=TXT)
    return im
if __name__ == "__main__":
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(0.15+0.85*i/11) for i in range(12)] + [frame(1.0)]*4
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
