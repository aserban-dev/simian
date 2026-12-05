"""More acceptance-criterion checks for story 13.2 (T-1), added by Eufrosina (QA).

Covers what test_declarations.py leaves open: who identity data is shared with,
the tip rows' NFR-P4 wording, reverse recipient drift, missing [ASSUMPTION]
markers, the age groups behind "13+", and the compliance-register rows.
Each AC-specific check also gets a mutation test that shows it fails on bad input.
"""

import re
import unittest

from .test_declarations import (
    APPLE,
    NFR_P1,
    NFR_P3,
    PLAY,
    POLICY,
    PURCHASE_HISTORY,
    RECORD,
    REPO,
    TIP,
    answers,
    answers_from,
    check_audience,
    check_declarations,
    check_record_rows,
    policy_recipients,
    read,
    section_table,
)

REGISTER = REPO / "docs" / "compliance-register.md"
IDENTITY_PLAY = ["Name", "Email address", "User IDs"]
ANDROID_PROVIDERS = ["Google Sign-In", "Facebook Login (Meta)"]
UNDER_13 = re.compile(r"(?i)under 5|\b6-8\b|\b9-12\b|\b5 and under\b")


# --- extra checks (each returns a list of problems) ---------------------------


def check_play_sharing(play_text, recipients):
    """Identity is shared with both Android sign-in providers; every 'Shared with' is a policy recipient."""
    problems = []
    rows = {r["Data type"]: r for r in section_table(play_text, "Data types")}
    for name in IDENTITY_PLAY:
        row = rows.get(name)
        if row is None:
            problems.append(f"{name}: no row")
            continue
        if row["Shared"] != "Yes":
            problems.append(f"{name}: identity data not declared shared")
        for provider in ANDROID_PROVIDERS:
            if provider not in row["Shared with"]:
                problems.append(f"{name}: not shared with {provider}")
    for row in rows.values():
        shared_with = row.get("Shared with", "")
        if row.get("Shared") != "Yes":
            if shared_with != "None":
                problems.append(f"{row['Data type']}: not shared but names {shared_with!r}")
            continue
        if "Sign in with Apple" in shared_with:
            problems.append(f"{row['Data type']}: Sign in with Apple is iOS only")
        for name in (n.strip() for n in shared_with.split(", ")):
            if name not in recipients:
                problems.append(f"{row['Data type']}: {name!r} is not a policy recipient")
    return problems


def check_no_extra_rows(record_text, recipients):
    """Every processing-record row matches a policy recipient (reverse drift)."""
    rows = section_table(record_text, "Processing activities")
    return [
        f"record row {r['System']!r} not in the policy"
        for r in rows
        if not any(n in r["System"] for n in recipients)
    ]


def check_age_groups(play_text):
    answer = answers(play_text, "Security practices and audience").get("Target audience", "")
    return [f"under-13 age group in {answer!r}"] if UNDER_13.search(answer) else []


def register_rows(text):
    return {
        cells[1]: cells
        for cells in (
            [c.strip() for c in line.split("|")]
            for line in text.splitlines()
            if line.startswith("| CR-13.2-")
        )
    }


# --- AC-1 ---------------------------------------------------------------------


class TestAC1Sharing(unittest.TestCase):
    def setUp(self):
        self.play = read(PLAY)
        self.recipients = policy_recipients(read(POLICY))

    def test_ac1_play_identity_shared_only_with_policy_recipients(self):
        self.assertEqual(check_play_sharing(self.play, self.recipients), [])

    def test_ac1_play_identity_not_shared_fails(self):
        play = self.play.replace(
            "| Personal info | Email address | Yes | Yes | Google Sign-In, Facebook Login (Meta) |",
            "| Personal info | Email address | Yes | No | None |",
        )
        problems = check_play_sharing(play, self.recipients)
        self.assertIn("Email address: identity data not declared shared", problems)

    def test_ac1_play_sign_in_with_apple_fails(self):
        play = self.play.replace(
            "| Personal info | Name | Yes | Yes | Google Sign-In, Facebook Login (Meta) |",
            "| Personal info | Name | Yes | Yes | Google Sign-In, Facebook Login (Meta), Sign in with Apple |",
        )
        problems = check_play_sharing(play, self.recipients)
        self.assertIn("Name: Sign in with Apple is iOS only", problems)

    def test_ac1_play_unknown_recipient_fails(self):
        play = self.play.replace(
            "| Personal info | User IDs | Yes | Yes | Google Sign-In, Facebook Login (Meta) |",
            "| Personal info | User IDs | Yes | Yes | Google Sign-In, Facebook Login (Meta), Ad Network Inc |",
        )
        problems = check_play_sharing(play, self.recipients)
        self.assertIn("User IDs: 'Ad Network Inc' is not a policy recipient", problems)

    def test_ac1_apple_identity_from_providers_nfr_p6(self):
        rows = {r["Data type"]: r for r in section_table(read(APPLE), "Data types")}
        self.assertIn("NFR-P6", rows["User ID (Identifiers)"]["Notes"])
        for provider in ["Google", "Facebook", "Apple"]:
            self.assertIn(provider, rows["Name (Contact Info)"]["Notes"])

    def test_ac1_apple_tracking_answer_names_facebook_sdk_off(self):
        answer = answers(read(APPLE), "Questions")[
            "Do you or your third-party partners use data for tracking?"
        ]
        for fact in ["app-event logging", "advertiser-ID", "auto-init off", "NFR-P6"]:
            self.assertIn(fact, answer)


