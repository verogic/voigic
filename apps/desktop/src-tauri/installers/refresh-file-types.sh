#!/bin/sh
# Makes the desktop see the .voigic file type and its icon after an install or a removal.
update-mime-database /usr/share/mime >/dev/null 2>&1 || true
gtk-update-icon-cache -q -f -t /usr/share/icons/hicolor >/dev/null 2>&1 || true
update-desktop-database -q /usr/share/applications >/dev/null 2>&1 || true
exit 0
