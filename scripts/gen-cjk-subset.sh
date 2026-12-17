#!/usr/bin/env bash
#
# 重新生成 Web 端内置的中文字体子集：Noto Sans CJK SC 的 GB2312 子集。
#
# 依赖：
#   - python3 + fonttools（pip install fonttools）
#   - 系统里的 Noto Sans CJK（Arch: pacman -S noto-fonts-cjk）
#
# 用法：scripts/gen-cjk-subset.sh
# 生成结果：assets/fonts/NotoSansSC-Regular-gb2312.otf（约 3 MB）
#
# 需要显示 GB2312 之外的生僻字时，改下面的字符集（例如把 U+4E00-9FFF 全量放进去，
# 或直接把自定义文本文件喂给 pyftsubset 的 --text-file）。
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SRC="${SRC:-/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc}"
OUT="$ROOT/assets/fonts/NotoSansSC-Regular-gb2312.otf"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

# TTC 里第 3 个字体是 Noto Sans CJK SC Regular（0=JP, 1=KR, 2=SC）
FACE_INDEX="${FACE_INDEX:-2}"

python3 - "$TMP/charset.txt" <<'PY'
import sys

chars = set()

# GB2312 能编码的全部字符：6763 个汉字 + 682 个符号（含中文标点、全角字符等）
for hi in range(0xA1, 0xF8):
    for lo in range(0xA1, 0xFF):
        try:
            chars.add(bytes([hi, lo]).decode("gb2312"))
        except UnicodeDecodeError:
            pass

chars.update(chr(c) for c in range(0x20, 0x7F))  # ASCII
chars.update("\u00a0\u00b7\u2013\u2014\u2018\u2019\u201c\u201d\u2026\u2030\u203b\u2190\u2192\u25a0\u25cf")
chars.update(chr(c) for c in range(0x3000, 0x3040))  # CJK 标点
chars.update(chr(c) for c in range(0xFF01, 0xFF5F))  # 全角字符

with open(sys.argv[1], "w", encoding="utf-8") as f:
    f.write("".join(sorted(chars)))
PY

python3 -m fontTools.subset "$SRC" \
    --font-number="$FACE_INDEX" \
    --text-file="$TMP/charset.txt" \
    --output-file="$OUT" \
    --layout-features='*' \
    --desubroutinize \
    --no-hinting \
    --drop-tables+=DSIG

echo "已生成 $OUT（$(du -h "$OUT" | cut -f1)）"
