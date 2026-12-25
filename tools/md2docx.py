"""Convert the proposal's Markdown blocks to a Word document."""

import argparse
from pathlib import Path
import re
import sys

from docx import Document
from docx.enum.section import WD_ORIENT
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.oxml import OxmlElement
from docx.oxml.ns import qn
from docx.shared import Cm, Pt, RGBColor
from PIL import Image


BODY_FONT = "Times New Roman"
CODE_FONT = "Consolas"
PAGE_WIDTH_CM = 21
MARGIN_CM = 2
MAX_IMAGE_HEIGHT_CM = 22

BLOCK = re.compile(
    r"(?P<heading>#{1,3}[ \t]+.+)|-[ \t]+(?P<bullet>.+)"
    r"|(?P<number>[0-9]+\.[ \t]+.+)|>[ \t]*(?P<quote>.*)"
    r"|(?P<image>!\[[^\]]*\]\(.+\))"
    r"|(?P<fence>`{3,}[^`]*)"
)
INLINE = re.compile(
    r"(?P<code>`[^`]+`)|(?P<bold>\*\*(?:`[^`]+`|(?!\*\*|`[^`]+`).)+\*\*)"
    r"|(?P<link>\[[^\]]*\]\((?:[^()]|\([^()]*\))*\))"
)
TABLE_DELIMITER = re.compile(r":?-+:?")


def table_cells(line):
    line = line.strip()
    if len(line) >= 2 and line.startswith("|") and line.endswith("|"):
        return [cell.strip() for cell in line[1:-1].split("|")]
    return []


def parse_blocks(markdown):
    """Yield the recognized blocks in document order."""
    lines = markdown.splitlines()
    pending = []
    index = 0
    while index < len(lines):
        line = lines[index].strip()
        index += 1
        match = BLOCK.fullmatch(line)
        header = table_cells(line)
        delimiter = table_cells(lines[index]) if header and index < len(lines) else []
        starts_table = bool(delimiter) and len(header) == len(delimiter) and all(
            TABLE_DELIMITER.fullmatch(cell) for cell in delimiter
        )
        if line and not match and not starts_table:
            pending.append(line)
            continue
        if pending:
            yield "paragraph", " ".join(pending)
            pending.clear()

        if starts_table:
            rows = [header]
            index += 1
            while index < len(lines) and (row := table_cells(lines[index])):
                rows.append(row)
                index += 1
            yield "table", rows
        elif match:
            kind = match.lastgroup
            value = match.group(kind)
            if kind == "fence":
                finish = index
                marker_width = len(value) - len(value.lstrip("`"))
                while finish < len(lines):
                    closing = lines[finish].strip()
                    if len(closing) >= marker_width and not closing.strip("`"):
                        break
                    finish += 1
                if value[marker_width:].strip().split()[:1] != ["mermaid"]:
                    for code_line in lines[index:finish]:
                        yield "code", code_line
                index = finish + 1
            elif kind == "image":
                alt, source = value[2:-1].split("](", 1)
                yield kind, (alt, source)
            else:
                yield kind, value
    if pending:
        yield "paragraph", " ".join(pending)


def inline_parts(text, bold=False):
    """Yield text segments and their bold and monospace flags."""
    end = 0
    for match in INLINE.finditer(text):
        if match.start() > end:
            yield text[end:match.start()], bold, False
        token = match.group()
        if match.lastgroup == "code":
            yield token[1:-1], bold, True
        elif match.lastgroup == "bold":
            yield from inline_parts(token[2:-2], bold=True)
        else:
            label, url = token[1:-1].split("](", 1)
            yield from inline_parts(label, bold=bold)
            yield f" ({url})", bold, False
        end = match.end()
    if end < len(text):
        yield text[end:], bold, False


def set_font(styled, name, size):
    font = styled.font
    font.name = name
    font.size = Pt(size)
    fonts = font._element.rPr.rFonts
    for attribute in ("cs", "eastAsia"):
        fonts.set(qn(f"w:{attribute}"), name)


def add_inline(paragraph, text, *, bold=False, italic=False, size=12):
    for text_part, is_bold, is_code in inline_parts(text, bold):
        run = paragraph.add_run(text_part)
        run.bold = is_bold
        run.italic = italic
        if is_code or size != 12:
            set_font(run, CODE_FONT if is_code else BODY_FONT, size)


def child(parent, tag, **attributes):
    element = OxmlElement(tag)
    for name, value in attributes.items():
        element.set(qn(f"w:{name}"), value)
    parent.append(element)
    return element


def add_table(document, rows):
    table = document.add_table(rows=len(rows), cols=len(rows[0]), style="Table Grid")
    # Word repeats the shaded header row on every page the table spans.
    child(table.rows[0]._tr.get_or_add_trPr(), "w:tblHeader", val="true")
    for index, (word_row, row) in enumerate(zip(table.rows, rows)):
        for cell, text in zip(word_row.cells, row):
            add_inline(cell.paragraphs[0], text, bold=index == 0, size=10)
            if index == 0:
                child(cell._element.get_or_add_tcPr(), "w:shd", val="clear", color="auto", fill="E7ECF2")


