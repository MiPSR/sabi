.PHONY: all build clean test run

all: build

build:
	cargo build --target x86_64-unknown-none

clean:
	cargo clean

test:
	./scripts/verify.sh

run:
	cargo build --target x86_64-unknown-none
	qemu-system-x86_64 -pflash /usr/share/OVMF/OVMF.fd -drive format=raw,file=target/x86_64-unknown-none/debug/loader.efi
