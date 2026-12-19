#!/usr/bin/env bash
# 用头像生成网页图标：assets/favicon.png（圆形、透明角）和
# assets/apple-touch-icon.png（iOS 主屏图标，方形）。
set -euo pipefail

cd "$(dirname "$0")/.."

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# 256×256 圆形遮罩
magick -size 256x256 xc:black -fill white -draw "circle 128,128 128,0" "$tmp/mask.png"

# 头像居中裁成正方形，再套圆形遮罩，最后缩到 128×128
magick assets/profile_picture.jpeg -resize 256x256^ -gravity center -extent 256x256 "$tmp/avatar.png"
magick "$tmp/avatar.png" "$tmp/mask.png" -alpha off -compose CopyOpacity -composite \
    -resize 128x128 assets/favicon.png

# iOS 主屏图标保持方形不透明，系统会自己切圆角
magick assets/profile_picture.jpeg -resize 180x180^ -gravity center -extent 180x180 \
    -strip assets/apple-touch-icon.png

echo "已生成 assets/favicon.png 和 assets/apple-touch-icon.png"
