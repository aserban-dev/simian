"""Checks the store and launcher assets (story 13.1, AC-4, T-1).

PNG headers are read with `struct`; Android resources with ElementTree.
Standard library only, no network (T-3). Regenerate the PNGs with
`python3 store/assets/generate.py` (needs rsvg-convert).
"""

import json
import re
import struct
import tempfile
import unittest
import xml.etree.ElementTree as ET
import zlib
from pathlib import Path

STORE = Path(__file__).resolve().parent.parent
REPO = STORE.parent
ASSETS = STORE / "assets"
APPICONSET = REPO / "mobile/ios/Runner/Assets.xcassets/AppIcon.appiconset"
RES = REPO / "mobile/android/app/src/main/res"
ANDROID = "{http://schemas.android.com/apk/res/android}"
LEGACY = {"mipmap-mdpi": 48, "mipmap-hdpi": 72, "mipmap-xhdpi": 96, "mipmap-xxhdpi": 144, "mipmap-xxxhdpi": 192}
BANANA = "#F5C43A"
WHITE = {"#FFF", "#FFFFFF", "#FFFFFFFF", "@android:color/white"}
ALPHA_COLOUR_TYPES = {4: "greyscale+alpha", 6: "RGBA"}


def png_info(data):
    """(width, height, colour type, has tRNS) from a PNG's bytes."""
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG")
    width, height, _depth, colour = struct.unpack(">IIBB", data[16:26])
    has_trns = False
    pos = 8
    while pos < len(data):
        (length,) = struct.unpack(">I", data[pos : pos + 4])
        if data[pos + 4 : pos + 8] == b"tRNS":
            has_trns = True
        pos += 12 + length
    return width, height, colour, has_trns


def png_problems(path, width, height):
    """Problems with a PNG that must be width x height without alpha."""
    if not path.is_file():
        return [f"{path.name}: missing"]
    w, h, colour, trns = png_info(path.read_bytes())
    problems = []
    if (w, h) != (width, height):
        problems.append(f"{path.name}: {w}x{h}, expected {width}x{height}")
    if colour in ALPHA_COLOUR_TYPES or trns:
        problems.append(f"{path.name}: has alpha ({ALPHA_COLOUR_TYPES.get(colour, 'tRNS')})")
    return problems


def make_png(width, height, colour):
    """A minimal valid PNG with the given colour type (for the matrix tests)."""
    channels = {2: 3, 6: 4}[colour]

    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    raw = b"".join(b"\x00" + b"\x00" * width * channels for _ in range(height))
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, colour, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw))
        + chunk(b"IEND", b"")
    )


def appicon_entries():
    contents = json.loads((APPICONSET / "Contents.json").read_text())
    for image in contents["images"]:
        points = float(image["size"].split("x")[0])
        yield image["filename"], round(points * int(image["scale"].rstrip("x")))


class IconAndGraphicPngs(unittest.TestCase):
    def test_ac4_ios_1024_icon(self):
        self.assertEqual(png_problems(ASSETS / "ios-icon-1024.png", 1024, 1024), [])
        self.assertEqual(png_problems(APPICONSET / "Icon-App-1024x1024@1x.png", 1024, 1024), [])

    def test_ac4_every_appicon_entry_at_its_size(self):
        entries = list(appicon_entries())
        self.assertEqual(len(entries), 19)
        for filename, px in entries:
            with self.subTest(filename=filename):
                self.assertEqual(png_problems(APPICONSET / filename, px, px), [])

    def test_ac4_android_legacy_icons(self):
        for folder, px in LEGACY.items():
            with self.subTest(folder=folder):
                self.assertEqual(png_problems(RES / folder / "ic_launcher.png", px, px), [])

    def test_ac4_play_icon_and_feature_graphic(self):
        self.assertEqual(png_problems(ASSETS / "play-icon-512.png", 512, 512), [])
        self.assertEqual(png_problems(ASSETS / "feature-graphic-1024x500.png", 1024, 500), [])

    def test_ac4_alpha_icon_fails(self):
        self.assertEqual(png_info(make_png(4, 4, 6)), (4, 4, 6, False))
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "icon.png"
            path.write_bytes(make_png(1024, 1024, 6))
            self.assertEqual(png_problems(path, 1024, 1024), ["icon.png: has alpha (RGBA)"])
            path.write_bytes(make_png(1024, 1000, 2))
            self.assertEqual(png_problems(path, 1024, 1024), ["icon.png: 1024x1000, expected 1024x1024"])


