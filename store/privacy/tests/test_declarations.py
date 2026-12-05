"""Checks the store privacy declarations and the processing record (story 13.2, T-1).

Each check is a function that returns a list of problems, so the I/O matrix
scenarios (recipient drift, empty cell, tips declared, forbidden category) are
tested both on the real documents (no problems) and on mutated copies (the
check reports the problem).
"""

import re
import unittest
from html.parser import HTMLParser
from pathlib import Path

PRIVACY = Path(__file__).resolve().parent.parent
REPO = PRIVACY.parent.parent
APPLE = PRIVACY / "apple-privacy-label.md"
PLAY = PRIVACY / "play-data-safety.md"
RECORD = PRIVACY / "processing-record.md"
POLICY = REPO / "web" / "privacy.html"

# NFR-P1: the only server-side personal data a declaration may map to.
NFR_P1 = {
    "Firebase UID",
    "display name",
    "email",
    "avatar URL",
    "delivery addresses",
    "orders",
    "wishlist",
    "reviews",
    "device push tokens",
    "preferences",
}

# NFR-P3: every system that receives personal data.
NFR_P3 = [
    "Firebase Authentication",
    "Firebase Cloud Messaging",
    "Google Sign-In",
    "Facebook Login (Meta)",
    "Sign in with Apple",
    "Google Maps Geocoding",
    "Apple Push Notification service",
    "Microsoft Azure",
]

FORBIDDEN_TYPE = re.compile(
    r"(?i)analytic|advertis|crash|location|performance|diagnostic|product interaction|app interactions"
)
FORBIDDEN_PURPOSE = re.compile(r"(?i)analytic|advertis|marketing|tracking")
TIP = re.compile(r"(?i)\btips?\b")
PURCHASE_HISTORY = re.compile(r"(?i)purchase history")
BLANK = {"", "-", "—", "tbd", "n/a"}


# --- parsing -----------------------------------------------------------------


def sections(text):
    """Split markdown into {heading: body} on '## ' headings."""
    out, name = {}, ""
    for line in text.splitlines():
        if line.startswith("## "):
            name = line[3:].strip()
            out[name] = []
        else:
            out.setdefault(name, []).append(line)
    return {k: "\n".join(v) for k, v in out.items()}


def table(body):
    """Parse the first pipe table in body into a list of dicts keyed by header."""
    rows = [line.strip() for line in body.splitlines() if line.strip().startswith("|")]
    if len(rows) < 2:
        return []
    cells = [[c.strip() for c in row.strip("|").split("|")] for row in rows]
    header, data = cells[0], cells[2:]
    return [dict(zip(header, row + [""] * (len(header) - len(row)))) for row in data]


def section_table(text, heading):
    return table(sections(text).get(heading, ""))


def answers(text, heading):
    return {row["Question"]: row["Answer"] for row in section_table(text, heading)}


def answers_from(text, heading):
    return {row["Field"]: row["Value"] for row in section_table(text, heading)}


class _Recipients(HTMLParser):
    """Collects the first <td> of each <tr> (the recipient name)."""

    def __init__(self):
        super().__init__()
        self.names, self._in_tr, self._cell, self._buf = [], False, 0, None

    def handle_starttag(self, tag, attrs):
        if tag == "tr":
            self._in_tr, self._cell = True, 0
        elif tag == "td" and self._in_tr:
            self._cell += 1
            if self._cell == 1:
                self._buf = []

    def handle_endtag(self, tag):
        if tag == "td" and self._buf is not None:
            self.names.append(" ".join("".join(self._buf).split()))
            self._buf = None
        elif tag == "tr":
            self._in_tr = False

    def handle_data(self, data):
        if self._buf is not None:
            self._buf.append(data)


def policy_recipients(html):
    parser = _Recipients()
    parser.feed(html)
    parser.close()
    return parser.names


def read(path):
    return path.read_text(encoding="utf-8")


# --- checks (each returns a list of problems) --------------------------------


def check_record_rows(record_text, recipients):
    """Every recipient has a row whose cells are all filled in, with an assumed legal basis."""
    rows = section_table(record_text, "Processing activities")
    problems = []
    for name in recipients:
        match = [r for r in rows if name in r.get("System", "")]
        if not match:
            problems.append(f"no processing-record row for {name}")
    for row in rows:
        for col in ["System", "Data sent", "Purpose", "Legal basis", "Retention"]:
            if row.get(col, "").strip().lower() in BLANK:
                problems.append(f"empty {col!r} for {row.get('System') or '?'}")
        if "[ASSUMPTION]" not in row.get("Legal basis", ""):
            problems.append(f"legal basis not marked [ASSUMPTION] for {row.get('System')}")
    return problems


