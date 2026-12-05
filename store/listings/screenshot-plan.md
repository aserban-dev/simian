# Screenshot plan

Story 13.1 (FR-63, UX-DR18). The six screenshots both stores show, in this order, from the "Store Presence" section of `_bmad-output/planning-artifacts/ux-designs/ux-simian-2026-12-05/EXPERIENCE.md`. They are captured from the released app once the features are built (story 13.3 journeys); nothing here is a real capture yet.

## Shots

Captions go above the screen in `display` type on `cream`, in the listing voice. `tests/test_listings.py` checks them with the same word rules as the listing texts.

| # | Screen | State to capture | Caption (en) | Caption (es) |
|---|---|---|---|---|
| 1 | Home | Category grid, light theme, a few sale chips | Browse every aisle for fun | Recorre cada pasillo por diversión |
| 2 | Product detail | Gallery, price, rating and reviews | Look closer, read the reviews | Mira de cerca y lee las opiniones |
| 3 | Checkout | Play cards with Banana Bank selected and the Pretend badge | Pay with toy play cards | Paga con tarjetas de juguete |
| 4 | Order confirmation | "No real money moved" message | No real money moved | No se movió dinero real |
| 5 | Order tracking | Map with the parcel marker mid-route and the stage tracker | Follow your parcel on the map | Sigue tu paquete por el mapa |
| 6 | Empty wishlist | Mascot holding an empty basket | A friendly monkey keeps you company | Un mono simpático te acompaña |

Rules:

- The tip sheet is not shown in any screenshot [ASSUMPTION, EXPERIENCE.md].
- Use the seeded catalogue only; no third-party marketplace names, logos or trade dress in any product, image or caption.
- Capture the Spanish set with the app language set to Spanish and the currency shown in euros; the English set in English.
- No status-bar clutter: full battery, full signal, 9:41 on iOS.

## Required sizes

### App Store (App Store Connect)

| Device class | Size (portrait, px) | Required |
|---|---|---|
| iPhone 6.9" | 1320 × 2868 (or 1290 × 2796) | Yes |
| iPhone 6.5" | 1284 × 2778 (or 1242 × 2688) | Only if 6.9" is not supplied |
| iPad 13" | 2064 × 2752 (or 2048 × 2732) | Yes, the app runs on iPad |

Up to 10 screenshots per device class and locale; we upload the 6 above.

### Google Play (Play Console)

| Slot | Size | Required |
|---|---|---|
| Phone | 1080 × 1920 (9:16), each side 320–3840 px | Yes, 2 to 8 |
| 7" tablet | 1200 × 1920 (or larger, 9:16 or 16:9) | Yes for tablet listing |
| 10" tablet | 1600 × 2560 (or larger, 9:16 or 16:9) | Yes for tablet listing |
| Feature graphic | 1024 × 500, no alpha | Yes; `store/assets/feature-graphic-1024x500.png` |
| App icon | 512 × 512 | Yes; `store/assets/play-icon-512.png` |

Screenshots are PNG or JPEG without alpha in both stores.
