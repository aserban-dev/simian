"""Checks the store listing texts and the screenshot captions (story 13.1, T-1).

Each check is a function that returns a list of problems, so the I/O matrix
scenarios (over-limit field, forbidden word, other store named) are tested both
on the real listings (no problems) and on mutated copies (the check names the
problem). Standard library only, no network (T-3).
"""

import copy
import json
import re
import unittest
from pathlib import Path

STORE = Path(__file__).resolve().parent.parent
LISTINGS = STORE / "listings"
LOCALES = ("en", "es")
PLAN = LISTINGS / "screenshot-plan.md"

# Store limits in characters; keywords in UTF-8 bytes (App Store Connect).
LIMITS = {
    ("app_store", "name"): 30,
    ("app_store", "subtitle"): 30,
    ("app_store", "promotional_text"): 170,
    ("app_store", "keywords"): 100,
    ("app_store", "description"): 4000,
    ("google_play", "title"): 30,
    ("google_play", "short_description"): 80,
    ("google_play", "full_description"): 4000,
}
BYTE_LIMITED = {("app_store", "keywords")}
DESCRIPTIONS = {"app_store": "description", "google_play": "full_description"}

# FR-63.AC-2 and the epic's listing rules: whole words, case-insensitive.
FORBIDDEN = {
    "store-status": ["demo", "test", "tests", "testing", "beta", "trial", "prueba", "pruebas", "demostración"],
    "donation": ["donation", "donations", "donate", "donación", "donaciones", "donar", "donativo"],
    "urgency": [
        "hurry", "limited time", "act now", "last chance", "today only", "don't miss", "don’t miss", "ends soon",
        "while stocks last", "only today", "date prisa", "por tiempo limitado", "última oportunidad",
        "solo hoy", "no te lo pierdas", "últimas unidades",
    ],
    "marketplace": [
        "amazon", "ebay", "aliexpress", "temu", "shein", "etsy", "walmart", "zalando", "alibaba",
        "mercado libre",
    ],
}
OTHER_STORE = {
    "app_store": ["google play", "play store", "android"],
    "google_play": ["app store", "apple", "iphone", "ipad", "ios"],
}
# Each description must say purchases are pretend and tips are optional real
# payments through that store.
STATEMENTS = {
    "en": {
        "pretend": r"every purchase is pretend",
        "app_store": r"optional tips are real payments through the app store",
        "google_play": r"optional tips are real payments through google play",
    },
    "es": {
        "pretend": r"todas las compras son de mentira",
        "app_store": r"propinas opcionales son pagos reales a través de la app store",
        "google_play": r"propinas opcionales son pagos reales a través de google play",
    },
}
WEB_PAGES = {"privacy_policy_url": "privacy.html", "account_deletion_url": "delete-account.html"}


def load(locale):
    return json.loads((LISTINGS / f"{locale}.json").read_text(encoding="utf-8"))


def text_of(value):
    """Descriptions are paragraph lists; the store gets them joined by blank lines."""
    return "\n\n".join(value) if isinstance(value, list) else value


def word_pattern(word):
    return re.compile(r"(?<!\w)" + re.escape(word) + r"(?!\w)", re.IGNORECASE)


def find_words(text, words):
    return [w for w in words if word_pattern(w).search(text)]


# --- checks ------------------------------------------------------------------


def limit_problems(listing):
    problems = []
    for (store, field), limit in LIMITS.items():
        value = listing.get(store, {}).get(field)
        if not value:
            problems.append(f"{store}.{field}: missing")
            continue
        text = text_of(value)
        size = len(text.encode("utf-8")) if (store, field) in BYTE_LIMITED else len(text)
        if size > limit:
            problems.append(f"{store}.{field}: length {size} > {limit}")
    keywords = listing.get("app_store", {}).get("keywords", "")
    if ", " in keywords:
        problems.append("app_store.keywords: space after comma wastes the limit")
    return problems


def word_problems(listing):
    problems = []
    for store, fields in listing.items():
        if store not in OTHER_STORE:
            continue
        for field, value in fields.items():
            text = text_of(value)
            for kind, words in FORBIDDEN.items():
                for word in find_words(text, words):
                    problems.append(f"{store}.{field}: {kind} word '{word}'")
            for word in find_words(text, OTHER_STORE[store]):
                problems.append(f"{store}.{field}: names the other store ('{word}')")
    return problems


def statement_problems(listing, locale):
    problems = []
    phrases = STATEMENTS[locale]
    for store, field in DESCRIPTIONS.items():
        text = re.sub(r"\s+", " ", text_of(listing[store][field])).lower()
        for name in ("pretend", store):
            if not re.search(phrases[name], text):
                problems.append(f"{store}.{field}: missing the {name} statement")
    return problems


def common_problems(listing):
    common = listing.get("common", {})
    problems = []
    if common.get("category") != "Entertainment":
        problems.append(f"category is {common.get('category')!r}, not Entertainment")
    for key, page in WEB_PAGES.items():
        url = common.get(key, "")
        if not url.startswith("https://") or not url.endswith("/" + page):
            problems.append(f"{key} {url!r} is not an https URL of {page}")
    if not re.fullmatch(r"[^@\s]+@[^@\s]+\.[^@\s]+", common.get("support_email", "")):
        problems.append("support_email is not set")
    return problems