def check_declarations(text, collected_col="Collected"):
    """Collected types map to NFR-P1, avoid forbidden categories, never declare tips."""
    rows = section_table(text, "Data types")
    problems = [] if rows else ["no data types table"]
    for row in rows:
        label = " / ".join(row.get(k, "") for k in ("Category", "Data type") if row.get(k))
        collected = row.get(collected_col, "").lower().startswith("yes") or row.get(
            "Shared", ""
        ).lower().startswith("yes")
        whole = " ".join(row.values())
        if collected:
            items = {i.strip() for i in row.get("NFR-P1 item", "").split(",")}
            if not items <= NFR_P1:
                problems.append(f"{label}: {sorted(items - NFR_P1)} not in NFR-P1")
            if FORBIDDEN_TYPE.search(row.get("Data type", "")):
                problems.append(f"{label}: forbidden data type declared")
            if TIP.search(whole):
                problems.append(f"{label}: tips declared as collected")
        if FORBIDDEN_PURPOSE.search(row.get("Purposes", "")):
            problems.append(f"{label}: forbidden purpose")
        if row.get("Used for tracking", "No").lower() != "no":
            problems.append(f"{label}: used for tracking")
        if PURCHASE_HISTORY.search(row.get("Data type", "")) and TIP.search(whole):
            problems.append(f"{label}: tips in purchase history")
    return problems


def check_tracking_no(text, heading, key):
    for question, answer in answers(text, heading).items():
        if key in question.lower():
            return [] if answer.lower().startswith("no") else [f"{question}: {answer}"]
    return [f"no question about {key}"]


def check_audience(text, heading):
    answer = answers(text, heading).get("Target audience", "")
    return [] if answer.startswith("13+") else [f"target audience is {answer!r}, not 13+"]


# --- tests on the real documents ---------------------------------------------


class TestAC2ProcessingRecord(unittest.TestCase):
    def setUp(self):
        self.record = read(RECORD)
        self.recipients = policy_recipients(read(POLICY))

    def test_ac2_policy_has_the_eight_recipients(self):
        self.assertEqual(len(self.recipients), 8, self.recipients)

    def test_ac2_every_policy_recipient_has_a_complete_row(self):
        self.assertEqual(check_record_rows(self.record, self.recipients), [])

    def test_ac2_every_nfr_p3_system_has_a_complete_row(self):
        self.assertEqual(check_record_rows(self.record, NFR_P3), [])

    def test_ac2_no_row_without_a_policy_recipient(self):
        systems = [r["System"] for r in section_table(self.record, "Processing activities")]
        for system in systems:
            self.assertTrue(any(n in system for n in self.recipients), system)

    def test_ac2_retention_facts_match_policy(self):
        azure = [
            r for r in section_table(self.record, "Processing activities")
            if "Microsoft Azure" in r["System"]
        ][0]["Retention"]
        policy = read(POLICY)
        self.assertIn("point-in-time restore keeps 7 days", policy)
        self.assertIn("kept for 30 days", policy)
        for fact in ["Point-in-time restore: 7 days", "backups: 30 days", "Log Analytics: 30 days"]:
            self.assertIn(fact, azure)

    def test_ac2_systems_without_personal_data_listed(self):
        names = " ".join(
            r["System"] for r in section_table(self.record, "Systems that receive no personal data")
        )
        for name in ["Cloudflare R2", "App Check", "StoreKit", "Play Billing"]:
            self.assertIn(name, names)

    def test_ac2_backup_restore_open_question(self):
        self.assertIn("Restoring a database backup", sections(self.record)["Open questions"])

    def test_ac2_controller_section(self):
        fields = answers_from(self.record, "Controller")
        self.assertIn("Controller", fields)
        self.assertIn("13 and over", fields["Data subjects"])


class TestAC1StoreDeclarations(unittest.TestCase):
    def setUp(self):
        self.apple = read(APPLE)
        self.play = read(PLAY)

    def test_ac1_apple_types_subset_of_nfr_p1(self):
        self.assertEqual(check_declarations(self.apple), [])

    def test_ac1_play_types_subset_of_nfr_p1(self):
        self.assertEqual(check_declarations(self.play), [])

    def test_ac1_every_nfr_p1_item_declared(self):
        for text in (self.apple, self.play):
            declared = set()
            for row in section_table(text, "Data types"):
                if row["Collected"].lower().startswith("yes"):
                    declared |= {i.strip() for i in row["NFR-P1 item"].split(",")}
            self.assertEqual(declared, NFR_P1)

    def test_ac1_play_identity_shared_with_providers(self):
        rows = {r["Data type"]: r for r in section_table(self.play, "Data types")}
        for name in ["Name", "Email address", "User IDs"]:
            self.assertEqual(rows[name]["Shared"], "Yes", name)
            self.assertIn("Google Sign-In", rows[name]["Shared with"], name)
            self.assertIn("Facebook Login", rows[name]["Shared with"], name)

    def test_ac1_apple_identity_collected(self):
        rows = {r["Data type"]: r for r in section_table(self.apple, "Data types")}
        for name in ["Name (Contact Info)", "Email Address (Contact Info)", "User ID (Identifiers)"]:
            self.assertEqual(rows[name]["Collected"], "Yes", name)
            self.assertEqual(rows[name]["Linked to user"], "Yes", name)

    def test_ac1_tracking_no(self):
        self.assertEqual(check_tracking_no(self.apple, "Questions", "tracking"), [])
        self.assertEqual(check_tracking_no(self.play, "Overview", "tracking"), [])

    def test_ac1_tips_only_as_not_collected(self):
        for text in (self.apple, self.play):
            tip_rows = [r for r in section_table(text, "Data types") if TIP.search(r["Data type"])]
            self.assertTrue(tip_rows)
            for row in tip_rows:
                self.assertEqual(row["Collected"], "No", row["Data type"])


