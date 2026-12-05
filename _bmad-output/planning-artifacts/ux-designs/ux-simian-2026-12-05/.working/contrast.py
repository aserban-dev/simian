"""WCAG 2.x contrast check for the Simian palette (SM-6, NFR-A1). Run: python3 contrast.py"""

def lum(h):
    h = h.lstrip("#")
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    c = [x / 12.92 if x <= 0.03928 else ((x + 0.055) / 1.055) ** 2.4 for x in c]
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]

def ratio(a, b):
    la, lb = sorted((lum(a), lum(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)

THEMES = {
    "light": {
        "bg": ["#FFF8EE", "#FFFFFF", "#F4ECDF"],
        "text": {"ink-primary": "#231C16", "ink-secondary": "#5C5047", "primary": "#1D6B50",
                 "danger": "#B3261E", "price-sale": "#B3261E", "link": "#1D6B50"},
        "pairs": [("#FFFFFF", "#1D6B50", "on-primary/primary"), ("#231C16", "#F5C43A", "on-banana/banana"),
                  ("#FFFFFF", "#6A3FD0", "on-play/play-violet"), ("#231C16", "#FFB547", "on-play/play-tangerine"),
                  ("#FFFFFF", "#231C16", "on-tip/tip-action"), ("#231C16", "#FFE9B8", "ink/offline-banner"),
                  ("#FFFFFF", "#B3261E", "on-danger/danger")],
    },
    "dark": {
        "bg": ["#17130F", "#221D18", "#2C2620"],
        "text": {"ink-primary": "#F6EFE5", "ink-secondary": "#BFB2A4", "primary": "#74D3AF",
                 "danger": "#FFB4AB", "price-sale": "#FFB4AB", "link": "#74D3AF"},
        "pairs": [("#0B2A1E", "#74D3AF", "on-primary/primary"), ("#231C16", "#F5C43A", "on-banana/banana"),
                  ("#1B0F3A", "#B9A3FF", "on-play/play-violet"), ("#231C16", "#FFB547", "on-play/play-tangerine"),
                  ("#17130F", "#F6EFE5", "on-tip/tip-action"), ("#F6EFE5", "#4A3A14", "ink/offline-banner"),
                  ("#410E0B", "#FFB4AB", "on-danger/danger")],
    },
}

worst = 99
for name, t in THEMES.items():
    for bg in t["bg"]:
        for k, fg in t["text"].items():
            r = ratio(fg, bg)
            worst = min(worst, r)
            print(f"{name:5} {k:14} on {bg}: {r:5.2f} {'OK' if r >= 4.5 else 'FAIL'}")
    for fg, bg, label in t["pairs"]:
        r = ratio(fg, bg)
        worst = min(worst, r)
        print(f"{name:5} {label:28}: {r:5.2f} {'OK' if r >= 4.5 else 'FAIL'}")
print(f"worst {worst:.2f}")
