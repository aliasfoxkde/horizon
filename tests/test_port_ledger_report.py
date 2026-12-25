import ast
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


class PortLedgerReportTests(unittest.TestCase):
    def test_report_renders_ledger_data_without_html_parsing(self):
        source = (ROOT / "tools" / "port_ledger.py").read_text(encoding="utf-8")
        module = ast.parse(source)
        report = next(
            node.value
            for node in module.body
            if isinstance(node, ast.Assign)
            and any(isinstance(target, ast.Name) and target.id == "REPORT_HTML" for target in node.targets)
        )
        template = ast.literal_eval(report)

        self.assertNotIn(".innerHTML", template)
        self.assertIn("document.createElement(tag)", template)
        self.assertIn("el.textContent = String(text)", template)
        self.assertIn("Math.min(100, Math.max(0, percentage))", template)


if __name__ == "__main__":
    unittest.main()
