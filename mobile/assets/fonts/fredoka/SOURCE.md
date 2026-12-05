# Fredoka

- **Licence:** SIL Open Font License 1.1 (`OFL.txt` in this folder). Copyright 2016 The Fredoka Project Authors; no Reserved Font Name is declared. The OFL permits bundling the fonts in an app and redistributing them with it (FR-64.AC-2).
- **Source:** `ofl/fredoka/Fredoka[wdth,wght].ttf` from the google/fonts repository (github.com/google/fonts, branch `main` at commit `4662aa00aa3cbe69de11428b65ead922c2ab9683`), sha256 `2ba02e68b152868aef9ba28e24b3648c7d457fe6f25c761f2c2c53fb61a73fc8`.
- **Processing:** static instances cut from the variable font with fonttools 4.60.1 (`fonttools varLib.instancer --update-name-table`), because Flutter does not map `FontWeight` to the `wght` axis. The fonts are bundled and never fetched at runtime.

| File | Axis values | sha256 |
|---|---|---|
| `Fredoka-Medium.ttf` | `wght=500 wdth=100` | `c35cac0932989ef035d82c50ee9543a779fb6d9587875fc13a4dcc16a0081462` |
| `Fredoka-SemiBold.ttf` | `wght=600 wdth=100` | `1e0383f4eceba89945129c53fa685ef73bed44d28f51f7c5948fd3ad603ee3ec` |
