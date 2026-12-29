CARGO ?= cargo
CARGO_CMD = $(shell if command -v "$(CARGO)" >/dev/null 2>&1; then printf '%s' "$(CARGO)"; elif [ -x "$$HOME/.cargo/bin/cargo" ]; then printf '%s' "$$HOME/.cargo/bin/cargo"; else printf '%s' "$(CARGO)"; fi)
PREFIX ?= /usr/local
DESTDIR ?=

.DEFAULT_GOAL := build

.PHONY: check fmt lint test portal-test titlebar-test makefile-test shortcut-test packaging-test apt-helper-test apt-repo-test apt-repo-e2e-test build install install-files install-shortcut uninstall uninstall-files

check: fmt lint test makefile-test shortcut-test packaging-test apt-helper-test

fmt:
	$(CARGO_CMD) fmt --all -- --check

lint:
	$(CARGO_CMD) clippy --all-targets --all-features -- -D warnings

test:
	$(CARGO_CMD) test --all-features

# Wayland capture mock test (Cinnamon compositor + portal fallback); needs python3-dbus and python3-gi
portal-test:
	$(CARGO_CMD) build --locked
	python3 scripts/tests/portal_mock_test.py

# Title-bar click, drag, and double-click test under Xvfb + Openbox; needs xvfb, xauth, openbox, xdotool
titlebar-test:
	$(CARGO_CMD) build --locked
	xvfb-run -a -s "-screen 0 1440x900x24" sh scripts/tests/titlebar_test.sh

makefile-test:
	sh scripts/tests/makefile_test.sh

shortcut-test:
	python3 scripts/tests/cinnamon_shortcut_test.py

packaging-test:
	sh scripts/tests/packaging_test.sh

apt-helper-test:
	sh scripts/tests/apt_helper_test.sh

# Signed APT repository tooling tests (requires dpkg-dev, apt-utils, gnupg, gpgv)
apt-repo-test:
	sh scripts/tests/apt_repo_build_test.sh

# Disposable-container APT install, upgrade, and tamper-rejection test (requires docker)
apt-repo-e2e-test:
	docker run --rm -v "$$(pwd):/repo:ro" debian:13 sh /repo/scripts/tests/apt_repo_e2e.sh

build:
	@if ! $(CARGO_CMD) --version >/dev/null 2>&1; then \
		echo "cargo was not found. Install Rust 1.100 or newer from https://rustup.rs, then run 'source $$HOME/.cargo/env' and retry." >&2; \
		exit 1; \
	fi
	@if ! command -v pkg-config >/dev/null 2>&1 || ! pkg-config --exists gtk4 cairo; then \
		echo "GTK4/Cairo development files were not found. On Debian, Ubuntu, or Linux Mint, run: sudo apt install build-essential pkg-config libgtk-4-dev libcairo2-dev" >&2; \
		exit 1; \
	fi
	$(CARGO_CMD) build --release --locked

# Build with the invoking user's Rust toolchain, then use root only for writes.
# Also accepts `sudo make install` by rebuilding as SUDO_USER before installing.
install:
	@if [ "$$(id -u)" -eq 0 ]; then \
		if [ -z "$${SUDO_USER:-}" ] || [ "$$SUDO_USER" = "root" ]; then \
			echo "Run 'make install' as your normal user. It builds with your Rust toolchain and uses root only to copy files." >&2; \
			exit 1; \
		fi; \
		user="$$SUDO_USER"; \
		home="$$(getent passwd "$$user" | cut -d: -f6)"; \
		if [ -z "$$home" ]; then \
			echo "Could not resolve the home directory for $$user; run 'make install' as your normal user." >&2; \
			exit 1; \
		fi; \
		echo "Building as $$user before installing as root..."; \
		sudo -u "$$user" -- env HOME="$$home" PATH="$$home/.cargo/bin:$$PATH" $(MAKE) build || exit 1; \
		if [ -n "$(DESTDIR)" ]; then \
			$(MAKE) install-files DESTDIR="$(DESTDIR)" PREFIX="$(PREFIX)" || exit 1; \
		else \
			$(MAKE) install-files PREFIX="$(PREFIX)" || exit 1; \
			bus=""; \
			uid="$$(id -u "$$user" 2>/dev/null || true)"; \
			if [ -n "$$uid" ] && [ -S "/run/user/$$uid/bus" ]; then \
				bus="DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$$uid/bus"; \
			fi; \
			if sudo -u "$$user" -- env HOME="$$home" PATH="$$home/.cargo/bin:$$PATH" $$bus python3 scripts/install-cinnamon-shortcut.py "$(PREFIX)/bin/snipdraft"; then :; else \
				echo "Cinnamon shortcut setup skipped; see README troubleshooting."; \
			fi; \
		fi; \
	else \
		$(MAKE) build || exit 1; \
		if [ -n "$(DESTDIR)" ]; then \
			$(MAKE) install-files DESTDIR="$(DESTDIR)" PREFIX="$(PREFIX)" || exit 1; \
		else \
			sudo $(MAKE) install-files PREFIX="$(PREFIX)" || exit 1; \
			if python3 scripts/install-cinnamon-shortcut.py "$(PREFIX)/bin/snipdraft"; then :; else \
				echo "Cinnamon shortcut setup skipped; see README troubleshooting."; \
			fi; \
		fi; \
	fi

