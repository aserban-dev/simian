# Store presence

What Simian submits to the App Store and Google Play (FR-63, UX-DR18).

| Path | What it is | Story |
|---|---|---|
| `listings/en.json`, `listings/es.json` | Listing texts for both stores (`app_store`, `google_play`) and the shared `common` fields: category, privacy policy URL, account-deletion URL, support email. Descriptions are paragraph lists; paste them joined by a blank line | 13.1 |
| `listings/screenshot-plan.md` | The six screenshots, their EN/ES captions and the device sizes each store requires | 13.1 |
| `assets/src/icon.svg`, `assets/src/feature-graphic.svg` | Artwork sources: the Peek mark (`mobile/assets/brand/peek.svg`) on banana; the mascot pushing a parcel along a route on cream. No text in any artwork | 13.1 |
| `assets/generate.py` | Renders the sources with `rsvg-convert` and strips alpha (standard library) into every PNG below | 13.1 |
| `assets/ios-icon-1024.png`, `assets/play-icon-512.png`, `assets/feature-graphic-1024x500.png` | Store uploads (RGB, no alpha) | 13.1 |
| `privacy/` | App Privacy label, Data safety answers, GDPR processing record (see `privacy/README.md`) | 13.2 |
| `tests/` | Checks for listing limits and wording (`test_listings.py`) and asset sizes, alpha and Android resources (`test_assets.py`); en/es parity, wording in every field, support contact against `web/privacy.html`, screenshot plan and store icon copy (`test_ac_coverage.py`) (T-1) | 13.1 |

`generate.py` also writes the launcher icons in the app: the 19 PNGs named in `mobile/ios/Runner/Assets.xcassets/AppIcon.appiconset/Contents.json` and the legacy `mobile/android/app/src/main/res/mipmap-*/ic_launcher.png`. The Android adaptive icon (`mipmap-anydpi-v26/ic_launcher.xml`, foreground `drawable/ic_launcher_foreground.xml` inside the 66 dp safe zone, background `values/ic_launcher_background.xml` banana; no monochrome layer yet, it needs its own silhouette) and the notification icon `drawable/ic_stat_simian.xml` (white ears, head and basket) are hand-written vector drawables.

## Running

From the repository root (Python 3 standard library only, no network):

```
python3 -m unittest discover -s store/tests -t store -v
python3 store/assets/generate.py   # after changing an SVG source; needs rsvg-convert (brew install librsvg)
```

The checks fail when a field is over its store limit (keywords count UTF-8 bytes), a text uses demo/test/beta/trial (or prueba/demostración), donation or urgency wording, a marketplace name, or names the other store, a description lacks the "purchases are pretend" or "tips are real payments" statement, `common` is not Entertainment with https URLs of `privacy.html` and `delete-account.html`, or an icon or the feature graphic has the wrong size or an alpha channel.

## Rules when changing these files

- Keep `en.json` and `es.json` saying the same thing; run the checks after any edit.
- App Store texts never name Google Play or Android; Play texts never name the App Store, Apple, iPhone, iPad or iOS.
- Change artwork only in `assets/src/` (or `peek.svg`, then here and in the vector drawables together) and regenerate; never put text in artwork.

## Owner steps

1. Review the texts and artwork; the logo is still the OD-1 default (Peek) and needs the trademark check in `mobile/assets/brand/README.md`.
2. Replace the placeholder host `https://simian.example/` with the final one from story 12-2, and `support@simian.example` with the real address, in both JSON files. Change `privacyPolicyUrl` and `supportEmail` in `mobile/lib/features/settings/domain/info_links.dart` in the same PR: a mobile test fails when they differ from the listings (story 10-3).
3. Capture the screenshots per `listings/screenshot-plan.md` once the features are built, and upload texts, icons, feature graphic and screenshots in App Store Connect and Play Console (category Entertainment).
4. These checks are not yet run by the story gate or CI; adding the command above to the `sdlc-commands` block in `AGENTS.md` is an owner change.
