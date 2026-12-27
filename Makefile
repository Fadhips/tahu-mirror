export PATH := $(HOME)/.cargo/bin:$(PATH)
deb := dist/tahu-mirror_0.2.0_amd64.deb
root := target/debian
.PHONY: all check deb test-usb
all:
	sha256sum -c vendor/SHA256SUMS
	cargo build --release --locked
check:
	cargo fmt --check
	cargo test --locked
	cargo clippy --all-targets -- -D warnings
test-usb:
	mkdir -p target
	rustc --edition 2021 tests/fixtures/adb.rs -o target/fake-adb
	ffmpeg -loglevel error -y -f lavfi -i testsrc2=size=720x1280:rate=30 -t 2 -c:v libx264 -x264-params aud=1 -preset ultrafast -tune zerolatency -f h264 target/sample.h264
	ADB=$(CURDIR)/target/fake-adb TEST_VIDEO=$(CURDIR)/target/sample.h264 TEST_PORT=39843 cargo test simulated_usb -- --ignored --nocapture
deb: all
	mkdir -p dist
	install -Dm755 target/release/tahu-mirror $(root)/usr/bin/tahu-mirror
	install -Dm644 vendor/scrcpy-server-v5.2 $(root)/usr/share/tahu-mirror/scrcpy-server-v5.2
	install -Dm644 package/control $(root)/DEBIAN/control
	install -Dm644 package/tahu-mirror.desktop $(root)/usr/share/applications/tahu-mirror.desktop
	install -Dm644 package/tahu-mirror.svg $(root)/usr/share/icons/hicolor/scalable/apps/tahu-mirror.svg
	install -Dm644 -t $(root)/usr/share/doc/tahu-mirror LICENSE vendor/LICENSE-scrcpy README.md NOTICE
	dpkg-deb --root-owner-group --build $(root) $(deb)

.PHONY: windows
windows:
	bash package/windows.sh
