"""Copy Uno Chefs' images into assets/images at app size.

Run: python3 tools/convert_assets.py <path to uno.chefs checkout>
Needs ImageMagick (`convert`) and the cairosvg Python package.
Photos become JPEG and are shrunk; SVGs are rasterised to PNG at about 2x their drawn size.
"""
import os, subprocess, sys
import cairosvg

src = os.path.join(sys.argv[1], "Chefs", "Assets")
out = os.path.join(os.path.dirname(__file__), "..", "assets", "images")

def photo(rel, dst, width, fmt="jpg", quality=82):
    path = os.path.join(out, dst)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    args = ["convert", os.path.join(src, rel), "-resize", f"{width}x{width}>" if fmt == "png" else f"{width}x>", "-strip"]
    if fmt == "jpg":
        args += ["-background", "white", "-flatten", "-quality", str(quality), "-interlace", "none"]
    subprocess.run(args + [path], check=True)

def svg(rel, dst, scale):
    path = os.path.join(out, dst)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    cairosvg.svg2png(url=os.path.join(src, rel), write_to=path, scale=scale)

for f in sorted(os.listdir(os.path.join(src, "Recipes"))):
    photo(f"Recipes/{f}", f"recipes/{f[:-4]}.jpg", 720)
for f in sorted(os.listdir(os.path.join(src, "Profiles"))):
    photo(f"Profiles/{f}", f"profiles/{f[:-4]}.jpg", 200)
for f in sorted(os.listdir(os.path.join(src, "Categories"))):
    photo(f"Categories/{f}", f"categories/{f}", 60, fmt="png")
for f in sorted(os.listdir(os.path.join(src, "Welcome"))):
    if f.endswith(".png"):
        photo(f"Welcome/{f}", f"welcome/{f[:-4]}.jpg", 780)
for f in sorted(os.listdir(os.path.join(src, "Welcome", "Wide"))):
    photo(f"Welcome/Wide/{f}", f"welcome/wide_{f[:-4]}.jpg", 1000)

# Logos: ~1200 px wide originals, shown about 160 px wide.
svg("Icons/chefslogo.svg", "chefslogo.png", 0.4)
svg("Icons/chefslogo_dark.svg", "chefslogo_dark.png", 0.4)
for v in ("light", "dark"):
    svg(f"Images/chefsappsignature_{v}.svg", f"chefsappsignature_{v}.png", 0.4)
    for name in ("empty_box", "empty_notification", "empty_recipe", "success"):
        svg(f"Images/{name}_{v}.svg", f"{name}_{v}.png", 3)
svg("Maps/location_pin.svg", "location_pin.png", 2)
svg("Maps/location_circle.svg", "location_circle.png", 2)
