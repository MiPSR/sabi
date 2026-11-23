#!/usr/bin/env bash
set -uo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"
cd "$PROJECT_DIR"

BUILD_DIR="target/x86_64-unknown-uefi/release"
IMG="target/sabi-boot.img"
IMG_SIZE_MB=64

echo "[1/5] Building loader (UEFI)..."
cargo build -p loader --target x86_64-unknown-uefi --release || { echo "FAILED"; exit 1; }

echo "[2/5] Building kernel..."
cargo build -p kernel --target x86_64-unknown-none --release || { echo "FAILED"; exit 1; }

LOADER_EFI="$BUILD_DIR/loader.efi"
if [ ! -f "$LOADER_EFI" ]; then
    echo "ERROR: $LOADER_EFI not found after build"
    exit 1
fi

echo "[3/5] Creating FAT32 disk image..."
rm -f "$IMG"
dd if=/dev/zero of="$IMG" bs=1M count=$IMG_SIZE_MB 2>/dev/null
mkfs.fat -F 32 "$IMG" || { echo "FAILED (install dosfstools?)"; exit 1; }

echo "[4/5] Installing loader as EFI/BOOT/BOOTX64.EFI..."
mmd -i "$IMG" ::/EFI 2>/dev/null || true
mmd -i "$IMG" ::/EFI/BOOT 2>/dev/null || true
mcopy -i "$IMG" "$LOADER_EFI" ::/EFI/BOOT/BOOTX64.EFI || { echo "FAILED (install mtools?)"; exit 1; }

echo "[5/5] Locating OVMF firmware..."

OVMF_CODE=$(nix eval --raw 'nixpkgs#OVMF.firmware' 2>/dev/null) || {
    echo "ERROR: could not find OVMF firmware"
    echo "Make sure you are running inside 'nix-shell'"
    exit 1
}

OVMF_VARS=$(nix eval --raw 'nixpkgs#OVMF.variables' 2>/dev/null) || {
    echo "ERROR: could not find OVMF variables"
    exit 1
}

if [ ! -f "$OVMF_CODE" ] || [ ! -f "$OVMF_VARS" ]; then
    echo "ERROR: OVMF firmware files not found"
    echo "  code: $OVMF_CODE"
    echo "  vars: $OVMF_VARS"
    exit 1
fi

echo "==> Booting in QEMU..."
echo "     Close the QEMU window to exit."
echo ""

OVMF_VARS_IMG="target/OVMF_VARS.fd"
rm -f "$OVMF_VARS_IMG"
cp "$OVMF_VARS" "$OVMF_VARS_IMG"
chmod u+w "$OVMF_VARS_IMG"

qemu-system-x86_64 \
    -machine q35 \
    -cpu max \
    -m 512M \
    -vga std \
    -no-reboot \
    -drive if=pflash,format=raw,file="$OVMF_CODE",readonly=on \
    -drive if=pflash,format=raw,file="$OVMF_VARS_IMG" \
    -drive format=raw,file="$IMG"
