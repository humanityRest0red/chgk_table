.PHONY: all, release, windows

all:
	env -u WAYLAND_DISPLAY cargo  run

release:
	cargo build --release

check:
	cargo check

windows:
	cargo build --release --target x86_64-pc-windows-gnu