class SvgSources(unittest.TestCase):
    def test_ac4_sources_have_no_text_and_use_brand_colours(self):
        for name in ("icon.svg", "feature-graphic.svg"):
            with self.subTest(name=name):
                source = (ASSETS / "src" / name).read_text()
                root = ET.fromstring(source)
                tags = {el.tag.split("}")[-1] for el in root.iter()}
                self.assertNotIn("text", tags)
                self.assertNotIn("image", tags)
                self.assertIn("#1D6B50", source)
        self.assertIn(BANANA, (ASSETS / "src" / "icon.svg").read_text())
        self.assertIn("#FFF8EE", (ASSETS / "src" / "feature-graphic.svg").read_text())


class AndroidVectors(unittest.TestCase):
    def test_ac4_adaptive_icon_names_foreground_and_background(self):
        root = ET.parse(RES / "mipmap-anydpi-v26" / "ic_launcher.xml").getroot()
        self.assertEqual(root.tag, "adaptive-icon")
        layers = {child.tag: child.get(ANDROID + "drawable") for child in root}
        self.assertEqual(layers["background"], "@color/ic_launcher_background")
        self.assertEqual(layers["foreground"], "@drawable/ic_launcher_foreground")
        self.assertTrue((RES / "drawable" / "ic_launcher_foreground.xml").is_file())
        colours = ET.parse(RES / "values" / "ic_launcher_background.xml").getroot()
        values = {c.get("name"): c.text.strip() for c in colours.iter("color")}
        self.assertEqual(values["ic_launcher_background"].upper(), BANANA)

    def test_ac4_foreground_inside_safe_zone(self):
        root = ET.parse(RES / "drawable" / "ic_launcher_foreground.xml").getroot()
        self.assertEqual(root.get(ANDROID + "viewportWidth"), "108")
        group = root.find("group")
        scale = float(group.get(ANDROID + "scaleX"))
        tx, ty = float(group.get(ANDROID + "translateX")), float(group.get(ANDROID + "translateY"))
        # Farthest corners of the Peek shapes in peek.svg coordinates: basket
        # corners, the outer edge of the ears and the top of the head.
        points = [(14, 58), (86, 58), (22, 86), (78, 86), (50, 22)]
        for x, y in points:
            dist = ((x * scale + tx - 54) ** 2 + (y * scale + ty - 54) ** 2) ** 0.5
            self.assertLessEqual(dist, 33, (x, y))
        for cx in (30, 70):  # ears, radius 11
            dist = ((cx * scale + tx - 54) ** 2 + (40 * scale + ty - 54) ** 2) ** 0.5 + 11 * scale
            self.assertLessEqual(dist, 33, cx)

    def test_ac4_notification_icon_single_colour_white(self):
        root = ET.parse(RES / "drawable" / "ic_stat_simian.xml").getroot()
        self.assertEqual(root.tag, "vector")
        colours = set()
        for el in root.iter():
            for attr in ("fillColor", "strokeColor"):
                value = el.get(ANDROID + attr)
                if value is not None:
                    colours.add(value.upper())
        self.assertTrue(colours)
        self.assertTrue(colours <= {c.upper() for c in WHITE}, colours)
        self.assertIsNone(re.search(r"gradient", (RES / "drawable" / "ic_stat_simian.xml").read_text()))


if __name__ == "__main__":
    unittest.main()
