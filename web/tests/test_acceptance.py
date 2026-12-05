"""Story 9-4 acceptance tests by section and table (T-1).

test_pages.py checks that phrases appear somewhere on a page. These tests check
where they appear: under the right heading, in the right table row, or linked
from the right page. That way a sentence moved under the wrong heading, or an
empty table cell, fails.
"""

import re
import unittest
from html.parser import HTMLParser
from pathlib import Path

WEB = Path(__file__).resolve().parent.parent
SUPPORT = "support@simian.example"
MAILTO = f"mailto:{SUPPORT}"

NFR_P3_RECIPIENTS = [
    "Firebase Authentication",
    "Firebase Cloud Messaging",
    "Google Sign-In",
    "Facebook Login (Meta)",
    "Sign in with Apple",
    "Google Maps Geocoding",
    "Apple Push Notification service",
    "Microsoft Azure",
]


def norm(text):
    return re.sub(r"\s+", " ", text).strip()


class Structured(HTMLParser):
    """Collects h2 sections (heading -> text and hrefs) and table rows."""

    def __init__(self, source):
        super().__init__()
        self.sections = {}  # h2 text -> {"text": [...], "hrefs": [...]}
        self.current = None
        self.in_h2 = False
        self.h2_buf = []
        self.rows = []  # list of list of cell text (tbody and thead)
        self.row = None
        self.cell = None
        self.feed(source)
        self.close()

    def handle_starttag(self, tag, attrs):
        if tag == "h2":
            self.in_h2, self.h2_buf = True, []
        elif tag == "tr":
            self.row = []
        elif tag in ("td", "th") and self.row is not None:
            self.cell = []
        elif tag == "a" and self.current is not None:
            href = dict(attrs).get("href") or ""
            self.sections[self.current]["hrefs"].append(href)
        if tag in ("footer",):
            self.current = None

    def handle_endtag(self, tag):
        if tag == "h2":
            self.in_h2 = False
            self.current = norm("".join(self.h2_buf))
            self.sections[self.current] = {"text": [], "hrefs": []}
        elif tag in ("td", "th") and self.cell is not None:
            self.row.append(norm("".join(self.cell)))
            self.cell = None
        elif tag == "tr" and self.row is not None:
            self.rows.append(self.row)
            self.row = None
        elif tag == "main":
            self.current = None

    def handle_data(self, data):
        if self.in_h2:
            self.h2_buf.append(data)
        elif self.current is not None:
            self.sections[self.current]["text"].append(data)
        if self.cell is not None:
            self.cell.append(data)

    def section(self, heading):
        sec = self.sections.get(heading)
        if sec is None:
            raise AssertionError(f"no h2 {heading!r}; have {sorted(self.sections)}")
        return norm(" ".join(sec["text"])), sec["hrefs"]


def parse(name):
    return Structured((WEB / name).read_text(encoding="utf-8"))


def hrefs(name):
    return re.findall(r'href="([^"]*)"', (WEB / name).read_text(encoding="utf-8"))


class TestStructuredParser(unittest.TestCase):
    """Guards the helper itself, so a parser bug cannot hide a missing section."""

    def test_sections_and_rows(self):
        page = Structured(
            "<main><h2>A</h2><p>one <a href='x.html'>x</a></p><h2>B</h2><p>two</p></main>"
            "<footer><p>foot</p></footer>"
            "<table><tr><th>h</th></tr><tr><td> c1 </td><td>c2</td></tr></table>"
        )
        self.assertEqual(page.section("A"), ("one x", ["x.html"]))
        self.assertEqual(page.section("B")[0], "two")
        self.assertEqual(page.rows, [["h"], ["c1", "c2"]])
        with self.assertRaises(AssertionError):
            page.section("missing")


class TestAC1DeletionPageSections(unittest.TestCase):
    """AC-1 (FR-10.AC-5, FR-10.AC-6, FR-10.AC-8)."""

    def setUp(self):
        self.page = parse("delete-account.html")

    def test_ac1_in_app_section_gives_profile_delete_account_path(self):
        text, _ = self.page.section("Delete in the app")
        self.assertRegex(text, r"Profile, then choose Delete account")
        self.assertIn("cannot be undone", text)

    def test_ac1_email_section_works_without_the_app(self):
        text, links = self.page.section("Delete by email, without the app")
        self.assertIn("already removed the app", text)
        self.assertIn(MAILTO, links)

    def test_ac1_email_section_states_30_day_completion(self):
        text, _ = self.page.section("Delete by email, without the app")
        self.assertRegex(text, r"requests received by email within 30 days")

    def test_ac1_facebook_section_says_how_to_delete_and_settings_do_not(self):
        # FR-10.AC-6: the Facebook note names both routes and the settings caveat.
        text, _ = self.page.section("If you signed in with Facebook")
        self.assertIn("in-app path", text)
        self.assertIn("emailing us", text)
        self.assertIn(
            "Removing Simian in your Facebook settings does not by itself delete your Simian data",
            text,
        )

    def test_ac1_deletion_marker_holds_no_personal_data(self):
        text, _ = self.page.section("What remains after deletion")
        self.assertIn("deletion marker", text)
        self.assertIn("no personal data", text)

    def test_ac1_deletion_page_reachable_from_every_other_page(self):
        for name in ["index.html", "privacy.html", "support.html"]:
            self.assertIn("delete-account.html", hrefs(name), name)


