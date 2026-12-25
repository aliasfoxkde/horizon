"""Regression checks for the server panel's muted text contrast tokens."""

import re
import unittest
from pathlib import Path

CSS = Path(__file__).resolve().parents[1] / "crates/horizon-server/panel/panel.css"
COLOR = re.compile(
    r"#[0-9a-fA-F]{6}|rgba\(\s*\d+\s*,\s*\d+\s*,\s*\d+\s*,\s*[\d.]+\s*\)"
)
SRGB_LINEAR_THRESHOLD = 4.045e-2


def parse_color(value):
    if value.startswith("#"):
        return tuple(int(value[index : index + 2], 16) for index in (1, 3, 5)), 1.0
    channels = [part.strip() for part in value[5:-1].split(",")]
    return tuple(map(int, channels[:3])), float(channels[3])


def composite(foreground, background):
    (color, alpha), background = foreground, background[0]
    blended = tuple(
        round(front * alpha + back * (1 - alpha))
        for front, back in zip(color, background)
    )
    return blended, 1.0


def luminance(color):
    channels = []
    for value in color:
        channel = value / 255
        if channel <= SRGB_LINEAR_THRESHOLD:
            channels.append(channel / 12.92)
        else:
            channels.append(((channel + 0.055) / 1.055) ** 2.4)
    return 0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2]


def contrast(foreground, background):
    light, dark = sorted((luminance(foreground), luminance(background)), reverse=True)
    return (light + 0.05) / (dark + 0.05)


def declarations(block):
    return {
        name: parse_color(value)
        for name, value in re.findall(
            r"(--[\w-]+):\s*(" + COLOR.pattern + r")\s*;", block
        )
    }


def block_for(css, selector):
    match = re.search(
        r"^[ \t]*" + re.escape(selector) + r"\s*\{([^}]+)\}", css, re.MULTILINE
    )
    if not match:
        raise AssertionError(f"Missing CSS block for {selector}")
    return declarations(match.group(1))


def rules_for(css, selector):
    pattern = r"^[ \t]*" + re.escape(selector) + r"\s*\{([^}]+)\}"
    return [
        dict(re.findall(r"([\w-]+):\s*([^;]+);", match))
        for match in re.findall(pattern, css, re.MULTILINE)
    ]


class ServerPanelContrastTests(unittest.TestCase):
    def test_muted_text_tokens_meet_aaa_on_page_card_and_field_surfaces(self):
        css = CSS.read_text(encoding="utf-8")
        self.assertRegex(
            css,
            r"input::placeholder\s*\{\s*color:\s*var\(--ink-80\);\s*opacity:\s*1;\s*\}",
        )
        themes = {
            "dark": block_for(css, ":root"),
            "light preference": block_for(css, ':root:not([data-theme="dark"])'),
            "light override": block_for(css, ':root[data-theme="light"]'),
        }

        for name, tokens in themes.items():
            page = tokens["--page"]
            card = composite(tokens["--plate"], page)
            field = composite(tokens["--fill-field"], card)
            surfaces = {"page": page[0], "card": card[0], "field": field[0]}
            for token in ("--ink-45", "--ink-60", "--ink-80"):
                foreground = tokens[token][0]
                for surface, background in surfaces.items():
                    with self.subTest(theme=name, token=token, surface=surface):
                        self.assertGreaterEqual(contrast(foreground, background), 7.0)

    def test_interactive_targets_meet_aaa_enhanced_size(self):
        css = CSS.read_text(encoding="utf-8")
        for selector in (
            ".nav a",
            "button",
            "button.small",
            "button.icon",
            "input, select",
        ):
            rules = rules_for(css, selector)
            self.assertTrue(rules, f"Missing target-size rule for {selector}")
            for declarations_for_rule in rules:
                with self.subTest(
                    selector=selector, declarations=declarations_for_rule
                ):
                    self.assertGreaterEqual(
                        int(declarations_for_rule["height"].removesuffix("px")), 44
                    )
                    if selector == "button.icon":
                        self.assertGreaterEqual(
                            int(declarations_for_rule["width"].removesuffix("px")), 44
                        )

    def test_overview_grid_minimum_fits_narrow_content_widths(self):
        css = CSS.read_text(encoding="utf-8")
        self.assertRegex(
            css,
            r"\.grid-2\s*\{[^}]*grid-template-columns:\s*repeat\(auto-fit,\s*"
            r"minmax\(min\(100%,\s*320px\),\s*1fr\)\)",
        )


if __name__ == "__main__":
    unittest.main()