def plan_captions():
    """(shot, locale, caption) for every row of the screenshot-plan shot table."""
    rows = []
    for line in PLAN.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) == 5 and cells[0].isdigit():
            rows.append((cells[0], "en", cells[3]))
            rows.append((cells[0], "es", cells[4]))
    return rows


# --- tests -------------------------------------------------------------------


class ListingLimits(unittest.TestCase):
    """AC-1: every field of both locales is within its store limit."""

    def test_ac1_fields_within_limits(self):
        for locale in LOCALES:
            with self.subTest(locale=locale):
                self.assertEqual(limit_problems(load(locale)), [])

    def test_ac1_over_limit_names_field_and_length(self):
        listing = load("en")
        listing["google_play"]["short_description"] = "x" * 81
        self.assertEqual(limit_problems(listing), ["google_play.short_description: length 81 > 80"])

    def test_ac1_keywords_counted_in_bytes(self):
        listing = load("es")
        listing["app_store"]["keywords"] = "ñ" * 51  # 51 characters, 102 bytes
        self.assertIn("app_store.keywords: length 102 > 100", limit_problems(listing))


class ListingWording(unittest.TestCase):
    """AC-2: no forbidden, urgency, donation, marketplace or other-store word; the statements are there."""

    def test_ac2_no_forbidden_words(self):
        for locale in LOCALES:
            with self.subTest(locale=locale):
                self.assertEqual(word_problems(load(locale)), [])

    def test_ac2_pretend_and_tips_statements(self):
        for locale in LOCALES:
            with self.subTest(locale=locale):
                self.assertEqual(statement_problems(load(locale), locale), [])

    def test_ac2_forbidden_word_is_named(self):
        listing = load("en")
        listing["app_store"]["subtitle"] = "The Demo of shopping"
        self.assertEqual(word_problems(listing), ["app_store.subtitle: store-status word 'demo'"])
        listing = load("es")
        listing["google_play"]["short_description"] = "Una PRUEBA de compras"
        self.assertEqual(word_problems(listing), ["google_play.short_description: store-status word 'prueba'"])

    def test_ac2_whole_words_only(self):
        listing = load("en")
        listing["app_store"]["subtitle"] = "Contest-free, attested fun"
        self.assertEqual(word_problems(listing), [])

    def test_ac2_other_store_named(self):
        listing = load("en")
        listing["app_store"]["description"] = list(listing["app_store"]["description"]) + ["Also on Google Play."]
        self.assertEqual(word_problems(listing), ["app_store.description: names the other store ('google play')"])
        listing = load("en")
        listing["google_play"]["title"] = "Simian for iPhone"
        self.assertEqual(word_problems(listing), ["google_play.title: names the other store ('iphone')"])

    def test_ac2_urgency_donation_marketplace(self):
        listing = copy.deepcopy(load("en"))
        listing["app_store"]["promotional_text"] = "Hurry! Donate now. Better than Amazon."
        problems = word_problems(listing)
        self.assertIn("app_store.promotional_text: urgency word 'hurry'", problems)
        self.assertIn("app_store.promotional_text: donation word 'donate'", problems)
        self.assertIn("app_store.promotional_text: marketplace word 'amazon'", problems)

    def test_ac2_missing_statement(self):
        listing = load("es")
        listing["google_play"]["full_description"] = listing["google_play"]["full_description"][:2]
        self.assertEqual(
            statement_problems(listing, "es"),
            ["google_play.full_description: missing the google_play statement"],
        )

    def test_ac2_screenshot_captions(self):
        captions = plan_captions()
        self.assertEqual(len(captions), 12, "six shots with an en and an es caption")
        for shot, locale, caption in captions:
            with self.subTest(shot=shot, locale=locale):
                self.assertTrue(caption)
                words = [w for ws in FORBIDDEN.values() for w in ws] + OTHER_STORE["app_store"] + OTHER_STORE["google_play"]
                self.assertEqual(find_words(caption, words), [])


class ListingCommon(unittest.TestCase):
    """AC-3: category, privacy and deletion URLs, support contact."""

    def test_ac3_common_fields(self):
        for locale in LOCALES:
            with self.subTest(locale=locale):
                self.assertEqual(common_problems(load(locale)), [])

    def test_ac3_web_pages_exist(self):
        for page in WEB_PAGES.values():
            self.assertTrue((STORE.parent / "web" / page).is_file(), page)

    def test_ac3_bad_common_fields(self):
        listing = load("en")
        listing["common"] = {
            "category": "Shopping",
            "privacy_policy_url": "http://simian.example/privacy.html",
            "account_deletion_url": "https://simian.example/support.html",
            "support_email": "",
        }
        self.assertEqual(len(common_problems(listing)), 4)


if __name__ == "__main__":
    unittest.main()
