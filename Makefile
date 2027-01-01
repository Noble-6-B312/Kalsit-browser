# Local installation helpers for Debian and other XDG desktop systems.
# Build as the regular user first; use sudo only for a system-wide install.

PREFIX ?= /usr/local
BINDIR ?= $(PREFIX)/bin
DATADIR ?= $(PREFIX)/share
APP_ID = dev.rhovian.Browser
APP_NAME = rhovian-browser
DESKTOP_FILE = data/$(APP_ID).desktop
ICON_FILE = data/icons/hicolor/scalable/apps/$(APP_ID).svg
INSTALL ?= install
RM ?= rm -f

.PHONY: release check-binary check-desktop install uninstall

release:
	cargo build --release

check-binary:
	@test -x "target/release/$(APP_NAME)" || { echo "Missing target/release/$(APP_NAME). Run 'make release' as your normal user first." >&2; exit 1; }

check-desktop:
	@test -f "$(DESKTOP_FILE)" || { echo "Missing $(DESKTOP_FILE)." >&2; exit 1; }
	@if command -v desktop-file-validate >/dev/null 2>&1; then desktop-file-validate "$(DESKTOP_FILE)"; else echo "desktop-file-validate not installed; skipped syntax validation."; fi

install: check-binary check-desktop
	$(INSTALL) -D -m 0755 "target/release/$(APP_NAME)" "$(DESTDIR)$(BINDIR)/$(APP_NAME)"
	$(INSTALL) -D -m 0644 "$(DESKTOP_FILE)" "$(DESTDIR)$(DATADIR)/applications/$(APP_ID).desktop"
	$(INSTALL) -D -m 0644 "$(ICON_FILE)" "$(DESTDIR)$(DATADIR)/icons/hicolor/scalable/apps/$(APP_ID).svg"
	@if [ -z "$(DESTDIR)" ] && command -v update-desktop-database >/dev/null 2>&1; then update-desktop-database "$(DATADIR)/applications"; else echo "Desktop database refresh skipped (staged install or utility unavailable)."; fi

uninstall:
	$(RM) "$(DESTDIR)$(BINDIR)/$(APP_NAME)"
	$(RM) "$(DESTDIR)$(DATADIR)/applications/$(APP_ID).desktop"
	$(RM) "$(DESTDIR)$(DATADIR)/icons/hicolor/scalable/apps/$(APP_ID).svg"
	@if [ -z "$(DESTDIR)" ] && command -v update-desktop-database >/dev/null 2>&1; then update-desktop-database "$(DATADIR)/applications"; fi
