#!/bin/sh
# Applies the udev rule to receivers that are already plugged in, so no reboot is needed.
if command -v udevadm >/dev/null 2>&1; then
  udevadm control --reload || true
  udevadm trigger --subsystem-match=hidraw --action=change || true
fi
exit 0
