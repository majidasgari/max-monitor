#pragma once

#include <QColor>
#include <QObject>
#include <QString>

class ThemeBridge : public QObject {
    Q_OBJECT
    Q_PROPERTY(QString desktopEnv READ desktopEnv CONSTANT)
    Q_PROPERTY(bool isGnome READ isGnome CONSTANT)
    Q_PROPERTY(bool isKde READ isKde CONSTANT)
    Q_PROPERTY(bool isDark READ isDark NOTIFY themeChanged)
    Q_PROPERTY(QColor accentColor READ accentColor NOTIFY themeChanged)
    Q_PROPERTY(QColor bgColor READ bgColor NOTIFY themeChanged)
    Q_PROPERTY(QColor surfaceColor READ surfaceColor NOTIFY themeChanged)
    Q_PROPERTY(QColor surfaceAltColor READ surfaceAltColor NOTIFY themeChanged)
    Q_PROPERTY(QColor borderColor READ borderColor NOTIFY themeChanged)
    Q_PROPERTY(QColor textPrimary READ textPrimary NOTIFY themeChanged)
    Q_PROPERTY(QColor textSecondary READ textSecondary NOTIFY themeChanged)
    Q_PROPERTY(int cardRadius READ cardRadius NOTIFY themeChanged)
    Q_PROPERTY(int controlRadius READ controlRadius NOTIFY themeChanged)
    Q_PROPERTY(QString activePowerProfile READ activePowerProfile NOTIFY powerProfileChanged)

public:
    explicit ThemeBridge(QObject* parent = nullptr);

    QString desktopEnv() const { return m_desktopEnv; }
    bool isGnome() const { return m_desktopEnv == "GNOME"; }
    bool isKde() const { return m_desktopEnv == "KDE"; }
    bool isDark() const { return m_isDark; }
    QColor accentColor() const { return m_accentColor; }

    QColor bgColor() const;
    QColor surfaceColor() const;
    QColor surfaceAltColor() const;
    QColor borderColor() const;
    QColor textPrimary() const;
    QColor textSecondary() const;
    int cardRadius() const { return isGnome() ? 14 : 8; }
    int controlRadius() const { return isGnome() ? 10 : 6; }

    QString activePowerProfile() const { return m_powerProfile; }

    Q_INVOKABLE void refreshPortalTheme();
    Q_INVOKABLE void toggleDarkMode();
    Q_INVOKABLE bool setPowerProfile(const QString& profile);

    static QString detectDesktop(const QString& xdgCurrentDesktop);

signals:
    void themeChanged();
    void powerProfileChanged();

private:
    void queryPowerProfile();

    QString m_desktopEnv;
    bool m_isDark = true;
    QColor m_accentColor;
    QString m_powerProfile = "balanced";
};