class TestAC2PrivacyPageSections(unittest.TestCase):
    """AC-2 (NFR-P1, NFR-P2, NFR-P3, NFR-P5)."""

    def setUp(self):
        self.page = parse("privacy.html")
        body = [r for r in self.page.rows if r and r[0] != "Recipient"]
        self.recipients = {r[0]: r for r in body}

    def test_ac2_recipients_table_has_recipient_data_purpose_columns(self):
        self.assertIn(["Recipient", "Data", "Purpose"], self.page.rows)

    def test_ac2_each_nfr_p3_recipient_has_its_own_row(self):
        for name in NFR_P3_RECIPIENTS:
            matches = [k for k in self.recipients if k.startswith(name)]
            self.assertEqual(len(matches), 1, name)

    def test_ac2_each_recipient_row_states_data_and_purpose(self):
        for name, row in self.recipients.items():
            self.assertEqual(len(row), 3, name)
            self.assertTrue(row[1], f"{name}: empty Data cell")
            self.assertTrue(row[2], f"{name}: empty Purpose cell")

    def test_ac2_no_recipient_outside_nfr_p3(self):
        for name in self.recipients:
            self.assertTrue(
                any(name.startswith(r) for r in NFR_P3_RECIPIENTS), f"unexpected recipient {name}"
            )

    def test_ac2_apple_sign_in_marked_ios_only(self):
        self.assertIn("Sign in with Apple (iOS only)", self.recipients)

    def test_ac2_data_section_lists_nfr_p1_items(self):
        text, _ = self.page.section("Data we hold")
        for item in [
            "Firebase UID",
            "display name, email and avatar URL",
            "delivery addresses, with coordinates",
            "orders",
            "wishlist",
            "reviews",
            "device push tokens",
            "preferences",
            "Guests have no server-side data",
            "Card data and tip purchases are never stored",
            "first name and last initial",
            "deletion marker",
        ]:
            self.assertIn(item, text)

    def test_ac2_retention_section_states_immediate_deletion_and_backup_ageing(self):
        # NFR-P5: immediate for database and Firebase Auth; backups age out.
        text, _ = self.page.section("Retention and backups")
        self.assertIn("Firebase Authentication immediately", text)
        self.assertIn("point-in-time restore keeps 7 days", text)
        self.assertIn("backup copies are kept for 30 days", text)
        self.assertIn("until they age out", text)

    def test_ac2_privacy_policy_linked_from_every_other_page(self):
        # NFR-P2: the policy is reachable from the public site.
        for name in ["index.html", "delete-account.html", "support.html"]:
            self.assertIn("privacy.html", hrefs(name), name)


class TestAC3SupportContact(unittest.TestCase):
    """AC-3 (FR-17.AC-10)."""

    def test_ac3_privacy_policy_contact_section_has_support_mailto(self):
        _, links = parse("privacy.html").section("Contact")
        self.assertIn(MAILTO, links)

    def test_ac3_support_page_main_content_has_support_mailto(self):
        source = (WEB / "support.html").read_text(encoding="utf-8")
        main = source.split("<main>", 1)[1].split("</main>", 1)[0]
        self.assertIn(f'href="{MAILTO}"', main)

    def test_ac3_every_page_footer_has_support_mailto(self):
        for name in ["index.html", "privacy.html", "delete-account.html", "support.html"]:
            source = (WEB / name).read_text(encoding="utf-8")
            footer = source.split("<footer>", 1)[1].split("</footer>", 1)[0]
            self.assertIn(f'href="{MAILTO}"', footer, name)

    def test_ac3_index_links_all_public_pages(self):
        for target in ["privacy.html", "delete-account.html", "support.html"]:
            self.assertIn(target, hrefs("index.html"))


if __name__ == "__main__":
    unittest.main()
