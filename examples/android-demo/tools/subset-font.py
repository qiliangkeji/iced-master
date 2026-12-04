"""Builds the embedded font subset used by the Android demo.

Android does not expose its system fonts through `fontdb`, so the application
has to ship a font. A full `Noto Sans SC` is ~18 MB; this script pins the
variable font to Regular and keeps only the GB2312 repertoire plus Latin and
common punctuation, which brings it down to ~2 MB.

Usage (needs `pip install fonttools` and a `NotoSansSC-VF.ttf`):

    python tools/subset-font.py path/to/NotoSansSC-VF.ttf
"""

import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
OUT = HERE / "assets" / "fonts" / "NotoSansSC-Regular.ttf"

UNICODES = ",".join(
    [
        "U+0020-007E",  # Basic Latin
        "U+00A0-00FF",  # Latin-1 Supplement
        "U+2000-206F",  # General Punctuation
        "U+2190-21FF",  # Arrows
        "U+2200-22FF",  # Mathematical Operators (minus sign, ...)
        "U+25A0-25FF",  # Geometric Shapes
        "U+2600-26FF",  # Miscellaneous Symbols
        "U+3000-303F",  # CJK Symbols and Punctuation
        "U+FF00-FFEF",  # Halfwidth and Fullwidth Forms
    ]
)


def gb2312_hanzi() -> str:
    chars = set()
    for high in range(0xB0, 0xF8):
        for low in range(0xA1, 0xFF):
            try:
                chars.add(bytes([high, low]).decode("gb2312"))
            except UnicodeDecodeError:
                continue
    return "".join(sorted(chars))


def main(source: str) -> None:
    work = HERE / "assets" / "fonts"
    work.mkdir(parents=True, exist_ok=True)

    text_file = work / "gb2312.txt"
    text_file.write_text(gb2312_hanzi(), encoding="utf-8")

    regular = work / "NotoSansSC-Regular.var.ttf"

    subprocess.run(
        [sys.executable, "-m", "fontTools.varLib.instancer", source, "wght=400", "-o", str(regular)],
        check=True,
    )

    subprocess.run(
        [
            sys.executable,
            "-m",
            "fontTools.subset",
            str(regular),
            f"--text-file={text_file}",
            f"--unicodes={UNICODES}",
            "--layout-features=kern,liga,vert,vrt2,palt,halt",
            "--name-IDs=*",
            "--name-languages=*",
            "--glyph-names",
            "--symbol-cmap",
            "--legacy-cmap",
            "--no-hinting",
            "--desubroutinize",
            f"--output-file={OUT}",
        ],
        check=True,
    )

    regular.unlink()
    print(f"{OUT} ({OUT.stat().st_size / 1024 / 1024:.1f} MB)")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else r"C:/Windows/Fonts/NotoSansSC-VF.ttf")
