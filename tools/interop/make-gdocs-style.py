"""Makes a .docx laid out the way Google Docs exports one (File > Download > Microsoft Word),
for the interop corpus. There is no Google account on the build machine, so the package is
written by hand from what Google Docs exports look like; content is our own.

    python -X utf8 tools/interop/make-gdocs-style.py

What it copies from Google Docs exports:
- no `w14:paraId`, `w:rsid*="00000000"` on runs, `<w:rtl w:val="0"/>` in every run,
- headings as `Heading1`..`Heading3`, `Title` and `Subtitle` styles, Arial 11 as Normal,
- table widths with a decimal point (`w:w="9360.0"`), cell margins in `w:tcMar`,
- bullets "●", "○", "■" with `w:ind w:left="720" w:hanging="360"`, decimal lists "%1.",
- links coloured `1155cc` and underlined by direct formatting,
- pictures as `wp:inline` with `distT="114300"` and an empty `a:srcRect`,
- `_heading=h.…` bookmarks on headings, Letter paper with 1 inch margins,
- suggestions as `w:ins` and `w:del`, comments with an empty `w:initials`.
"""

import pathlib
import struct
import zipfile
import zlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "crates/vw-docx/tests/fixtures/interop/google/google-docs-ke-hoach.docx"

NS = (
    'xmlns:wpc="http://schemas.microsoft.com/office/word/2010/wordprocessingCanvas" '
    'xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" '
    'xmlns:o="urn:schemas-microsoft-com:office:office" '
    'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" '
    'xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math" '
    'xmlns:v="urn:schemas-microsoft-com:vml" '
    'xmlns:wp14="http://schemas.microsoft.com/office/word/2010/wordprocessingDrawing" '
    'xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" '
    'xmlns:w10="urn:schemas-microsoft-com:office:word" '
    'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" '
    'xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml" '
    'xmlns:wpg="http://schemas.microsoft.com/office/word/2010/wordprocessingGroup" '
    'xmlns:wpi="http://schemas.microsoft.com/office/word/2010/wordprocessingInk" '
    'xmlns:wne="http://schemas.microsoft.com/office/word/2006/wordml" '
    'xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape" '
    'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
    'xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture" '
    'mc:Ignorable="w14 wp14"'
)

RSID = 'w:rsidDel="00000000" w:rsidR="00000000" w:rsidRPr="00000000"'


