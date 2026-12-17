#include <QApplication>
#include <QIcon>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickImageProvider>
#include <QQuickStyle>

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

int main(int argc, char* argv[]) {
    QApplication app(argc, argv);
    app.setApplicationName("Max Monitor");
    app.setDesktopFileName("max-monitor");
    app.setOrganizationName("Max");
    app.setWindowIcon(QIcon(":/icons/max-monitor.svg"));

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

    return app.exec();
}
