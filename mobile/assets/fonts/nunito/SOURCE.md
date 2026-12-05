# Nunito

- **Licence:** SIL Open Font License 1.1 (`OFL.txt` in this folder). Copyright 2014 The Nunito Project Authors; no Reserved Font Name is declared. The OFL permits bundling the fonts in an app and redistributing them with it (FR-64.AC-2).
- **Source:** `ofl/nunito/Nunito[wght].ttf` from the google/fonts repository (github.com/google/fonts, branch `main` at commit `4662aa00aa3cbe69de11428b65ead922c2ab9683`), sha256 `bb55a5ca5c2042335b3991af27c4d0705d0ef41cac6164ac737fd8f2a1e85207`.
- **Processing:** static instances cut from the variable font with fonttools 4.60.1 (`fonttools varLib.instancer --update-name-table`), because Flutter does not map `FontWeight` to the `wght` axis. The fonts are bundled and never fetched at runtime.

| File | Axis values | sha256 |
|---|---|---|
| `Nunito-Regular.ttf` | `wght=400` | `3cc118760cbd5c6dca55e1587511a73e83f1e00c2686c7f7bd11bd047283f07d` |
| `Nunito-Bold.ttf` | `wght=700` | `218b91485a27c995578dfec0819f7f37e27b1348958e68bbfa84c8774c61f90f` |
| `Nunito-ExtraBold.ttf` | `wght=800` | `e04e71c3cf1f50a314dc0d8d2aa6d8dfdd84593994922b23ffce0450a6aa7fcf` |
