"""Checks the static public pages against the story 9-4 acceptance criteria (T-1)."""

import re
import unittest
from html.parser import HTMLParser
from pathlib import Path

WEB = Path(__file__).resolve().parent.parent
PAGES = ["index.html", "privacy.html", "delete-account.html", "support.html"]
SUPPORT = "support@simian.example"
EXTERNAL = re.compile(r"(https?:)?//", re.I)


class Page(HTMLParser):
    def __init__(self, source):
        super().__init__()
        self.tags = []
        self.attrs = []  # (tag, name, value)
        self.chunks = []
        self.skip = 0
        self.feed(source)
        self.close()

    def handle_starttag(self, tag, attrs):
        self.tags.append(tag)
        for name, value in attrs:
            self.attrs.append((tag, name, value or ""))

    handle_startendtag = handle_starttag

    def handle_data(self, data):
        self.chunks.append(data)

    @property
    def text(self):
        return re.sub(r"\s+", " ", " ".join(self.chunks))

    def attr(self, tag, name):
        return [v for t, n, v in self.attrs if t == tag and n == name]


def load(name):
    return Page((WEB / name).read_text(encoding="utf-8"))


class TestAC1DeletionPage(unittest.TestCase):
    def setUp(self):
        self.page = load("delete-account.html")
        self.text = self.page.text

    def test_ac1_in_app_path(self):
        self.assertIn("Profile", self.text)
        self.assertIn("Delete account", self.text)

    def test_ac1_mailto_support_address(self):
        self.assertIn(f"mailto:{SUPPORT}", self.page.attr("a", "href"))

    def test_ac1_thirty_days_for_emailed_requests(self):
        self.assertRegex(self.text, r"within 30 days")

    def test_ac1_facebook_note(self):
        self.assertIn("Facebook", self.text)
        self.assertRegex(
            self.text, r"(?i)removing Simian in (your )?Facebook settings does not (by itself )?delete"
        )

    def test_ac1_backup_ageing_stated(self):
        self.assertIn("point-in-time restore keeps 7 days", self.text)
        self.assertIn("backup copies are kept for 30 days", self.text)

    def test_ac1_relay_and_apple_guidance(self):
        self.assertIn("Hide My Email", self.text)
        self.assertIn("Apple ID settings", self.text)

    def test_ac1_no_restore_promise(self):
        self.assertNotRegex(self.text.lower(), r"re-appl|reapply|re-appli")


class TestAC2PrivacyPage(unittest.TestCase):
    def setUp(self):
        self.page = load("privacy.html")
        self.text = self.page.text

    def test_ac2_all_nfr_p3_recipients(self):
        for name in [
            "Firebase Authentication",
            "Firebase Cloud Messaging",
            "Google Sign-In",
            "Facebook Login (Meta)",
            "Sign in with Apple",
            "Google Maps Geocoding",
            "Apple Push Notification service",
            "Microsoft Azure",
        ]:
            self.assertIn(name, self.text)
        self.assertIn("iOS only", self.text)

    def test_ac2_every_data_item(self):
        for item in [
            "Firebase UID",
            "display name",
            "email",
            "avatar URL",
            "delivery addresses",
            "coordinates",
            "orders",
            "wishlist",
            "reviews",
            "push tokens",
            "preferences",
            "deletion marker",
            "first name and last initial",
            "Guests",
            "Card data",
            "tip purchases",
        ]:
            self.assertIn(item.lower(), self.text.lower(), item)

    def test_ac2_backup_ageing(self):
        self.assertIn("point-in-time restore keeps 7 days", self.text)
        self.assertIn("backup copies are kept for 30 days", self.text)

    def test_ac2_rights_age_and_date(self):
        self.assertIn("Your rights", self.text)
        self.assertIn("13 and over", self.text)
        self.assertIn("Last updated", self.text)

    def test_ac2_cloudflare_not_a_recipient(self):
        self.assertNotIn("cloudflare", self.text.lower())

    def test_ac2_links_deletion_page_and_support(self):
        hrefs = self.page.attr("a", "href")
        self.assertIn("delete-account.html", hrefs)
        self.assertIn(f"mailto:{SUPPORT}", hrefs)


class TestAC3SupportAndAllPages(unittest.TestCase):
    def test_ac3_same_support_address_everywhere(self):
        for name in PAGES:
            page = load(name)
            self.assertIn(SUPPORT, page.text, name)
            addresses = set(re.findall(r"[\w.+-]+@[\w.-]+\.\w+", page.text))
            addresses |= {
                h[len("mailto:") :] for h in page.attr("a", "href") if h.startswith("mailto:")
            }
            self.assertEqual(addresses, {SUPPORT}, name)

    def test_ac3_no_external_resources_or_links(self):
        for name in PAGES + ["styles.css"]:
            source = (WEB / name).read_text(encoding="utf-8")
            if name.endswith(".css"):
                self.assertNotRegex(source, r"@import|url\(", name)
                self.assertIsNone(EXTERNAL.search(source), name)
                continue
            for tag, attr, value in load(name).attrs:
                self.assertIsNone(EXTERNAL.search(value), f"{name} {tag}[{attr}]={value}")

    def test_ac3_no_scripts_images_frames(self):
        for name in PAGES:
            tags = set(load(name).tags)
            self.assertFalse(tags & {"script", "img", "iframe", "object", "embed", "video", "audio", "source", "picture", "svg", "style", "form"}, name)

    def test_ac3_accessibility_basics(self):
        for name in PAGES:
            page = load(name)
            self.assertIn(("html", "lang", "en"), page.attrs, name)
            self.assertEqual(page.tags.count("h1"), 1, name)
            self.assertIn("main", page.tags, name)
            self.assertIn("title", page.tags, name)
            viewport = [
                v for t, n, v in page.attrs if t == "meta" and n == "content" and "width=" in v
            ]
            self.assertTrue(viewport, name)

    def test_ac3_local_stylesheet_only(self):
        for name in PAGES:
            self.assertEqual(load(name).attr("link", "href"), ["styles.css"], name)

    def test_ac3_dark_scheme_tokens(self):
        css = (WEB / "styles.css").read_text(encoding="utf-8").lower()
        self.assertIn("prefers-color-scheme: dark", css)
        for token in ["#fff8ee", "#231c16", "#1d6b50", "#17130f", "#f6efe5", "#74d3af"]:
            self.assertIn(token, css)

    def test_ac3_internal_links_resolve(self):
        for name in PAGES:
            for href in load(name).attr("a", "href"):
                if href.startswith("mailto:"):
                    continue
                self.assertTrue((WEB / href).is_file(), f"{name} -> {href}")


if __name__ == "__main__":
    unittest.main()
