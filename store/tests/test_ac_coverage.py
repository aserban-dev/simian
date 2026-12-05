"""More acceptance-criterion checks for story 13.1 (T-1), added by Eufrosina (QA).

Covers what test_listings.py and test_assets.py leave open: both locales carry
the same fields and the Spanish text is a translation, the wording scan covers
every listing field (not only the two stores' blocks), the support contact and
URLs agree with the published web pages (FR-17.AC-10, FR-10.AC-5), and the
screenshot plan and the store icon copy (FR-63.AC-6). Each check also gets a
mutation test that shows it fails on bad input. Standard library only (T-3).
"""

import copy
import re
import unittest

from .test_assets import APPICONSET, ASSETS, png_problems
from .test_listings import (
    FORBIDDEN,
    LIMITS,
    LOCALES,
    PLAN,
    STORE,
    WEB_PAGES,
    find_words,
    load,
    plan_captions,
    text_of,
)

WEB = STORE.parent / "web"
COMMON_KEYS = {"category", "privacy_policy_url", "account_deletion_url", "support_email"}
MAILTO = re.compile(r'href="mailto:([^"]+)"')


# --- extra checks (each returns a list of problems) ---------------------------


def locale_problems(listings):
    """Both locales name themselves, have the same fields, and es is not a copy of en."""
    problems = []
    for locale, listing in listings.items():
        if listing.get("locale", "").split("-")[0].lower() != locale:
            problems.append(f"{locale}: locale field is {listing.get('locale')!r}")
    shape = {loc: {(s, f) for s, fs in l.items() if isinstance(fs, dict) for f in fs} for loc, l in listings.items()}
    if shape["en"] != shape["es"]:
        problems.append(f"fields differ: {sorted(shape['en'] ^ shape['es'])}")
    if listings["en"].get("common") != listings["es"].get("common"):
        problems.append("common fields differ between en and es")
    for store, field in LIMITS:
        en = text_of(listings["en"].get(store, {}).get(field, ""))
        es = text_of(listings["es"].get(store, {}).get(field, ""))
        if field in ("name", "title", "keywords"):
            continue  # the brand name may be the same in both languages
        if en and en == es:
            problems.append(f"{store}.{field}: es is the en text")
    return problems


def all_strings(value, path=""):
    if isinstance(value, str):
        yield path, value
    elif isinstance(value, list):
        for i, item in enumerate(value):
            yield from all_strings(item, f"{path}[{i}]")
    elif isinstance(value, dict):
        for key, item in value.items():
            yield from all_strings(item, f"{path}.{key}" if path else key)


def any_field_word_problems(listing):
    """Forbidden words anywhere in the listing (FR-63.AC-2, FR-63.AC-3), URLs and email excluded."""
    problems = []
    for path, text in all_strings(listing):
        if path.startswith("common.") and path != "common.category":
            continue
        for kind, words in FORBIDDEN.items():
            for word in find_words(text, words):
                problems.append(f"{path}: {kind} word '{word}'")
    return problems


def contact_problems(listing, web_dir):
    """The listing's support email is the one on the privacy policy (FR-17.AC-10); URLs share one host."""
    common = listing.get("common", {})
    problems = []
    missing = COMMON_KEYS - set(common)
    if missing:
        problems.append(f"common lacks {sorted(missing)}")
    published = set(MAILTO.findall((web_dir / "privacy.html").read_text(encoding="utf-8")))
    if common.get("support_email") not in published:
        problems.append(f"support_email {common.get('support_email')!r} is not on privacy.html {sorted(published)}")
    hosts = {re.sub(r"^https://([^/]+)/.*$", r"\1", common.get(k, "")) for k in WEB_PAGES}
    if len(hosts) != 1:
        problems.append(f"privacy and deletion URLs on different hosts {sorted(hosts)}")
    return problems


def plan_problems(text):
    """The screenshot plan names six shots and the device sizes of both stores (FR-63.AC-6)."""
    problems = []
    for heading in ("## Shots", "### App Store", "### Google Play"):
        if heading not in text:
            problems.append(f"no '{heading}' section")
    for needle in ("Feature graphic", "1024 × 500", "iPhone 6.9", "iPad", "Phone"):
        if needle not in text:
            problems.append(f"no '{needle}' row")
    shots = [line for line in text.splitlines() if re.match(r"\|\s*\d+\s*\|", line)]
    if len(shots) != 6:
        problems.append(f"{len(shots)} shots, expected 6")
    if re.search(r"(?i)\btip sheet\b(?! is not shown)", text):
        problems.append("the tip sheet is shown in a screenshot")
    return problems


# --- tests -------------------------------------------------------------------


class Ac1BothLanguages(unittest.TestCase):
    """AC-1 (FR-63.AC-1): texts exist for both stores in English and Spanish."""

    def test_ac1_en_and_es_have_same_fields_and_are_translated(self):
        self.assertEqual(locale_problems({loc: load(loc) for loc in LOCALES}), [])

    def test_ac1_es_copy_of_en_fails(self):
        listings = {"en": load("en"), "es": load("en")}
        listings["es"]["locale"] = "es-ES"
        problems = locale_problems(listings)
        self.assertIn("google_play.short_description: es is the en text", problems)

    def test_ac1_missing_es_field_fails(self):
        listings = {loc: load(loc) for loc in LOCALES}
        del listings["es"]["google_play"]["short_description"]
        self.assertTrue(any(p.startswith("fields differ") for p in locale_problems(listings)))

    def test_ac1_wrong_locale_tag_fails(self):
        listings = {loc: load(loc) for loc in LOCALES}
        listings["es"]["locale"] = "en-US"
        self.assertIn("es: locale field is 'en-US'", locale_problems(listings))