install-shortcut:
	python3 scripts/install-cinnamon-shortcut.py "$(PREFIX)/bin/snipdraft"

install-files:
	install -Dm755 target/release/snipdraft $(DESTDIR)$(PREFIX)/bin/snipdraft
	install -Dm644 assets/io.github.kristianism.Snipdraft.desktop $(DESTDIR)$(PREFIX)/share/applications/io.github.kristianism.Snipdraft.desktop
	install -Dm644 assets/io.github.kristianism.Snipdraft.metainfo.xml $(DESTDIR)$(PREFIX)/share/metainfo/io.github.kristianism.Snipdraft.metainfo.xml
	install -Dm644 assets/icons/hicolor/scalable/apps/io.github.kristianism.Snipdraft.svg $(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/io.github.kristianism.Snipdraft.svg
	install -d $(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/actions
	install -m644 assets/icons/hicolor/scalable/actions/*.svg $(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/actions/
	install -Dm644 packaging/copyright $(DESTDIR)$(PREFIX)/share/doc/snipdraft/copyright
	install -Dm644 LICENSE $(DESTDIR)$(PREFIX)/share/doc/snipdraft/LICENSE
	if [ -z "$(DESTDIR)" ]; then \
		command -v desktop-file-validate >/dev/null 2>&1 && desktop-file-validate $(PREFIX)/share/applications/io.github.kristianism.Snipdraft.desktop; \
		command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database -q $(PREFIX)/share/applications || true; \
		command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t $(PREFIX)/share/icons/hicolor || true; \
		sh scripts/refresh-cinnamon-menu.sh || true; \
		echo "Install complete. If Snipdraft is not in the menu, run 'sh scripts/refresh-cinnamon-menu.sh' or restart Cinnamon."; \
	fi

uninstall:
	@if [ -n "$(DESTDIR)" ]; then \
		$(MAKE) uninstall-files DESTDIR="$(DESTDIR)" PREFIX="$(PREFIX)"; \
	elif [ "$$(id -u)" -eq 0 ]; then \
		$(MAKE) uninstall-files PREFIX="$(PREFIX)"; \
	else \
		sudo $(MAKE) uninstall-files PREFIX="$(PREFIX)"; \
	fi

uninstall-files:
	rm -f $(DESTDIR)$(PREFIX)/bin/snipdraft
	rm -f $(DESTDIR)$(PREFIX)/share/applications/io.github.kristianism.Snipdraft.desktop
	rm -f $(DESTDIR)$(PREFIX)/share/metainfo/io.github.kristianism.Snipdraft.metainfo.xml
	rm -f $(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/io.github.kristianism.Snipdraft.svg
	rm -f $(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/actions/snipdraft-*.svg
	rm -f $(DESTDIR)$(PREFIX)/share/doc/snipdraft/copyright
	rm -f $(DESTDIR)$(PREFIX)/share/doc/snipdraft/LICENSE
	if [ -z "$(DESTDIR)" ]; then \
		command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database -q $(PREFIX)/share/applications || true; \
		command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t $(PREFIX)/share/icons/hicolor || true; \
		sh scripts/refresh-cinnamon-menu.sh || true; \
	fi
