#!/bin/sh
# Name: NeoReader
# Author: NeoReader
# DontUseFBInk
#
# Kindle scriptlet / launcher for the standalone NeoReader Rust app.
# Copy to /mnt/us/documents/NeoReader.sh and tap "NeoReader" in the library.
# The SSH server is managed by the Rust app according to its Settings toggle;
# this script cleans up any leftover process/firewall rule when the app exits.

APP=/mnt/us/neoreader/neoreader
DATA=/mnt/us/neoreader/data
LOG=/mnt/us/neoreader/neoreader.log
SSHD_PID=/tmp/dropbear_neoreader.pid

if [ ! -x "$APP" ]; then
    eips 10 10 "NeoReader binary not found: $APP"
    exit 1
fi

restart_framework() {
    start lab126_gui >/dev/null 2>&1 || /sbin/start lab126_gui >/dev/null 2>&1
}

stop_sshd() {
    if [ -f "$SSHD_PID" ]; then
        pid=$(cat "$SSHD_PID" 2>/dev/null)
        if [ -n "$pid" ]; then
            kill "$pid" 2>/dev/null || true
        fi
        rm -f "$SSHD_PID"
    fi
    while iptables -D INPUT -p tcp --dport 2222 \
        -m conntrack --ctstate NEW,ESTABLISHED -j ACCEPT 2>/dev/null; do :; done
    while iptables -D OUTPUT -p tcp --sport 2222 \
        -m conntrack --ctstate ESTABLISHED -j ACCEPT 2>/dev/null; do :; done
}

cleanup() {
    stop_sshd
    restart_framework
}

# Avoid the framework repainting or stealing touches while NeoReader is active.
trap '' TERM
stop lab126_gui >/dev/null 2>&1 || /sbin/stop lab126_gui >/dev/null 2>&1
sleep 1
trap - TERM

trap cleanup EXIT
trap 'exit 143' INT TERM

"$APP" --library /mnt/us/documents --data-dir "$DATA" >>"$LOG" 2>&1