class TestAC3Audience(unittest.TestCase):
    def test_ac3_apple_audience_13_plus(self):
        text = read(APPLE)
        self.assertEqual(check_audience(text, "Questions"), [])
        self.assertTrue(answers(text, "Questions")["Is the app made for kids (Kids Category)?"].startswith("No"))

    def test_ac3_play_audience_13_plus(self):
        text = read(PLAY)
        self.assertEqual(check_audience(text, "Security practices and audience"), [])
        self.assertTrue(
            answers(text, "Security practices and audience")["Committed to the Play Families Policy"].startswith("No")
        )


# --- I/O matrix: the checks fail on bad input ---------------------------------


class TestIOMatrix(unittest.TestCase):
    def test_recipient_drift_names_the_missing_recipient(self):
        problems = check_record_rows(read(RECORD), ["Firebase Authentication", "New Vendor Ltd"])
        self.assertEqual(problems, ["no processing-record row for New Vendor Ltd"])

    def test_empty_cell_fails(self):
        record = read(RECORD)
        line = next(l for l in record.splitlines() if l.startswith("| Google Maps Geocoding |"))
        cells = line.split("|")
        cells[4] = " "  # Legal basis
        broken = record.replace(line, "|".join(cells))
        problems = check_record_rows(broken, NFR_P3)
        self.assertIn("empty 'Legal basis' for Google Maps Geocoding", problems)

    def test_tips_in_purchase_history_fails(self):
        apple = read(APPLE).replace(
            "Pretend orders, declared conservatively.", "Pretend orders and real tips."
        )
        problems = check_declarations(apple)
        self.assertTrue(any("tips in purchase history" in p for p in problems), problems)

    def test_tips_collected_fails(self):
        play = read(PLAY).replace(
            "| Financial info | Tips (Play Billing purchases) | No |",
            "| Financial info | Tips (Play Billing purchases) | Yes |",
        )
        problems = check_declarations(play)
        self.assertTrue(any("tips declared as collected" in p for p in problems), problems)

    def test_forbidden_category_fails(self):
        apple = read(APPLE).replace(
            "| Crash Data (Diagnostics) | No | No | No | None | none |",
            "| Crash Data (Diagnostics) | Yes | No | No | Analytics | none |",
        )
        problems = check_declarations(apple)
        self.assertTrue(any("forbidden data type" in p for p in problems), problems)
        self.assertTrue(any("forbidden purpose" in p for p in problems), problems)

    def test_shared_only_tips_fail(self):
        play = read(PLAY).replace(
            "| Tips (Play Billing purchases) | No | No |", "| Tips (Play Billing purchases) | No | Yes |"
        )
        self.assertTrue(any("tips declared" in p for p in check_declarations(play)))

    def test_location_declared_fails(self):
        play = read(PLAY).replace(
            "| Location | Precise location | No |", "| Location | Precise location | Yes |"
        )
        self.assertTrue(check_declarations(play))

    def test_tracking_yes_fails(self):
        apple = read(APPLE).replace(
            "| Do you or your third-party partners use data for tracking? | No.",
            "| Do you or your third-party partners use data for tracking? | Yes.",
        )
        self.assertTrue(check_tracking_no(apple, "Questions", "tracking"))
        apple_row = read(APPLE).replace(
            "| Name (Contact Info) | Yes | Yes | No |", "| Name (Contact Info) | Yes | Yes | Yes |"
        )
        self.assertTrue(any("used for tracking" in p for p in check_declarations(apple_row)))

    def test_item_outside_nfr_p1_fails(self):
        apple = read(APPLE).replace("| App Functionality | orders |", "| App Functionality | card number |")
        self.assertTrue(any("not in NFR-P1" in p for p in check_declarations(apple)))

    def test_audience_under_13_fails(self):
        play = read(PLAY).replace("| Target audience | 13+", "| Target audience | 5-12")
        self.assertTrue(check_audience(play, "Security practices and audience"))


if __name__ == "__main__":
    unittest.main()
