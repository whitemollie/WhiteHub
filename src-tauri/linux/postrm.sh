#!/bin/sh
# Removes the access the udev rule gave to receivers that are plugged in.
if command -v udevadm >/dev/null 2>&1; then
  udevadm control --reload || true
  udevadm trigger --subsystem-match=hidraw --action=change || true
fi
exit 0
