{ pkgs ? import <nixpkgs> {
    overlays = [
      (import (builtins.fetchTarball "https://github.com/oxalica/rust-overlay/archive/master.tar.gz"))
    ];
  }
}:

let
  rustToolchain = pkgs.rust-bin.selectLatestNightlyWith (toolchain: toolchain.default.override {
    extensions = [ "rust-src" "rustfmt" "clippy" "miri" ];
    targets = [ "x86_64-unknown-none" "x86_64-unknown-uefi" ];
  });
in
pkgs.mkShell {
  packages = with pkgs; [
    rustToolchain
    cargo
    rust-analyzer
    qemu
    OVMF
    lld
    llvmPackages.bintools
    binutils
    gcc
    pkg-config
    openssl
    gnumake
  ];

  RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";
}
