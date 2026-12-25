"""Exercise the Markdown converter through its command-line interface."""

from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from docx import Document
from docx.enum.section import WD_ORIENT
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.oxml.ns import qn
from docx.shared import Pt
from PIL import Image


SCRIPT = Path(__file__).with_name("md2docx.py").resolve()


class MarkdownToDocxTests(unittest.TestCase):
    def setUp(self):
        self.folder = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.source = self.folder / "proposal.md"
        self.output = self.folder / "proposal.docx"

    def run_converter(self, markdown, *args):
        self.source.write_text(markdown, encoding="utf-8")
        return subprocess.run(
            [sys.executable, str(SCRIPT), str(self.source), "-o", str(self.output), *args],
            capture_output=True, text=True, encoding="utf-8", cwd=SCRIPT.parent,
        )

    def convert(self, markdown, *args):
        result = self.run_converter(markdown, *args)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stderr, "")
        return Document(self.output), result.stdout

    def assert_font(self, styled, element, name, size):
        self.assertEqual(styled.font.name, name)
        self.assertEqual(styled.font.size, Pt(size))
        for attribute in ("ascii", "hAnsi", "cs", "eastAsia"):
            self.assertEqual(element.rPr.rFonts.get(qn(f"w:{attribute}")), name)

    def test_page_and_body_font(self):
        doc, stdout = self.convert("Nội dung.")
        self.assertEqual(stdout, "md2docx: headings=0 paragraphs=1 tables=0 images=0\n")
        section = doc.sections[0]
        self.assertEqual(section.orientation, WD_ORIENT.PORTRAIT)
        self.assertAlmostEqual(section.page_width.cm, 21, delta=0.005)
        self.assertAlmostEqual(section.page_height.cm, 29.7, delta=0.005)
        for side in ("top", "bottom", "left", "right"):
            self.assertAlmostEqual(getattr(section, f"{side}_margin").cm, 2, delta=0.005)
        normal = doc.styles["Normal"]
        self.assert_font(normal, normal.element, "Times New Roman", 12)

    def test_headings(self):
        doc, _ = self.convert("# **Tiêu đề**\n## Dùng `lệnh`\n### [Tài liệu](https://example.org)")
        self.assertEqual([(p.style.name, p.text) for p in doc.paragraphs], [
            ("Title", "Tiêu đề"),
            ("Heading 1", "Dùng lệnh"),
            ("Heading 2", "Tài liệu (https://example.org)"),
        ])
        for paragraph in doc.paragraphs:
            for run in paragraph.runs:
                self.assertIsNone(run.bold)
                self.assertIsNone(run.font.name)

    def test_inline_formatting(self):
        doc, _ = self.convert("Lệnh `hpfn solve` chạy **nhanh**. [Tài liệu](https://example.org/a_(b)).")
        paragraph, = doc.paragraphs
        self.assertEqual(paragraph.text, "Lệnh hpfn solve chạy nhanh. Tài liệu (https://example.org/a_(b)).")
        self.assertEqual([run.text for run in paragraph.runs if run.bold], ["nhanh"])
        self.assertEqual([run.text for run in paragraph.runs if run.font.name == "Consolas"], ["hpfn solve"])

    def test_consecutive_lines(self):
        doc, _ = self.convert("Dòng một\n  dòng hai  \n \nĐoạn hai\nDòng cuối")
        self.assertEqual([p.text for p in doc.paragraphs], ["Dòng một dòng hai", "Đoạn hai Dòng cuối"])

    def test_bullets(self):
        doc, _ = self.convert("- Chạy **nhanh**\n- Dùng `hpfn`")
        self.assertEqual([(p.style.name, p.text) for p in doc.paragraphs], [
            ("List Bullet", "Chạy nhanh"), ("List Bullet", "Dùng hpfn"),
        ])
        self.assertTrue(doc.paragraphs[0].runs[-1].bold)
        self.assertEqual(doc.paragraphs[1].runs[-1].font.name, "Consolas")

    def test_numbered_items_keep_literal_numbers(self):
        doc, _ = self.convert("1. **Nghiệm an toàn.**\n12. Tiếp tục\n\n1. Bắt đầu lại")
        self.assertEqual([p.text for p in doc.paragraphs], ["1. Nghiệm an toàn.", "12. Tiếp tục", "1. Bắt đầu lại"])
        for paragraph in doc.paragraphs:
            self.assertEqual(paragraph.style.name, "Normal")
            self.assertAlmostEqual(paragraph.paragraph_format.left_indent.cm, 0.6, delta=0.005)
        self.assertTrue(doc.paragraphs[0].runs[-1].bold)

    def test_quotes(self):
        doc, _ = self.convert("> Một **trích dẫn** dùng `hpfn`.")
        paragraph, = doc.paragraphs
        self.assertEqual(paragraph.text, "Một trích dẫn dùng hpfn.")
        self.assertTrue(all(run.italic for run in paragraph.runs))
        self.assertEqual([run.text for run in paragraph.runs if run.bold], ["trích dẫn"])
        self.assertEqual([run.text for run in paragraph.runs if run.font.name == "Consolas"], ["hpfn"])

    def test_tables(self):
        doc, stdout = self.convert("| a | **b** |\n|---|---|\n| 1 | `x` |\n\nSau bảng.")
        table, = doc.tables
        self.assertEqual(table.style.name, "Table Grid")
        self.assertEqual((len(table.rows), len(table.columns)), (2, 2))
        self.assertEqual([[cell.text for cell in row.cells] for row in table.rows], [["a", "b"], ["1", "x"]])
        for cell in table.rows[0].cells:
            run, = cell.paragraphs[0].runs
            self.assertTrue(run.bold)
            self.assert_font(run, run._element, "Times New Roman", 10)
        code_run, = table.cell(1, 1).paragraphs[0].runs
        self.assert_font(code_run, code_run._element, "Consolas", 10)
        self.assertEqual([p.text for p in doc.paragraphs], ["Sau bảng."])
        self.assertEqual(stdout, "md2docx: headings=0 paragraphs=1 tables=1 images=0\n")

    def test_fenced_blocks(self):
        doc, _ = self.convert(
            "Trước.\n```mermaid\nflowchart TD\n![example](missing.svg)\n```\n"
            "```python\n  `literal` **code**\n\n# vẫn là mã\n```\nSau."
        )
        self.assertEqual([p.text for p in doc.paragraphs], [
            "Trước.", "  `literal` **code**", "", "# vẫn là mã", "Sau.",
        ])
        for paragraph in doc.paragraphs[1:-1]:
            run, = paragraph.runs
            self.assert_font(run, run._element, "Consolas", 9)

    def test_pictures_and_captions(self):
        assets = self.folder / "assets"
        assets.mkdir()
        rendered = self.folder / "rendered"
        rendered.mkdir()
        Image.new("RGB", (800, 200)).save(assets / "wide.png")
        Image.new("RGB", (200, 2000)).save(rendered / "tall.png")
        doc, _ = self.convert(
            "![Ảnh rộng](assets/wide.png)\n![Ảnh cao](assets/tall.svg)", "--png-dir", str(rendered),
        )
        wide, tall = doc.inline_shapes
        self.assertAlmostEqual(wide.width.cm, 17, delta=0.05)
        self.assertAlmostEqual(wide.height.cm, 4.25, delta=0.05)
        self.assertLessEqual(tall.height.cm, 22)
        self.assertAlmostEqual(tall.height.cm, 22, delta=0.05)
        self.assertAlmostEqual(tall.width.cm, 2.2, delta=0.05)
        self.assertEqual([p.text for p in doc.paragraphs], ["", "Ảnh rộng", "", "Ảnh cao"])
        for paragraph in doc.paragraphs:
            self.assertEqual(paragraph.alignment, WD_ALIGN_PARAGRAPH.CENTER)
        for caption in doc.paragraphs[1::2]:
            self.assertTrue(all(run.italic for run in caption.runs))

    def test_missing_pictures_write_nothing(self):
        Image.new("RGB", (20, 20)).save(self.folder / "present.png")
        result = self.run_converter(
            "![Hiện có](present.png)\n![Thiếu](assets/missing.svg)\n![Cũng thiếu](ảnh.jpg)",
            "--png-dir", str(self.folder),
        )
        self.assertEqual(result.returncode, 2, result.stderr)
        self.assertIn("assets/missing.svg", result.stderr)
        self.assertIn("ảnh.jpg", result.stderr)
        self.assertEqual(result.stdout, "")
        self.assertFalse(self.output.exists())

    def test_replacements_apply_in_order_before_parsing(self):
        doc, _ = self.convert(
            "đã kiểm tra trên máy", "--replace", "đã kiểm tra trên máy=đội đã đo",
            "--replace", "đội đã đo=## **Kết quả**",
        )
        paragraph, = doc.paragraphs
        self.assertEqual((paragraph.style.name, paragraph.text), ("Heading 1", "Kết quả"))


if __name__ == "__main__":
    unittest.main()
