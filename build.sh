#!/usr/bin/env bash
set -e

echo "[+] Checking for UPX..."

if ! command -v upx &> /dev/null; then
    echo "[!] UPX not found. Installing..."
    sudo pacman -S --noconfirm upx
else
    echo "[+] UPX already installed."
fi

echo "[+] Cleaning old builds..."
cargo clean

echo "[+] Building Windows GNU release..."
cargo build --release --target x86_64-pc-windows-gnu

EXE_PATH="target/x86_64-pc-windows-gnu/release/owo_lang.exe"

echo "[+] Stripping symbols..."
strip "$EXE_PATH"

echo "[+] Packing with UPX..."
upx --best --ultra-brute "$EXE_PATH"

echo "[✅ DONE] Final protected EXE is at:"
echo "$EXE_PATH"

