"""Generate original vector identity artwork for the game."""
import math
import random
from pathlib import Path

root = Path(__file__).resolve().parents[1] / "assets" / "branding"
root.mkdir(parents=True, exist_ok=True)
rng = random.Random(781)


def branch(x, y, angle, length, depth, color, width):
    if depth <= 0 or length < 3:
        return ""
    bend = angle + rng.uniform(-.24, .24)
    ex = x + math.cos(bend) * length
    ey = y + math.sin(bend) * length
    mx = x + math.cos(angle) * length * .55
    my = y + math.sin(angle) * length * .55
    line = f'<path d="M{x:.1f} {y:.1f} Q{mx:.1f} {my:.1f} {ex:.1f} {ey:.1f}" stroke="{color}" stroke-width="{width:.2f}" fill="none" stroke-linecap="round"/>'
    return line + branch(ex, ey, bend+rng.uniform(-.24,.24), length*.79, depth-1, color, width*.76) + (
        branch(ex, ey, bend+rng.choice((-1,1))*rng.uniform(.55,1.05), length*.64, depth-1, color, width*.62) if depth > 2 else "")


def svg(w, h, body):
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{body}</svg>'


icon = '<rect width="256" height="256" rx="44" fill="#0a1918"/>'
for angle in [i*math.pi/4 for i in range(8)]:
    icon += branch(128,128,angle,39,5,"#35c9b3" if angle>3 else "#e8a14d",5)
(root / "icon.svg").write_text(svg(256,256,icon))

cover = '<rect width="1200" height="900" fill="#091413"/>'
for _ in range(1400):
    x,y=rng.uniform(0,1200),rng.uniform(220,900)
    cover += f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{rng.uniform(.3,1.4):.1f}" fill="#35655a" opacity=".48"/>'
for x in (120, 360, 610, 850, 1080):
    cover += branch(x,305,math.pi/2,rng.uniform(90,125),9,"#d69446",8)
for x,y in ((110,710),(340,620),(570,740),(810,605),(1060,720)):
    for angle in [i*math.pi/3 for i in range(6)]:
        cover += branch(x,y,angle,52,6,"#2ba995",3)
cover += '<path d="M70 238H1130" stroke="#39564f" stroke-width="2"/>'
cover += '<text x="70" y="72" fill="#55c9b6" font-family="sans-serif" font-size="20" letter-spacing="5">ECOLOGICAL OBSERVATORY</text>'
cover += '<text x="66" y="165" fill="#e0e9e1" font-family="sans-serif" font-size="82" font-weight="bold">Mycelium Treaty</text>'
cover += '<text x="70" y="210" fill="#a7b8ae" font-family="sans-serif" font-size="22">An underground ecosystem strategy simulation</text>'
(root / "cover.svg").write_text(svg(1200,900,cover))
