---
name: Simian
description: Mobile shopping playground (iOS, Android). Warm, playful, honest. Pretend purchases look like toys; the one real payment (a tip) looks plainly real.
status: final
created: 2026-12-05
updated: 2026-12-05
author: Safta (UX Designer)
run: 20261205-190841-full (stage design, step ux, round 1)
sources:
  - _bmad-output/planning-artifacts/prds/prd-simian-2026-12-05/prd.md
  - _bmad-output/planning-artifacts/prds/prd-simian-2026-12-05/addendum.md
  - docs/initial-spec.md (v0.5) §12–§14, §20, §21
companion: EXPERIENCE.md
colors:
  # Light theme
  surface-base: '#FFF8EE'
  surface-raised: '#FFFFFF'
  surface-sunken: '#F4ECDF'
  ink-primary: '#231C16'
  ink-secondary: '#5C5047'
  border-hairline: '#E6DCCB'
  primary: '#1D6B50'
  on-primary: '#FFFFFF'
  banana: '#F5C43A'
  on-banana: '#231C16'
  danger: '#B3261E'
  on-danger: '#FFFFFF'
  price-sale: '#B3261E'
  rating-star: '#F5C43A'
  offline-banner: '#FFE9B8'
  on-offline-banner: '#231C16'
  play-violet: '#6A3FD0'
  play-tangerine: '#FFB547'
  on-play-violet: '#FFFFFF'
  on-play-tangerine: '#231C16'
  tip-surface: '#FFFFFF'
  tip-action: '#231C16'
  on-tip-action: '#FFFFFF'
  # Dark theme
  surface-base-dark: '#17130F'
  surface-raised-dark: '#221D18'
  surface-sunken-dark: '#2C2620'
  ink-primary-dark: '#F6EFE5'
  ink-secondary-dark: '#BFB2A4'
  border-hairline-dark: '#3A332B'
  primary-dark: '#74D3AF'
  on-primary-dark: '#0B2A1E'
  banana-dark: '#F5C43A'
  on-banana-dark: '#231C16'
  danger-dark: '#FFB4AB'
  on-danger-dark: '#410E0B'
  price-sale-dark: '#FFB4AB'
  rating-star-dark: '#F5C43A'
  offline-banner-dark: '#4A3A14'
  on-offline-banner-dark: '#F6EFE5'
  play-violet-dark: '#B9A3FF'
  play-tangerine-dark: '#FFB547'
  on-play-violet-dark: '#1B0F3A'
  on-play-tangerine-dark: '#231C16'
  tip-surface-dark: '#221D18'
  tip-action-dark: '#F6EFE5'
  on-tip-action-dark: '#17130F'
typography:
  display:
    fontFamily: Fredoka
    fontWeight: 600
    note: 'Screen titles, empty-state lines, confirmation headline. Scales with OS text size (iOS Dynamic Type Title 1 / Android headlineSmall base).'
  title:
    fontFamily: Fredoka
    fontWeight: 500
    note: 'Section headers, sheet titles (base: iOS Title 3 / Android titleLarge).'
  body:
    fontFamily: Nunito
    fontWeight: 400
    note: 'All running text, product titles in lists (base: iOS Body / Android bodyLarge).'
  label:
    fontFamily: Nunito
    fontWeight: 700
    note: 'Buttons, chips, tabs (base: iOS Callout / Android labelLarge).'
  price:
    fontFamily: Nunito
    fontWeight: 800
    fontFeature: tnum
    note: 'Prices and totals, tabular figures.'
  meta:
    fontFamily: Nunito
    fontWeight: 400
    note: 'Ratings count, dates, captions (base: iOS Footnote / Android bodySmall).'
rounded:
  sm: 8px
  md: 14px
  lg: 22px
  full: 9999px
spacing:
  '1': 4px
  '2': 8px
  '3': 12px
  '4': 16px
  '5': 24px
  '6': 32px
  '7': 48px
components:
  button-primary:
    background: '{colors.primary}'
    text: '{colors.on-primary}'
    rounded: '{rounded.full}'
    minHeight: 48px
  button-secondary:
    background: transparent
    text: '{colors.primary}'
    border: '1.5px {colors.primary}'
    rounded: '{rounded.full}'
    minHeight: 48px
  product-card:
    background: '{colors.surface-raised}'
    rounded: '{rounded.md}'
    imageAspect: '1:1'
  play-card:
    background: 'linear-gradient(135deg, {colors.play-violet}, {colors.play-tangerine})'
    rounded: '{rounded.lg}'
    aspect: '1.586:1'
  tip-sheet:
    background: '{colors.tip-surface}'
    action: '{colors.tip-action}'
    rounded: '{rounded.md} {rounded.md} 0 0'
  pretend-badge:
    background: '{colors.banana}'
    text: '{colors.on-banana}'
    rounded: '{rounded.full}'
  offline-banner:
    background: '{colors.offline-banner}'
    text: '{colors.on-offline-banner}'
