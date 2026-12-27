#!/usr/bin/env python3
"""Runs the built Linux app against a stand-in tray panel and checks icon, menu and window.

    xvfb-run -a dbus-run-session -- python3 scripts/tray_smoke.py /tmp/kitsara-ui

Needs xvfb, dbus, xdotool, python3-dbus, python3-gi and python3-xlib (run it with the distribution's python3).
"""
import os
import subprocess
import sys
import tempfile
import time

import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib
from Xlib import X, display, protocol

WATCHER = "org.kde.StatusNotifierWatcher"
ITEM = "org.kde.StatusNotifierItem"
MENU = "com.canonical.dbusmenu"
PROPS = "org.freedesktop.DBus.Properties"


class Watcher(dbus.service.Object):
    items = []
    host = True

    @dbus.service.method(WATCHER, in_signature="s")
    def RegisterStatusNotifierItem(self, name):
        self.items.append(str(name))

    @dbus.service.method(PROPS, in_signature="ss", out_signature="v")
    def Get(self, _iface, name):
        return dbus.Boolean(self.host and name == "IsStatusNotifierHostRegistered")

    @dbus.service.signal(WATCHER)
    def StatusNotifierHostUnregistered(self):
        pass

    @dbus.service.signal(WATCHER)
    def StatusNotifierHostRegistered(self):
        pass


def pump(seconds):
    end = time.monotonic() + seconds
    context = GLib.MainContext.default()
    while time.monotonic() < end:
        while context.iteration(False):
            pass
        time.sleep(0.01)


def wait(what, check, seconds=10):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        pump(0.05)
        if check():
            print("ok  ", what)
            return
    raise SystemExit(f"FAIL {what}")


def windows():
    return subprocess.run(["xdotool", "search", "--onlyvisible", "--name", "Kitsara"],
                          capture_output=True, text=True).stdout.split()


def close_window():
    screen = display.Display()
    window = screen.create_resource_object("window", int(windows()[0]))
    window.send_event(protocol.event.ClientMessage(
        window=window, client_type=screen.intern_atom("WM_PROTOCOLS"),
        data=(32, [screen.intern_atom("WM_DELETE_WINDOW"), X.CurrentTime, 0, 0, 0])))
    screen.sync()  # closing right away can drop the request before the server reads it
    screen.close()


def start(binary, home):
    env = dict(os.environ, HOME=home, XDG_CONFIG_HOME=home + "/c", XDG_DATA_HOME=home + "/d")
    env.pop("WAYLAND_DISPLAY", None)
    return subprocess.Popen([binary], env=env)


def main():
    binary = os.path.abspath(sys.argv[1])
    DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    with tempfile.TemporaryDirectory() as home:
        app = start(binary, home)
        try:
            wait("window opens", lambda: windows())
            close_window()
            wait("without a panel, closing the window quits", lambda: app.poll() is not None)
            assert app.returncode == 0, app.returncode

            app = start(binary, home)
            wait("window opens again", lambda: windows())
            watcher = Watcher(bus, "/StatusNotifierWatcher")
            bus.request_name(WATCHER)
            wait("registers with a panel that starts later", lambda: watcher.items)
            name = watcher.items[-1]
            assert name == f"{ITEM}-{app.pid}-1", name
            item = bus.get_object(name, "/StatusNotifierItem", introspect=False)
            menu = bus.get_object(name, "/MenuBar", introspect=False)

            props = item.GetAll(ITEM, dbus_interface=PROPS)
            width, height, pixels = props["IconPixmap"][0]
            assert (width, height, len(pixels)) == (36, 36, 36 * 36 * 4)
            assert any(pixels[0::4]), "icon is fully transparent"
            assert props["Menu"] == "/MenuBar" and props["XAyatanaLabel"], props["XAyatanaLabel"]
            print("ok   icon and label:", props["XAyatanaLabel"])

            _, (root, _, children) = menu.GetLayout(0, -1, dbus.Array([], "s"), dbus_interface=MENU)
            assert root == 0
            labels = [str(c[1].get("label", "-")) for c in children]
            assert labels[2:] == ["Open Kitsara", "Free up space…", "-", "Critical alerts", "-", "Quit Kitsara"], labels
            print("ok   menu:", labels)

            icons = []
            bus.add_signal_receiver(lambda: icons.append(1), "NewIcon", ITEM)

            def click(entry):
                menu.Event(entry, "clicked", dbus.Int32(0, variant_level=1), dbus.UInt32(0), dbus_interface=MENU)

            def alerts():
                return menu.GetGroupProperties([5], dbus.Array([], "s"), dbus_interface=MENU)[0][1]["toggle-state"]

            assert alerts() == 1
            click(5)
            assert alerts() == 0
            print("ok   alerts toggle")

            pump(3)
            assert 1 <= len(icons) <= 4, f"{len(icons)} NewIcon in 3 s with nobody reading the icon"
            print("ok   animation waits for the panel")

            for call in (item.Get, menu.GetLayout, menu.Nothing):
                try:
                    call("x", dbus_interface=PROPS if call == item.Get else MENU, signature="s")
                    raise SystemExit("FAIL malformed call was accepted")
                except dbus.DBusException:
                    pass
            print("ok   malformed calls are refused")

            close_window()
            wait("with a panel, closing hides the window", lambda: not windows())
            assert app.poll() is None
            item.Activate(0, 0, dbus_interface=ITEM)
            wait("clicking the icon shows it", lambda: windows())
            item.Activate(0, 0, dbus_interface=ITEM)
            wait("clicking again hides it", lambda: not windows())
            click(3)
            wait("Open Kitsara shows it", lambda: windows())

            close_window()
            wait("hidden again", lambda: not windows())
            watcher.host = False
            watcher.StatusNotifierHostUnregistered()
            wait("losing the panel, with the watcher still there, brings the window back", windows)
            watcher.host = True
            watcher.StatusNotifierHostRegistered()
            pump(0.5)
            close_window()
            wait("hides again once a panel returns", lambda: not windows())
            assert app.poll() is None

            bus.release_name(WATCHER)
            wait("losing the watcher brings the window back", lambda: windows())
            count = len(watcher.items)
            bus.request_name(WATCHER)
            wait("registers again with the new panel", lambda: len(watcher.items) > count)
            click(2)
            wait("Quit Kitsara quits", lambda: app.poll() is not None)
            assert app.returncode == 0, app.returncode
        finally:
            if app.poll() is None:
                app.kill()


main()
