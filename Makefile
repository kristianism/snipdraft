CARGO ?= cargo
PREFIX ?= /usr/local
DESTDIR ?=

.PHONY: check fmt lint test build install uninstall

check: fmt lint test

fmt:
	$(CARGO) fmt --all -- --check

lint:
	$(CARGO) clippy --all-targets --all-features -- -D warnings

test:
	$(CARGO) test --all-features

build:
	$(CARGO) build --release --locked

install: build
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
