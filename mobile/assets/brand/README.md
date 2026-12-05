# Brand assets

## OD-1: logo

- **Decision:** Peek, a round monkey face peeking over the rim of a shopping basket. This is the default DESIGN.md recommends (`_bmad-output/planning-artifacts/ux-designs/ux-simian-2026-12-05/DESIGN.md`, "Logo (OD-1)"): it is the most legible of the three concepts at 24–60 px and doubles as the mascot head in empty states. The owner may still pick another concept; replacing `peek.svg` and `PeekPainter` is then the only change.
- **Source artwork:** `peek.svg` (viewBox `0 0 100 100`), taken from the Peek concept in `mockups/logo-concepts.html` next to DESIGN.md. It is original artwork made for Simian.
- **In the app:** `lib/core/ui/brand/simian_logo.dart` draws the same shapes with a `CustomPainter` (no SVG package) and labels it with the localised `logoLabel`. Keep the two in step when the artwork changes.
- **Assets made from it (story 13.1):** `store/assets/src/icon.svg` (Peek on banana) and `store/assets/src/feature-graphic.svg`, rendered by `store/assets/generate.py` into the iOS `AppIcon.appiconset` PNGs, the Android legacy `mipmap-*/ic_launcher.png`, `store/assets/ios-icon-1024.png`, `store/assets/play-icon-512.png` and `store/assets/feature-graphic-1024x500.png`; the Android adaptive icon (`res/mipmap-anydpi-v26/ic_launcher.xml`, `res/drawable/ic_launcher_foreground.xml`, `res/values/ic_launcher_background.xml`) and notification icon (`res/drawable/ic_stat_simian.xml`) repeat the shapes as vector drawables. See `store/README.md`.
- **Owner task:** a trademark check of the name "Simian" and the mark before launch (spec §20).
