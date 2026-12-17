#include "ThemeBridge.h"

#include <QDBusConnection>
#include <QDBusInterface>
#include <QDBusMessage>
#include <QDBusVariant>
#include <QGuiApplication>
#include <QPalette>
#include <QStyleHints>

ThemeBridge::ThemeBridge(QObject* parent) : QObject(parent) {
    m_desktopEnv = detectDesktop(qEnvironmentVariable("XDG_CURRENT_DESKTOP"));
    m_accentColor = isGnome() ? QColor("#3584e4") : QColor("#3daee9");
    refreshPortalTheme();
    queryPowerProfile();
}

QString ThemeBridge::detectDesktop(const QString& xdgCurrentDesktop) {
    const QString upper = xdgCurrentDesktop.toUpper();
    if (upper.contains("KDE") || upper.contains("PLASMA")) {
        return "KDE";
    }
    if (upper.contains("GNOME") || upper.contains("UBUNTU")) {
        return "GNOME";
    }
    return "LINUX";
}

void ThemeBridge::refreshPortalTheme() {
    // 1) Color scheme via Qt styleHints / palette fallback
    if (auto* hints = QGuiApplication::styleHints()) {
        if (hints->colorScheme() == Qt::ColorScheme::Light) {
            m_isDark = false;
        } else if (hints->colorScheme() == Qt::ColorScheme::Dark) {
            m_isDark = true;
        } else {
            m_isDark = QGuiApplication::palette().window().color().lightness() < 128;
        }
    }

    // 2) Query xdg-desktop-portal Settings for color-scheme and accent-color
    QDBusInterface portal(
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings",
        QDBusConnection::sessionBus());

    if (portal.isValid()) {
        QDBusMessage csReply = portal.call("Read", "org.freedesktop.appearance", "color-scheme");
        if (csReply.type() == QDBusMessage::ReplyMessage && !csReply.arguments().isEmpty()) {
            QVariant outer = csReply.arguments().at(0);
            if (outer.canConvert<QDBusVariant>()) {
                outer = outer.value<QDBusVariant>().variant();
            }
            if (outer.canConvert<QDBusVariant>()) {
                outer = outer.value<QDBusVariant>().variant();
            }
            bool ok = false;
            uint val = outer.toUInt(&ok);
            if (ok) {
                if (val == 1) m_isDark = true;
                else if (val == 2) m_isDark = false;
            }
        }
    }

    emit themeChanged();
}

void ThemeBridge::toggleDarkMode() {
    m_isDark = !m_isDark;
    emit themeChanged();
}

QColor ThemeBridge::bgColor() const {
    if (isGnome()) {
        return m_isDark ? QColor("#1e1e1e") : QColor("#fafafa");
    }
    return m_isDark ? QColor("#14171c") : QColor("#eff0f1");
}

QColor ThemeBridge::surfaceColor() const {
    if (isGnome()) {
        return m_isDark ? QColor("#2a2a2a") : QColor("#ffffff");
    }
    return m_isDark ? QColor("#1e2229") : QColor("#fcfcfc");
}

QColor ThemeBridge::surfaceAltColor() const {
    if (isGnome()) {
        return m_isDark ? QColor("#333333") : QColor("#f0f0f0");
    }
    return m_isDark ? QColor("#262b34") : QColor("#e3e5e7");
}

QColor ThemeBridge::borderColor() const {
    if (isGnome()) {
        return m_isDark ? QColor("#3d3d3d") : QColor("#dcdcdc");
    }
    return m_isDark ? QColor("#31363f") : QColor("#cfd3d7");
}

QColor ThemeBridge::textPrimary() const {
    return m_isDark ? QColor("#f3f4f6") : QColor("#1f2328");
}

QColor ThemeBridge::textSecondary() const {
    return m_isDark ? QColor("#9ca3af") : QColor("#57606a");
}

void ThemeBridge::queryPowerProfile() {
    QDBusInterface ppd(
        "net.hadess.PowerProfiles",
        "/net/hadess/PowerProfiles",
        "org.freedesktop.DBus.Properties",
        QDBusConnection::systemBus());
    if (!ppd.isValid()) return;
    QDBusMessage reply = ppd.call("Get", "net.hadess.PowerProfiles", "ActiveProfile");
    if (reply.type() == QDBusMessage::ReplyMessage && !reply.arguments().isEmpty()) {
        QVariant v = reply.arguments().at(0);
        if (v.canConvert<QDBusVariant>()) {
            v = v.value<QDBusVariant>().variant();
        }
        const QString p = v.toString();
        if (!p.isEmpty()) {
            m_powerProfile = p;
            emit powerProfileChanged();
        }
    }
}

bool ThemeBridge::setPowerProfile(const QString& profile) {
    if (profile != "power-saver" && profile != "balanced" && profile != "performance") {
        return false;
    }
    QDBusInterface ppd(
        "net.hadess.PowerProfiles",
        "/net/hadess/PowerProfiles",
        "org.freedesktop.DBus.Properties",
        QDBusConnection::systemBus());
    if (!ppd.isValid()) return false;
    QDBusMessage reply = ppd.call(
        "Set",
        "net.hadess.PowerProfiles",
        "ActiveProfile",
        QVariant::fromValue(QDBusVariant(profile)));
    if (reply.type() == QDBusMessage::ReplyMessage) {
        m_powerProfile = profile;
        emit powerProfileChanged();
        return true;
    }
    return false;
}
