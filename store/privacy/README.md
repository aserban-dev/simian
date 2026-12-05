# Store privacy declarations

Story 13.2. The answers Simian gives the stores about personal data, and the GDPR record of processing. All of them must match NFR-P1 (the personal data the server really holds) and the published privacy policy `web/privacy.html`.

| File | What it is |
|---|---|
| `apple-privacy-label.md` | Answers for the App Privacy section of App Store Connect (data types, tracking, audience) |
| `play-data-safety.md` | Answers for the Data safety form and target audience in Play Console |
| `processing-record.md` | GDPR Art. 30 record: one row per system that receives personal data (NFR-P3), the systems that receive none, and open questions |
| `tests/test_declarations.py` | Checks the three files against NFR-P1, NFR-P3, NFR-P4, NFR-P6, NFR-P7 and the recipients in `web/privacy.html` (T-1) |
| `tests/test_ac_coverage.py` | Extra acceptance checks by Eufrosina (QA): who identity data is shared with, tip wording, reverse recipient drift, `[ASSUMPTION]` markers, age groups behind 13+, the CR-13.2 register rows (T-1) |

## Running the checks

From the repository root (Python 3 standard library only, no network):

```
python3 -m unittest discover -s store/privacy/tests -t store/privacy -v
```

The checks fail when a `web/privacy.html` recipient has no processing-record row, a processing-record cell is blank, tips are declared as collected or as purchase history, a declared type is outside NFR-P1, analytics, advertising, crash data or location is declared, tracking is not "No", or the target audience is not 13+.

## Rules when changing these files

- Change a declaration only together with the code and `web/privacy.html` change that makes it true, and run the checks.
- Tips (StoreKit / Play Billing) are never declared as collected or as purchase history (NFR-P4).
- Identity data (name, email, user ID) is declared shared with the sign-in providers in Play and collected in Apple (NFR-P6).
- Every legal basis stays marked [ASSUMPTION] until Veronel (Security & Compliance) has checked it and the owner has approved it.

## Owner steps

1. Have Veronel (Security & Compliance) check the three files, then approve the legal bases, the controller details and the assumptions listed in each file.
2. Decide the open question in `processing-record.md` (a backup restore could bring back a deleted account).
3. Enter `apple-privacy-label.md` in App Store Connect (App Privacy) and `play-data-safety.md` in Play Console (Data safety, Target audience and content), with the privacy policy URL from story 12-2.
4. Replace the placeholder `support@simian.example` and fill in the controller's legal name and address.
5. These checks are not yet run by the story gate or CI; adding the command above to the `sdlc-commands` block in `AGENTS.md` is an owner change.
