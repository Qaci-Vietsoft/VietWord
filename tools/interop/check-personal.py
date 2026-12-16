"""Lists the names, ids and companies a set of .docx files carries, so none goes into the repo.

    python -X utf8 tools/interop/check-personal.py crates/vw-docx/tests/fixtures/interop

Exits with 1 when a file names anyone but the allowed test authors.
"""

import pathlib
import re
import sys
import zipfile

ALLOWED = {"VietSoft QA", "QA", "Người góp ý", "VietWord", "None", ""}
PATTERNS = [
    r'(?:w:author|w15:author|w15:userId|w:initials|w15:providerId)="([^"]*)"',
    r"<dc:creator>(.*?)<",
    r"<cp:lastModifiedBy>(.*?)<",
    r"<Company>(.*?)<",
    r"<Manager>(.*?)<",
]


def main(root: str) -> int:
    bad = 0
    for f in sorted(pathlib.Path(root).rglob("*.docx")):
        with zipfile.ZipFile(f) as z:
            for name in z.namelist():
                try:
                    text = z.read(name).decode("utf-8")
                except UnicodeDecodeError:
                    continue
                found = {m for p in PATTERNS for m in re.findall(p, text)}
                extra = found - ALLOWED
                if extra:
                    bad += 1
                    print(f"{f.name} {name}: {len(extra)} tên hoặc mã lạ")
    print("Không thấy thông tin cá nhân." if bad == 0 else f"{bad} phần có thông tin lạ.")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