class TestAC1Tips(unittest.TestCase):
    def test_ac1_tip_rows_cite_nfr_p4_and_not_purchase_history(self):
        for path in (APPLE, PLAY):
            rows = [
                r for r in section_table(read(path), "Data types") if TIP.search(r["Data type"])
            ]
            self.assertEqual(len(rows), 1, path.name)
            notes = rows[0]["Notes"]
            self.assertIn("NFR-P4", notes, path.name)
            self.assertRegex(notes, PURCHASE_HISTORY, path.name)
            self.assertIn("never stored", notes, path.name)

    def test_ac1_purchase_history_rows_map_to_orders_only(self):
        for path in (APPLE, PLAY):
            rows = [
                r
                for r in section_table(read(path), "Data types")
                if PURCHASE_HISTORY.search(r["Data type"])
            ]
            self.assertEqual(len(rows), 1, path.name)
            self.assertEqual(rows[0]["NFR-P1 item"], "orders", path.name)
            self.assertNotRegex(" ".join(rows[0].values()), TIP, path.name)

    def test_ac1_missing_data_types_table_fails(self):
        apple = read(APPLE).replace("## Data types", "## Something else")
        self.assertEqual(check_declarations(apple), ["no data types table"])


# --- AC-2 ---------------------------------------------------------------------


class TestAC2Record(unittest.TestCase):
    def setUp(self):
        self.record = read(RECORD)
        self.recipients = policy_recipients(read(POLICY))

    def test_ac2_no_extra_rows(self):
        self.assertEqual(check_no_extra_rows(self.record, self.recipients), [])

    def test_ac2_extra_row_fails(self):
        extra = "| Stripe | Card | Payments | [ASSUMPTION] Art. 6(1)(b) | 1 year |"
        line = next(ln for ln in self.record.splitlines() if ln.startswith("| Microsoft Azure |"))
        record = self.record.replace(line, line + "\n" + extra)
        self.assertEqual(
            check_no_extra_rows(record, self.recipients), ["record row 'Stripe' not in the policy"]
        )

    def test_ac2_removed_nfr_p3_row_fails(self):
        line = next(
            ln for ln in self.record.splitlines() if ln.startswith("| Facebook Login (Meta) |")
        )
        record = self.record.replace(line + "\n", "")
        self.assertIn(
            "no processing-record row for Facebook Login (Meta)", check_record_rows(record, NFR_P3)
        )

    def test_ac2_legal_basis_without_assumption_fails(self):
        line = next(ln for ln in self.record.splitlines() if ln.startswith("| Google Sign-In |"))
        record = self.record.replace(line, line.replace("[ASSUMPTION] ", "", 1))
        self.assertIn(
            "legal basis not marked [ASSUMPTION] for Google Sign-In",
            check_record_rows(record, NFR_P3),
        )

    def test_ac2_data_never_processed_includes_tips_and_location(self):
        never = answers_from(self.record, "Controller")["Data never processed"]
        for item in ["tip purchases", "Card data", "device location", "analytics", "advertising"]:
            self.assertIn(item, never)

    def test_ac2_categories_list_every_nfr_p1_item(self):
        categories = answers_from(self.record, "Controller")["Categories of personal data"]
        self.assertIn("NFR-P1 only", categories)
        for item in NFR_P1:
            self.assertIn(item.split()[-1].rstrip("s"), categories, item)

    def test_ac2_status_awaits_veronel_and_owner(self):
        head = self.record.split("## Controller")[0]
        self.assertIn("Veronel (Security & Compliance)", head)
        self.assertIn("owner approves", head)

    def test_ac2_compliance_register_rows(self):
        rows = register_rows(read(REGISTER))
        self.assertEqual(sorted(rows), ["CR-13.2-1", "CR-13.2-2", "CR-13.2-3", "CR-13.2-4"])
        for cells in rows.values():
            self.assertIn("store/privacy/tests/test_declarations.py", " ".join(cells))
        self.assertIn("NFR-P3", rows["CR-13.2-1"][2])
        self.assertIn("NFR-P7", rows["CR-13.2-4"][2])


# --- AC-3 ---------------------------------------------------------------------


class TestAC3AudienceDetail(unittest.TestCase):
    def test_ac3_play_age_groups_13_and_over(self):
        play = read(PLAY)
        self.assertEqual(check_age_groups(play), [])
        answer = answers(play, "Security practices and audience")["Target audience"]
        for group in ["13-15", "16-17", "18 and over"]:
            self.assertIn(group, answer)
        self.assertTrue(
            answers(play, "Security practices and audience")["Appeals to children"].startswith("No")
        )

    def test_ac3_play_under_13_group_fails(self):
        play = read(PLAY).replace("target age groups 13-15", "target age groups 9-12, 13-15")
        self.assertTrue(check_age_groups(play))

    def test_ac3_missing_audience_answer_fails(self):
        apple = read(APPLE).replace("| Target audience |", "| Audience |")
        self.assertEqual(check_audience(apple, "Questions"), ["target audience is '', not 13+"])

    def test_ac3_record_and_policy_agree_on_13_and_over(self):
        subjects = answers_from(read(RECORD), "Controller")["Data subjects"]
        self.assertIn("aged 13 and over", subjects)
        self.assertIn("aged 13 and over", read(POLICY))


if __name__ == "__main__":
    unittest.main()
