# Mascot artwork

- **What:** the Peek monkey (OD-1, `assets/brand/`) drawn full body in a flat style, one pose per empty state (DESIGN.md › Brand & Style): `basket.svg` (holding an empty basket), `parcel.svg` (waving from a parcel), `binoculars.svg` (looking through binoculars, search) and `map-pin.svg` (holding a map pin, addresses). The design gives no pose for the empty wishlist or no orders; they reuse the basket and parcel poses.
- **Source:** original artwork made for Simian (story 3-7), viewBox `0 0 100 100`, colours from `PeekPainter` plus cardboard `#C89B63`.
- **In the app:** these files are not bundled. `lib/core/ui/states/mascot.dart` (`MascotPainter`) draws the same shapes in the same order with a `CustomPainter` (no SVG package), and `Mascot` labels each pose with a localised string. Keep the SVGs and the painter in step when the artwork changes.