def png(w: int, h: int) -> bytes:
    """A small blue-and-white PNG, without any imaging library."""
    rows = []
    for y in range(h):
        row = bytearray([0])
        for x in range(w):
            edge = x < 4 or y < 4 or x >= w - 4 or y >= h - 4
            inside = (x - w // 2) ** 2 + (y - h // 2) ** 2 < (h // 4) ** 2
            row += bytes((35, 84, 206) if edge or inside else (255, 255, 255))
        rows.append(bytes(row))
    raw = zlib.compress(b"".join(rows), 9)

    def chunk(kind: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    ihdr = struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", raw) + chunk(b"IEND", b"")


def esc(s: str) -> str:
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def run(text: str, props: str = "") -> str:
    return (
        f'<w:r {RSID}><w:rPr>{props}<w:rtl w:val="0"/></w:rPr>'
        f'<w:t xml:space="preserve">{esc(text)}</w:t></w:r>'
    )


def para(runs: str, ppr: str = "", style: str | None = None, bookmark: int | None = None) -> str:
    s = f'<w:pStyle w:val="{style}"/>' if style else ""
    mark = ""
    if bookmark is not None:
        mark = (
            f'<w:bookmarkStart w:colFirst="0" w:colLast="0" w:name="_heading=h.{bookmark:06x}" '
            f'w:id="{bookmark}"/><w:bookmarkEnd w:id="{bookmark}"/>'
        )
    return f"<w:p><w:pPr>{s}{ppr}<w:rPr/></w:pPr>{mark}{runs}</w:p>"


SPACING = '<w:spacing w:after="0" w:before="0" w:line="276" w:lineRule="auto"/>'


def list_item(text: str, num: int, level: int = 0) -> str:
    ppr = (
        f'<w:numPr><w:ilvl w:val="{level}"/><w:numId w:val="{num}"/></w:numPr>'
        f'<w:ind w:left="{720 * (level + 1)}" w:hanging="360"/>{SPACING}'
    )
    return para(run(text), ppr)


def cell(text: str, header: bool = False) -> str:
    shade = '<w:shd w:fill="cfe2f3" w:val="clear"/>' if header else '<w:shd w:fill="auto" w:val="clear"/>'
    props = "<w:b w:val=\"1\"/>" if header else ""
    return (
        '<w:tc><w:tcPr>' + shade +
        '<w:tcMar><w:top w:w="100.0" w:type="dxa"/><w:left w:w="100.0" w:type="dxa"/>'
        '<w:bottom w:w="100.0" w:type="dxa"/><w:right w:w="100.0" w:type="dxa"/></w:tcMar>'
        '<w:vAlign w:val="top"/></w:tcPr>'
        + para(run(text, props), '<w:widowControl w:val="0"/><w:spacing w:line="240" w:lineRule="auto"/>')
        + "</w:tc>"
    )


def table(rows: list[list[str]]) -> str:
    grid = "".join('<w:gridCol w:w="3120"/>' for _ in rows[0])
    body = "".join(
        '<w:tr><w:trPr><w:cantSplit w:val="0"/><w:tblHeader w:val="0"/></w:trPr>'
        + "".join(cell(t, r == 0) for t in row)
        + "</w:tr>"
        for r, row in enumerate(rows)
    )
    return (
        '<w:tbl><w:tblPr><w:tblStyle w:val="Table1"/><w:tblW w:w="9360.0" w:type="dxa"/>'
        '<w:jc w:val="left"/><w:tblInd w:w="0.0" w:type="dxa"/><w:tblLayout w:type="fixed"/>'
        '<w:tblLook w:val="0600"/></w:tblPr>'
        f"<w:tblGrid>{grid}</w:tblGrid>{body}</w:tbl>"
    )


def picture(rid: str, cx: int, cy: int) -> str:
    return (
        f'<w:r {RSID}><w:rPr><w:rtl w:val="0"/></w:rPr><w:drawing>'
        '<wp:inline distB="114300" distT="114300" distL="114300" distR="114300">'
        f'<wp:extent cx="{cx}" cy="{cy}"/><wp:effectExtent b="0" l="0" r="0" t="0"/>'
        '<wp:docPr id="1" name="image1.png"/>'
        '<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture">'
        '<pic:pic><pic:nvPicPr><pic:cNvPr id="0" name="image1.png"/>'
        '<pic:cNvPicPr preferRelativeResize="0"/></pic:nvPicPr>'
        f'<pic:blipFill><a:blip r:embed="{rid}"/><a:srcRect b="0" l="0" r="0" t="0"/>'
        '<a:stretch><a:fillRect/></a:stretch></pic:blipFill>'
        f'<pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm>'
        '<a:prstGeom prst="rect"/><a:ln/></pic:spPr></pic:pic></a:graphicData></a:graphic>'
        "</wp:inline></w:drawing></w:r>"
    )


LINK = '<w:color w:val="1155cc"/><w:u w:val="single"/>'
NFD = "Ghi chú dán từ web: Trường Đại học Bách khoa Đà Nẵng."

body = "".join(
    [
        para(run("Kế hoạch hoạt động câu lạc bộ"), '<w:spacing w:after="60" w:before="0"/>', "Title", 1),
        para(run("Học kỳ Xuân 2027"), '<w:spacing w:after="320" w:before="0"/>', "Subtitle", 2),
        para(run("1. Mục tiêu"), '<w:keepNext w:val="0"/><w:keepLines w:val="0"/><w:spacing w:after="120" w:before="400" w:line="276" w:lineRule="auto"/>', "Heading1", 3),
        para(
            run("Câu lạc bộ lập trình tổ chức ")
            + run("bốn buổi chia sẻ", '<w:b w:val="1"/>')
            + run(" và ")
            + run("một cuộc thi nhỏ", '<w:i w:val="1"/>')
            + run(" cho tân sinh viên. Đăng ký tại ")
            + f'<w:hyperlink r:id="rId9">{run("biểu mẫu đăng ký", LINK)}</w:hyperlink>'
            + run(".")
            + f'<w:r {RSID}><w:rPr><w:vertAlign w:val="superscript"/><w:rtl w:val="0"/></w:rPr>'
            '<w:footnoteReference w:customMarkFollows="0" w:id="0"/></w:r>',
            SPACING,
        ),
        para(run("Các hoạt động chính:"), SPACING),
        list_item("Chia sẻ về Git và GitHub", 1),
        list_item("Viết ứng dụng đầu tiên", 1),
        list_item("Bài tập ở nhà", 1, 1),
        list_item("Cuộc thi lập trình", 1),
        para(run("2. Lịch dự kiến"), '<w:keepNext w:val="0"/><w:keepLines w:val="0"/><w:spacing w:after="120" w:before="400" w:line="276" w:lineRule="auto"/>', "Heading1", 4),
        table([
            ["Tuần", "Nội dung", "Người phụ trách"],
            ["1", "Git cơ bản", "Ban chuyên môn"],
            ["3", "Ứng dụng đầu tiên", "Ban chuyên môn"],
        ]),
        para(run("Thứ tự ưu tiên:"), SPACING),
        list_item("Giữ chân thành viên mới", 2),
        list_item("Tăng số buổi thực hành", 2),
        para(run("3. Hình ảnh"), '<w:keepNext w:val="0"/><w:keepLines w:val="0"/><w:spacing w:after="120" w:before="400" w:line="276" w:lineRule="auto"/>', "Heading1", 5),
        para(picture("rId10", 2743200, 1371600), '<w:jc w:val="center"/>' + SPACING),
        para(
            run("Ngân sách dự kiến ")
            + '<w:del w:id="1" w:author="Người góp ý" w:date="2026-12-10T08:00:00Z">'
            f'<w:r {RSID}><w:rPr><w:rtl w:val="0"/></w:rPr><w:delText xml:space="preserve">2 triệu</w:delText></w:r></w:del>'
            + '<w:ins w:id="2" w:author="Người góp ý" w:date="2026-12-10T08:00:00Z">'
            + run("3 triệu đồng")
            + "</w:ins>"
            + run(" cho cả học kỳ."),
            SPACING,
        ),
        para(
            '<w:commentRangeStart w:id="0"/>' + run("Cần xin xác nhận của khoa.") + '<w:commentRangeEnd w:id="0"/>'
            f'<w:r {RSID}><w:rPr><w:rtl w:val="0"/></w:rPr><w:commentReference w:id="0"/></w:r>',
            SPACING,
        ),
        para(f'<w:r {RSID}><w:rPr><w:rtl w:val="0"/></w:rPr><w:br w:type="page"/></w:r>', SPACING),
        para(run(NFD.encode("utf-8").decode("utf-8")), SPACING),
        '<w:sectPr><w:pgSz w:h="15840" w:w="12240" w:orient="portrait"/>'
        '<w:pgMar w:bottom="1440" w:top="1440" w:left="1440" w:right="1440" w:header="720" w:footer="720"/>'
        '<w:pgNumType w:start="1"/></w:sectPr>',
    ]
)

import unicodedata  # noqa: E402

body = body.replace(NFD, unicodedata.normalize("NFD", NFD))

DOCUMENT = f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:document {NS}><w:body>{body}</w:body></w:document>'


def level(i: int, fmt: str, text: str) -> str:
    return (
        f'<w:lvl w:ilvl="{i}"><w:start w:val="1"/><w:numFmt w:val="{fmt}"/>'
        f'<w:lvlText w:val="{text}"/><w:lvlJc w:val="left"/>'
        f'<w:pPr><w:ind w:left="{720 * (i + 1)}" w:hanging="360"/></w:pPr>'
        '<w:rPr><w:u w:val="none"/></w:rPr></w:lvl>'
    )


bullets = "".join(level(i, "bullet", "●○■"[i % 3]) for i in range(9))
decimals = "".join(level(i, ["decimal", "lowerLetter", "lowerRoman"][i % 3], f"%{i + 1}.") for i in range(9))
NUMBERING = (
    f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:numbering {NS}>'
    f'<w:abstractNum w:abstractNumId="1">{bullets}</w:abstractNum>'
    f'<w:abstractNum w:abstractNumId="2">{decimals}</w:abstractNum>'
    '<w:num w:numId="1"><w:abstractNumId w:val="1"/></w:num>'
    '<w:num w:numId="2"><w:abstractNumId w:val="2"/></w:num></w:numbering>'
)


def style(sid: str, name: str, size: int, extra: str = "") -> str:
    return (
        f'<w:style w:type="paragraph" w:styleId="{sid}"><w:name w:val="{name}"/>'
        f'<w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:pPr>{extra}</w:pPr>'
        f'<w:rPr><w:sz w:val="{size}"/><w:szCs w:val="{size}"/></w:rPr></w:style>'
    )


STYLES = (
    f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:styles {NS}>'
    '<w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Arial" w:cs="Arial" w:eastAsia="Arial" w:hAnsi="Arial"/>'
    '<w:sz w:val="22"/><w:szCs w:val="22"/><w:lang w:val="en"/></w:rPr></w:rPrDefault>'
    '<w:pPrDefault><w:pPr><w:spacing w:line="276" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults>'
    '<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="normal"/><w:qFormat w:val="1"/></w:style>'
    + style("Heading1", "heading 1", 40, '<w:keepNext w:val="1"/><w:spacing w:after="120" w:before="400"/>')
    + style("Heading2", "heading 2", 32, '<w:keepNext w:val="1"/><w:spacing w:after="120" w:before="360"/>')
    + style("Heading3", "heading 3", 28, '<w:keepNext w:val="1"/><w:spacing w:after="80" w:before="320"/>')
    + style("Title", "Title", 52, '<w:keepNext w:val="1"/><w:spacing w:after="60"/>')
    + style("Subtitle", "Subtitle", 30, '<w:keepNext w:val="1"/><w:spacing w:after="320"/>')
    + '<w:style w:type="table" w:styleId="Table1"><w:basedOn w:val="TableNormal"/>'
    '<w:tblPr><w:tblStyleRowBandSize w:val="1"/><w:tblStyleColBandSize w:val="1"/>'
    '<w:tblBorders><w:top w:color="000000" w:space="0" w:sz="8" w:val="single"/>'
    '<w:left w:color="000000" w:space="0" w:sz="8" w:val="single"/>'
    '<w:bottom w:color="000000" w:space="0" w:sz="8" w:val="single"/>'
    '<w:right w:color="000000" w:space="0" w:sz="8" w:val="single"/>'
    '<w:insideH w:color="000000" w:space="0" w:sz="8" w:val="single"/>'
    '<w:insideV w:color="000000" w:space="0" w:sz="8" w:val="single"/></w:tblBorders>'
    '<w:tblLayout w:type="fixed"/><w:tblCellMar><w:top w:w="100.0" w:type="dxa"/>'
    '<w:left w:w="100.0" w:type="dxa"/><w:bottom w:w="100.0" w:type="dxa"/>'
    '<w:right w:w="100.0" w:type="dxa"/></w:tblCellMar></w:tblPr></w:style>'
    "</w:styles>"
)

FOOTNOTES = (
    f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:footnotes {NS}>'
    '<w:footnote w:id="-1" w:type="separator"><w:p><w:r><w:separator/></w:r></w:p></w:footnote>'
    '<w:footnote w:id="0"><w:p><w:pPr><w:spacing w:after="0" w:line="240" w:lineRule="auto"/></w:pPr>'
    f'<w:r {RSID}><w:rPr><w:vertAlign w:val="superscript"/></w:rPr><w:footnoteRef/></w:r>'
    + run(" Biểu mẫu mở tới hết ngày 15 tháng 1 năm 2027.", '<w:sz w:val="20"/>')
    + "</w:p></w:footnote></w:footnotes>"
)

COMMENTS = (
    f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:comments {NS}>'
    '<w:comment w:author="Người góp ý" w:id="0" w:date="2026-12-10T08:05:00Z" w:initials="">'
    '<w:p><w:pPr><w:spacing w:after="0" w:before="0" w:line="240" w:lineRule="auto"/></w:pPr>'
    + run("Đã gửi email cho văn phòng khoa.")
    + "</w:p></w:comment></w:comments>"
)

SETTINGS = (
    f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:settings {NS}>'
    '<w:displayBackgroundShape w:val="1"/><w:defaultTabStop w:val="720"/>'
    '<w:compat><w:compatSetting w:val="15" w:name="compatibilityMode" w:uri="http://schemas.microsoft.com/office/word"/></w:compat>'
    "</w:settings>"
)

FONTS = (
    f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:fonts {NS}>'
    '<w:font w:name="Arial"><w:altName w:val="Arial"/></w:font></w:fonts>'
)

RELS = (
    '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
    '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
    '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings" Target="settings.xml"/>'
    '<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/fontTable" Target="fontTable.xml"/>'
    '<Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering" Target="numbering.xml"/>'
    '<Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>'
    '<Relationship Id="rId5" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footnotes" Target="footnotes.xml"/>'
    '<Relationship Id="rId6" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments" Target="comments.xml"/>'
    '<Relationship Id="rId9" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://forms.example.edu.vn/clb" TargetMode="External"/>'
    '<Relationship Id="rId10" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/image1.png"/>'
    "</Relationships>"
)

PKG_RELS = (
    '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
    '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
    '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>'
    "</Relationships>"
)

TYPES = (
    '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
    '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
    '<Default ContentType="image/png" Extension="png"/>'
    '<Default ContentType="application/xml" Extension="xml"/>'
    '<Default ContentType="application/vnd.openxmlformats-package.relationships+xml" Extension="rels"/>'
    '<Override ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml" PartName="/word/document.xml"/>'
    '<Override ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml" PartName="/word/settings.xml"/>'
    '<Override ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.fontTable+xml" PartName="/word/fontTable.xml"/>'
    '<Override ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml" PartName="/word/numbering.xml"/>'
    '<Override ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml" PartName="/word/styles.xml"/>'
    '<Override ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.footnotes+xml" PartName="/word/footnotes.xml"/>'
    '<Override ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml" PartName="/word/comments.xml"/>'
    "</Types>"
)


def main() -> None:
    OUT.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(OUT, "w", zipfile.ZIP_DEFLATED) as z:
        for name, data in [
            ("[Content_Types].xml", TYPES),
            ("_rels/.rels", PKG_RELS),
            ("word/document.xml", DOCUMENT),
            ("word/_rels/document.xml.rels", RELS),
            ("word/styles.xml", STYLES),
            ("word/numbering.xml", NUMBERING),
            ("word/footnotes.xml", FOOTNOTES),
            ("word/comments.xml", COMMENTS),
            ("word/settings.xml", SETTINGS),
            ("word/fontTable.xml", FONTS),
        ]:
            info = zipfile.ZipInfo(name, (2026, 12, 10, 8, 0, 0))
            z.writestr(info, data.encode("utf-8"), zipfile.ZIP_DEFLATED)
        info = zipfile.ZipInfo("word/media/image1.png", (2026, 12, 10, 8, 0, 0))
        z.writestr(info, png(240, 120), zipfile.ZIP_DEFLATED)
    print(f"Đã tạo {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
