#!/bin/sh
# Best-effort refresh of Cinnamon's application menu after install or uninstall.
# Does not change user settings; failures are silent because the menu reload is optional.
set -u

reload_cinnamon_menu() {
    command -v dbus-send >/dev/null 2>&1 || return 0
    dbus-send --session --dest=org.Cinnamon --type=method_call --print-reply \
        /org/Cinnamon org.Cinnamon.ReloadXlet \
        string:'menu@cinnamon.org' string:'APPLET' >/dev/null 2>&1 || true
}

if [ "$(id -u)" -eq 0 ] && [ -n "${SUDO_USER:-}" ] && [ "${SUDO_USER}" != "root" ]; then
    target="$SUDO_USER"
    uid="$(id -u "$target" 2>/dev/null || true)"
    if [ -n "$uid" ] && [ -S "/run/user/$uid/bus" ] && command -v su >/dev/null 2>&1; then
        su -s /bin/sh "$target" -c "DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$uid/bus dbus-send --session --dest=org.Cinnamon --type=method_call --print-reply /org/Cinnamon org.Cinnamon.ReloadXlet string:'menu@cinnamon.org' string:'APPLET' >/dev/null 2>&1 || true" 2>/dev/null || true
    fi
else
    if [ -z "${DBUS_SESSION_BUS_ADDRESS:-}" ] && [ -S "/run/user/$(id -u)/bus" ]; then
        DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$(id -u)/bus"
        export DBUS_SESSION_BUS_ADDRESS
    fi
    reload_cinnamon_menu
fi

exit 0