---

# Simian: DESIGN.md

Visual identity for Simian. `EXPERIENCE.md` (same folder) owns behaviour and references these tokens as `{colors.primary}` etc. When a mock, wireframe or import conflicts with either spine, the spine wins. Product content (requirements, copy tables) lives in the PRD and spec; this file references it by ID.

## Brand & Style

Simian is a toy shop for grown-ups: the delight of browsing, filling a basket and watching a parcel move, with no money at stake. The look is **warm, playful and calm**: cream surfaces, a deep jungle green for action, a banana yellow for small moments of joy, and a cheerful monkey mascot in every empty state. It should feel like a well-made shop, not a parody, and never like a casino.

Two visual registers, kept strictly apart (FR-22.AC-3, FR-48):

- **Play register.** Everything pretend (play cards, the "Pretend" badge, the confirmation's "No real money moved") uses toy colours (`play-violet`, `play-tangerine`, `banana`), rounded chunky shapes and the mascot.
- **Real register.** The tip sheet uses none of those. It is plain: neutral surface, ink-coloured action, platform-native type weight, store price strings as returned, and the "real payment" statement in body text. No gradient, no mascot until after a completed purchase, no banana.

Honesty is part of the style (G-4): no countdowns, no "only N left", no red urgency badges, no confetti around money.

### Logo (OD-1)

Three original concepts for the owner to choose from. Rough small-size renders on light and dark are in [mockups/logo-concepts.html](mockups/logo-concepts.html); final artwork is drawn after the owner picks.

1. **Peek** *(recommended)*. A round monkey face peeking over the rim of a shopping basket; ears break the basket line. It reads at 24 px as two ears and a bowl shape, and it says "shopping" and "monkey" at once.
2. **Banana-S**. A monogram "S" built from one banana curve with a small monkey-tail curl at the end. Strong at 24 px, but less character.
3. **Parcel pal**. A monkey face on the front of a cardboard parcel, tying the brand to delivery tracking. Busier; needs a simplified glyph below 32 px.

Recommendation: **Peek**, because it is the most legible at 24–60 px and serves as the mascot head in empty states. A trademark check of the name "Simian" and the chosen mark is an owner task before launch (spec §20).

The mascot is the Peek monkey drawn full-body in a flat two-tone style (`banana`/warm brown on `surface-base`), in poses per empty state: holding an empty basket, waving from a parcel, looking through binoculars (search), holding a map pin (addresses), with a bowtie (tip thank-you).

## Colors

Every text/background pair below meets WCAG AA (4.5:1) in both themes (NFR-A1, SM-6). The worst pairs are `primary` on `surface-sunken` (≈5.5:1) and `danger` on `surface-sunken` (≈5.6:1). The check script is [.working/contrast.py](.working/contrast.py); the automated contrast check story re-runs it against these tokens.

- **Cream (`surface-base #FFF8EE` / `#17130F` dark)** is the canvas. Warm, not clinical.
- **Jungle (`primary #1D6B50` / `#74D3AF` dark)** is the single action colour: primary buttons, links, selected tabs, the delivery route line.
- **Banana (`banana #F5C43A`)** is for joy and play only: the "Pretend" badge, rating stars, mascot. Text on banana is always `ink-primary`. Banana is never used as a text colour.
- **Play violet and tangerine** exist only on play cards.
- **Danger (`#B3261E` / `#FFB4AB`)** is for inline error text, the "declined" card message, destructive confirmation and the sale price. Error states always pair the colour with an icon and text (NFR-A1: never colour alone).
- **Sale price** uses `price-sale` plus a "−20%" text chip; the original price is struck through in `ink-secondary`.
- **Tip tokens (`tip-*`)** are deliberately neutral: ink on white (light) or cream on dark brown (dark).

Dark theme follows the OS setting. There is no in-app theme switch in v1 [ASSUMPTION].

Avoid: red or flashing "deal" badges, neon gradients outside play cards, and green-for-money cues near the tip sheet.

## Typography

Two OFL-licensed families, bundled in the app (FR-64.AC-2), never fetched at runtime:

- **Fredoka** (SIL OFL 1.1) for `display` and `title`: rounded, friendly, legible.
- **Nunito** (SIL OFL 1.1) for `body`, `label`, `price`, `meta`: rounded terminals that match Fredoka, with tabular figures for prices.

Sizes are not hard-coded. Each role maps to a platform text style (noted in the tokens) and scales with the OS text size up to 200% (NFR-A2). At large sizes, titles wrap; they never truncate to a single line. Product titles in grids may truncate to 2 lines; the full title is always on detail. No all-caps except the short "PRETEND" badge, which also carries an accessible label.

## Layout & Spacing

Scale: 4 / 8 / 12 / 16 / 24 / 32 / 48. Screen margins are 16 on phones and 24 on tablets. Product grid gutters are 12.

Breakpoints (FR-45):

| Width class | Range | Grid columns | Navigation |
|---|---|---|---|
| Compact | < 600 dp | 2 (3 in landscape) | Bottom tab bar |
| Medium | 600–839 dp | 4 | Bottom tab bar; listing + detail master–detail in landscape |
| Expanded | ≥ 840 dp | 5 | Navigation rail; master–detail (listing 40% / detail 60%) |

All layouts respect safe areas (FR-45.AC-4); bottom sheets pad for the home indicator.

## Elevation & Depth

Mostly flat with tone. Cards sit on `surface-raised` against `surface-base` with a soft shadow (y 1, blur 3, 8% ink) in light mode and no shadow in dark mode (tone only). Bottom sheets get one elevation step and a scrim at 40% ink. The play card is the only "physical" object: a deeper shadow (y 6, blur 16, 18%) and a slight tilt when selected, like a toy card lifted off a table.

## Shapes

- `rounded.full` for buttons, chips and the Pretend badge.
- `rounded.md` (14) for product cards, images, inputs and list groups.
- `rounded.lg` (22) for play cards and the mascot frame.
- Sheets have top corners at `rounded.md`.

Images follow their container's corners.

## Components

- **Product card.** 1:1 image (thumbnail variant, placeholder on `surface-sunken` with a faint mascot silhouette; the error fallback is the same with a "broken image" glyph). Below it: title (`body`, 2 lines max), price (`price`), and the sale chip and struck original when discounted. Then the rating as a star icon + "4.3" (`meta`) with an accessible label "Rated 4.3 out of 5".
- **Primary button.** `button-primary`, minimum height 48 and full-width on phones in sticky footers ("Add to basket", "Place pretend order").
- **Pretend badge.** `PRETEND` on `banana`. It appears next to every checkout pay action and on each play card.
- **Play card.** Credit-card proportion, violet→tangerine gradient, mascot sticker top-left, a big toy number "4242 4242 4242 4242", a card nickname ("Banana Bank", "Jungle Gold", "Coconut Club"). The always-declining card is "Rotten Banana", with a small grey speckle pattern so it is recognisable without relying on colour. Selected state: 3 px `primary` outline + check icon + lift.
- **Tip sheet.** A native-looking bottom sheet on `tip-surface`. Title "Support Simian" (`title`). The real-payment statement (FR-48.AC-1) sits in `body` directly under the title, with a small store glyph (App Store / Google Play). Three equal-width options, each an outlined row with a store price string (`price`) and a label ("Small tip", "Medium tip", "Big tip"). "Not now" is a text button of equal prominence to the options, not hidden. No mascot, no badge, no gradient.
- **Tip thank-you.** Full-sheet mascot with bowtie and "Thank you! That means a lot." The only place the mascot touches the real register, and only after the money has moved.
- **Order stage tracker.** Five steps as a horizontal stepper on tablets and a vertical one on phones, each with an icon and a label; the current step is filled `primary` with bold text. The state shows as fill, label weight and an icon, never colour alone.
- **Map.** Platform Google Map in a light, muted style; route polyline `primary` 4 px; origin a warehouse pin; destination a home pin; parcel marker a small cardboard box with the mascot ears.
- **Offline banner.** A slim strip under the app bar on `offline-banner` with a cloud-off icon and text. Not dismissible; it never covers content.
- **Account sheet.** A bottom sheet with a one-line reason (`title`) and provider buttons in platform-mandated styles (Apple button per Apple HIG, Google per its branding guidelines, Facebook per Meta's). Below: "New or returning — it's the same step."
- **Empty state.** Mascot illustration (max 160 px, scales down at large text), one `display` line, one primary button.
- **Skeleton.** `surface-sunken` blocks matching the card layout, with a gentle shimmer that is disabled under Reduce Motion.

## Do's and Don'ts

| Do | Don't |
|---|---|
| Put the Pretend badge next to every pretend pay action | Use play-card colours, gradients or mascot on the tip sheet |
| Show store price strings exactly as returned | Format, convert or round tip prices |
| Show state with icon + label + colour | Use colour alone for stage, error, or selection |
| Use banana for joy (stars, badge, mascot) | Use banana as text colour or a warning colour |
| Use calm sale styling (chip + strikethrough) | Use countdowns, "only N left", flashing deal badges |
| Use platform-mandated sign-in button styles | Restyle Apple/Google/Facebook buttons into the brand |
| Scale every text role with the OS setting | Hard-code font sizes or truncate titles on detail |