def add_picture(document, path, alt):
    with Image.open(path) as image:
        width, height = image.size
    scale = min((PAGE_WIDTH_CM - 2 * MARGIN_CM) / width, MAX_IMAGE_HEIGHT_CM / height)
    picture = document.add_paragraph()
    picture.alignment = WD_ALIGN_PARAGRAPH.CENTER
    picture.paragraph_format.keep_with_next = True
    picture.add_run().add_picture(str(path), width=Cm(scale * width), height=Cm(scale * height))
    caption = document.add_paragraph()
    caption.alignment = WD_ALIGN_PARAGRAPH.CENTER
    add_inline(caption, alt, italic=True)


def build_document(blocks, pictures):
    document = Document()
    section = document.sections[0]
    section.orientation = WD_ORIENT.PORTRAIT
    section.page_width = Cm(PAGE_WIDTH_CM)
    section.page_height = Cm(29.7)
    section.top_margin = section.bottom_margin = section.left_margin = section.right_margin = Cm(MARGIN_CM)
    set_font(document.styles["Normal"], BODY_FONT, 12)
    footer = section.footer.paragraphs[0]
    footer.alignment = WD_ALIGN_PARAGRAPH.CENTER
    page_number = footer.add_run()._r
    child(page_number, "w:fldChar", fldCharType="begin")
    child(page_number, "w:instrText").text = "PAGE"
    child(page_number, "w:fldChar", fldCharType="end")
    # Heading styles carry theme fonts, which win over a plain font name in Word.
    for name, size in (("Title", 16), ("Heading 1", 14), ("Heading 2", 13)):
        style = document.styles[name]
        set_font(style, BODY_FONT, size)
        style.font.bold = True
        style.font.color.rgb = RGBColor(0, 0, 0)
        fonts = style.font._element.rPr.rFonts
        for attribute in ("asciiTheme", "hAnsiTheme", "eastAsiaTheme", "cstheme"):
            fonts.attrib.pop(qn(f"w:{attribute}"), None)

    headings = 0
    for kind, value in blocks:
        if kind == "heading":
            marker, title = value.split(maxsplit=1)
            plain = "".join(part for part, _, _ in inline_parts(title))
            document.add_heading(plain, level=len(marker) - 1)
            headings += 1
        elif kind == "table":
            add_table(document, value)
        elif kind == "image":
            alt, source = value
            add_picture(document, pictures[source], alt)
        elif kind == "code":
            set_font(document.add_paragraph().add_run(value), CODE_FONT, 9)
        else:
            paragraph = document.add_paragraph(style="List Bullet" if kind == "bullet" else "Normal")
            if kind == "number":
                paragraph.paragraph_format.left_indent = Cm(0.6)
            # A table caption stays on the page of its table.
            paragraph.paragraph_format.keep_with_next = value.startswith("**Bảng ")
            add_inline(paragraph, value, italic=kind == "quote")
    return document, headings


def replacement(argument):
    old, separator, new = argument.partition("=")
    if not separator or not old:
        raise argparse.ArgumentTypeError("expected OLD=NEW with a nonempty OLD")
    return old, new


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path, help="Markdown source file")
    parser.add_argument("-o", "--output", type=Path, required=True, help="Word output file")
    parser.add_argument("--png-dir", type=Path, help="SVG replacement PNG folder (default: source folder)")
    parser.add_argument("--replace", action="append", type=replacement, default=[], metavar="OLD=NEW")
    args = parser.parse_args()

    try:
        markdown = args.input.read_text(encoding="utf-8-sig")
        for old, new in args.replace:
            markdown = markdown.replace(old, new)
        blocks = list(parse_blocks(markdown))

        # Resolve all images before building or writing the document.
        png_dir = args.png_dir if args.png_dir is not None else args.input.parent
        pictures = {}
        for kind, value in blocks:
            if kind == "image":
                _, source = value
                path = Path(source)
                pictures[source] = (
                    png_dir / path.with_suffix(".png").name
                    if path.suffix.lower() == ".svg" else args.input.parent / path
                )
        missing = [source for source, path in pictures.items() if not path.is_file()]
        if missing:
            for source in missing:
                print(f"md2docx: missing picture {source}", file=sys.stderr)
            return 2

        document, headings = build_document(blocks, pictures)
        document.save(args.output)
    except (OSError, UnicodeError) as error:
        print(f"md2docx: {error}", file=sys.stderr)
        return 1

    images = len(document.inline_shapes)
    paragraphs = len(document.paragraphs) - headings - images
    print(f"md2docx: headings={headings} paragraphs={paragraphs} tables={len(document.tables)} images={images}")
    return 0


if __name__ == "__main__":
    sys.stderr.reconfigure(encoding="utf-8")
    sys.exit(main())