class Ac2WordingEverywhere(unittest.TestCase):
    """AC-2 (FR-63.AC-2, FR-63.AC-3): the forbidden-word test covers every field and the plan."""

    def test_ac2_no_forbidden_word_in_any_field(self):
        for locale in LOCALES:
            with self.subTest(locale=locale):
                self.assertEqual(any_field_word_problems(load(locale)), [])

    def test_ac2_each_forbidden_store_word_is_caught(self):
        for word in ("demo", "Test", "BETA", "trial", "prueba"):
            with self.subTest(word=word):
                listing = load("en")
                listing["app_store"]["subtitle"] = f"A {word} shop"
                self.assertEqual(any_field_word_problems(listing), [f"app_store.subtitle: store-status word '{word.lower()}'"])

    def test_ac2_marketplace_in_description_paragraph_caught(self):
        listing = load("es")
        listing["google_play"]["full_description"] = copy.copy(listing["google_play"]["full_description"])
        listing["google_play"]["full_description"].append("Como en Amazon, pero de mentira.")
        problems = any_field_word_problems(listing)
        self.assertEqual(len(problems), 1)
        self.assertIn("marketplace word 'amazon'", problems[0])

    def test_ac2_category_with_forbidden_word_caught(self):
        listing = load("en")
        listing["common"]["category"] = "Entertainment demo"
        self.assertEqual(any_field_word_problems(listing), ["common.category: store-status word 'demo'"])

    def test_ac2_screenshot_plan_has_no_marketplace_name(self):
        words = FORBIDDEN["marketplace"]
        self.assertEqual(find_words(PLAN.read_text(encoding="utf-8"), words), [])


class Ac3ContactAndUrls(unittest.TestCase):
    """AC-3 (FR-63.AC-4, FR-63.AC-5, FR-17.AC-10): the contact matches the published pages."""

    def test_ac3_support_email_matches_privacy_page_and_one_host(self):
        for locale in LOCALES:
            with self.subTest(locale=locale):
                self.assertEqual(contact_problems(load(locale), WEB), [])

    def test_ac3_support_email_not_on_privacy_page_fails(self):
        listing = load("en")
        listing["common"]["support_email"] = "help@other.example"
        problems = contact_problems(listing, WEB)
        self.assertEqual(len(problems), 1)
        self.assertIn("is not on privacy.html", problems[0])

    def test_ac3_urls_on_different_hosts_fail(self):
        listing = load("en")
        listing["common"]["account_deletion_url"] = "https://elsewhere.example/delete-account.html"
        self.assertEqual(len(contact_problems(listing, WEB)), 1)

    def test_ac3_missing_common_key_fails(self):
        listing = load("es")
        del listing["common"]["category"]
        self.assertIn("common lacks ['category']", contact_problems(listing, WEB))

    def test_ac3_deletion_page_explains_deletion(self):
        text = (WEB / WEB_PAGES["account_deletion_url"]).read_text(encoding="utf-8").lower()
        self.assertIn("delete", text)


class Ac4ScreenshotPlanAndStoreIcon(unittest.TestCase):
    """AC-4 (FR-63.AC-6, UX-DR18): the screenshot plan and the store icon copy."""

    def test_ac4_screenshot_plan_complete(self):
        self.assertEqual(plan_problems(PLAN.read_text(encoding="utf-8")), [])

    def test_ac4_screenshot_plan_six_distinct_shots_both_languages(self):
        captions = plan_captions()
        self.assertEqual(sorted({shot for shot, _, _ in captions}), [str(i) for i in range(1, 7)])
        en = [c for _, loc, c in captions if loc == "en"]
        es = [c for _, loc, c in captions if loc == "es"]
        self.assertEqual(len(set(en)), 6)
        self.assertTrue(all(a != b for a, b in zip(en, es)), "es captions are translations")

    def test_ac4_bad_screenshot_plan_fails(self):
        text = PLAN.read_text(encoding="utf-8")
        text = text.replace("### Google Play", "### Other").replace("| 6 |", "| x |")
        text += "\n| 7 | Tips | The tip sheet open | Tip us | Danos propina |\n"
        problems = plan_problems(text)
        self.assertIn("no '### Google Play' section", problems)
        self.assertIn("the tip sheet is shown in a screenshot", problems)

    def test_ac4_store_ios_icon_is_the_app_icon(self):
        store_icon = (ASSETS / "ios-icon-1024.png").read_bytes()
        app_icon = (APPICONSET / "Icon-App-1024x1024@1x.png").read_bytes()
        self.assertEqual(store_icon, app_icon)

    def test_ac4_every_store_upload_present_without_alpha(self):
        uploads = {"ios-icon-1024.png": (1024, 1024), "play-icon-512.png": (512, 512),
                   "feature-graphic-1024x500.png": (1024, 500)}
        for name, (w, h) in uploads.items():
            with self.subTest(name=name):
                self.assertEqual(png_problems(ASSETS / name, w, h), [])


if __name__ == "__main__":
    unittest.main()
