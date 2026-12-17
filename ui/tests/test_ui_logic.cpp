#include <QtTest/QtTest>
#include "MonitorBridge.h"
#include "ThemeBridge.h"

class UiLogicTests : public QObject {
    Q_OBJECT
private slots:
    void detectsDesktopEnvironments() {
        QCOMPARE(ThemeBridge::detectDesktop("ubuntu:GNOME"), QString("GNOME"));
        QCOMPARE(ThemeBridge::detectDesktop("KDE"), QString("KDE"));
        QCOMPARE(ThemeBridge::detectDesktop("Plasma"), QString("KDE"));
        QCOMPARE(ThemeBridge::detectDesktop("sway"), QString("LINUX"));
    }

    void filtersProcessesByQuerySyntax() {
        QVariantMap proc;
        proc["pid"] = 4242;
        proc["name"] = "firefox";
        proc["cmdline"] = "/app/bin/firefox --new-window";
        proc["rss_bytes"] = 700.0 * 1024.0 * 1024.0;
        proc["cpu_pct"] = 25.0;
        proc["state"] = "S";
        proc["runtime_badge"] = "Flatpak";
        proc["user"] = "maxv";

        QVERIFY(MonitorBridge::matchesFilter(proc, ""));
        QVERIFY(MonitorBridge::matchesFilter(proc, "fire"));
        QVERIFY(MonitorBridge::matchesFilter(proc, "ram:>500MB cpu:>10 badge:Flatpak"));
        QVERIFY(!MonitorBridge::matchesFilter(proc, "ram:>1GB"));
        QVERIFY(!MonitorBridge::matchesFilter(proc, "state:Z"));
    }
};

QTEST_MAIN(UiLogicTests)
#include "test_ui_logic.moc"
