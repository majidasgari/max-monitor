#include <QApplication>
#include <QDBusConnection>
#include <QDBusMessage>
#include <QIcon>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickImageProvider>
#include <QQuickStyle>
#include <QWindow>

#include "MonitorBridge.h"
#include "ThemeBridge.h"

class XdgIconProvider : public QQuickImageProvider {
public:
    XdgIconProvider() : QQuickImageProvider(QQuickImageProvider::Pixmap) {}

    QPixmap requestPixmap(const QString& id, QSize* size, const QSize& requestedSize) override {
        const int w = requestedSize.width() > 0 ? requestedSize.width() : 28;
        const int h = requestedSize.height() > 0 ? requestedSize.height() : 28;
        QIcon icon = QIcon::fromTheme(id);
        if (icon.isNull()) {
            icon = QIcon(":/icons/processes.svg");
        }
        const QPixmap pm = icon.pixmap(w, h);
        if (size) *size = pm.size();
        return pm;
    }
};

// Single instance: the first process owns org.maxmonitor.Instance on the session bus;
// later launches call activate() and exit.
class SingleInstance : public QObject {
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "org.maxmonitor.Instance")
public:
    QWindow* window = nullptr;

public Q_SLOTS:
    void activate() {
        if (!window) return;
        window->showNormal();
        window->requestActivate();
    }
};

int main(int argc, char* argv[]) {
    QApplication app(argc, argv);
    app.setApplicationName("Max Monitor");
    app.setDesktopFileName("max-monitor");
    app.setOrganizationName("Max");
    app.setWindowIcon(QIcon(":/icons/max-monitor.svg"));

    QDBusConnection bus = QDBusConnection::sessionBus();
    SingleInstance instance;
    if (bus.isConnected()) {
        if (!bus.registerService("org.maxmonitor.Instance")) {
            bus.call(QDBusMessage::createMethodCall(
                         "org.maxmonitor.Instance", "/", "org.maxmonitor.Instance", "activate"),
                     QDBus::NoBlock);
            return 0;
        }
        bus.registerObject("/", &instance, QDBusConnection::ExportAllSlots);
    }

    QQuickStyle::setStyle("Basic");

    ThemeBridge themeBridge;
    MonitorBridge monitorBridge;

    QQmlApplicationEngine engine;
    engine.addImageProvider("xdg", new XdgIconProvider());
    engine.rootContext()->setContextProperty("Theme", &themeBridge);
    engine.rootContext()->setContextProperty("Monitor", &monitorBridge);

    const QUrl url(QStringLiteral("qrc:/qml/Main.qml"));
    QObject::connect(
        &engine,
        &QQmlApplicationEngine::objectCreationFailed,
        &app,
        []() { QCoreApplication::exit(-1); },
        Qt::QueuedConnection);
    engine.load(url);
    instance.window = qobject_cast<QWindow*>(engine.rootObjects().value(0));

    return app.exec();
}

#include "main.moc"
