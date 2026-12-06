# web

Static public pages for Simian: `privacy.html`, `delete-account.html`, `support.html` and `index.html`, with one local `styles.css`. No build step, scripts or external resources.

- Test: `python3 -m unittest discover -s web/tests -t web -v` (from the repo root).
- `support@simian.example` is a placeholder (RFC 2606 reserved domain). Replace it with the owner's real address on every page and in the tests (`SUPPORT` in `web/tests/test_pages.py`). The store listings (`store/listings/*.json`) and the app's About screen (`supportEmail` in `mobile/lib/features/settings/domain/info_links.dart`, story 10-3) carry the same address.
- Hosting and the final URLs are set up in story 12-2.
