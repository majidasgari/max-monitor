#pragma once

#include <QObject>
#include <QSystemTrayIcon>
#include <QTimer>
#include <QVariantList>
#include <QVariantMap>

struct MmEngine;

class MonitorBridge : public QObject {
    Q_OBJECT
    Q_PROPERTY(QVariantMap cpu READ cpu NOTIFY metricsUpdated)
    Q_PROPERTY(QVariantMap memory READ memory NOTIFY metricsUpdated)
    Q_PROPERTY(QVariantList gpus READ gpus NOTIFY metricsUpdated)
    Q_PROPERTY(QVariantList mounts READ mounts NOTIFY metricsUpdated)
    Q_PROPERTY(QVariantList diskIo READ diskIo NOTIFY metricsUpdated)
    Q_PROPERTY(QVariantList network READ network NOTIFY metricsUpdated)
    Q_PROPERTY(QVariantList batteries READ batteries NOTIFY metricsUpdated)
    Q_PROPERTY(QVariantList sensors READ sensors NOTIFY metricsUpdated)
    Q_PROPERTY(QVariantList processes READ filteredProcesses NOTIFY processesChanged)
    Q_PROPERTY(QVariantList processTree READ processTree NOTIFY processesChanged)
    Q_PROPERTY(QVariantList applications READ filteredApplications NOTIFY processesChanged)
    Q_PROPERTY(QVariantList groupedApps READ groupedApps NOTIFY processesChanged)
    Q_PROPERTY(QVariantList cpuHistory READ cpuHistory NOTIFY metricsUpdated)
    Q_PROPERTY(QVariantList ramHistory READ ramHistory NOTIFY metricsUpdated)
    Q_PROPERTY(QVariantList netRxHistory READ netRxHistory NOTIFY metricsUpdated)
    Q_PROPERTY(QVariantList netTxHistory READ netTxHistory NOTIFY metricsUpdated)

    Q_PROPERTY(QString processFilter READ processFilter WRITE setProcessFilter NOTIFY processesChanged)
    Q_PROPERTY(QString appFilter READ appFilter WRITE setAppFilter NOTIFY processesChanged)
    Q_PROPERTY(QString sortField READ sortField WRITE setSortField NOTIFY processesChanged)
    Q_PROPERTY(bool sortDescending READ sortDescending WRITE setSortDescending NOTIFY processesChanged)
    Q_PROPERTY(int refreshMs READ refreshMs WRITE setRefreshMs NOTIFY settingsChanged)

    Q_PROPERTY(bool alertsEnabled READ alertsEnabled WRITE setAlertsEnabled NOTIFY settingsChanged)
    Q_PROPERTY(double cpuTempAlertThreshold READ cpuTempAlertThreshold WRITE setCpuTempAlertThreshold NOTIFY settingsChanged)
    Q_PROPERTY(double ramPctAlertThreshold READ ramPctAlertThreshold WRITE setRamPctAlertThreshold NOTIFY settingsChanged)
    Q_PROPERTY(bool hudVisible READ hudVisible WRITE setHudVisible NOTIFY hudVisibleChanged)
    Q_PROPERTY(int activePage READ activePage WRITE setActivePage NOTIFY activeSectionChanged)
    Q_PROPERTY(int activePerfTab READ activePerfTab WRITE setActivePerfTab NOTIFY activeSectionChanged)
    Q_PROPERTY(bool mainWindowVisible READ mainWindowVisible WRITE setMainWindowVisible NOTIFY activeSectionChanged)
    Q_PROPERTY(bool trayShowCpuTemp READ trayShowCpuTemp WRITE setTrayShowCpuTemp NOTIFY trayConfigChanged)
    Q_PROPERTY(bool trayShowCpuPct READ trayShowCpuPct WRITE setTrayShowCpuPct NOTIFY trayConfigChanged)
    Q_PROPERTY(bool trayShowRam READ trayShowRam WRITE setTrayShowRam NOTIFY trayConfigChanged)
    Q_PROPERTY(bool trayShowGpu READ trayShowGpu WRITE setTrayShowGpu NOTIFY trayConfigChanged)
    Q_PROPERTY(bool trayShowNet READ trayShowNet WRITE setTrayShowNet NOTIFY trayConfigChanged)
    Q_PROPERTY(QString trayIconMode READ trayIconMode WRITE setTrayIconMode NOTIFY trayConfigChanged)
    Q_PROPERTY(QString trayTextPreview READ trayTextPreview NOTIFY metricsUpdated)

public:
    explicit MonitorBridge(QObject* parent = nullptr);
    ~MonitorBridge() override;

    QVariantMap cpu() const { return m_cpu; }
    QVariantMap memory() const { return m_memory; }
    QVariantList gpus() const { return m_gpus; }
    QVariantList mounts() const { return m_mounts; }
    QVariantList diskIo() const { return m_diskIo; }
    QVariantList network() const { return m_network; }
    QVariantList batteries() const { return m_batteries; }
    QVariantList sensors() const { return m_sensors; }
    QVariantList filteredProcesses() const;
    QVariantList processTree() const;
    QVariantList filteredApplications() const;
    QVariantList groupedApps() const;
    QVariantList cpuHistory() const { return m_cpuHistory; }
    QVariantList ramHistory() const { return m_ramHistory; }
    QVariantList netRxHistory() const { return m_netRxHistory; }
    QVariantList netTxHistory() const { return m_netTxHistory; }

    QString processFilter() const { return m_processFilter; }
    void setProcessFilter(const QString& f);
    QString appFilter() const { return m_appFilter; }
    void setAppFilter(const QString& f);
    QString sortField() const { return m_sortField; }
    void setSortField(const QString& f);
    bool sortDescending() const { return m_sortDescending; }
    void setSortDescending(bool desc);
    int refreshMs() const { return m_refreshMs; }
    void setRefreshMs(int ms);

    bool alertsEnabled() const { return m_alertsEnabled; }
    void setAlertsEnabled(bool e);
    double cpuTempAlertThreshold() const { return m_cpuTempAlertThreshold; }
    void setCpuTempAlertThreshold(double t);
    double ramPctAlertThreshold() const { return m_ramPctAlertThreshold; }
    void setRamPctAlertThreshold(double p);
    bool hudVisible() const { return m_hudVisible; }
    void setHudVisible(bool v);
    int activePage() const { return m_activePage; }
    void setActivePage(int page);
    int activePerfTab() const { return m_activePerfTab; }
    void setActivePerfTab(int tab);
    bool mainWindowVisible() const { return m_mainWindowVisible; }
    void setMainWindowVisible(bool vis);

    bool trayShowCpuTemp() const { return m_trayShowCpuTemp; }
    void setTrayShowCpuTemp(bool v);
    bool trayShowCpuPct() const { return m_trayShowCpuPct; }
    void setTrayShowCpuPct(bool v);
    bool trayShowRam() const { return m_trayShowRam; }
    void setTrayShowRam(bool v);
    bool trayShowGpu() const { return m_trayShowGpu; }
    void setTrayShowGpu(bool v);
    bool trayShowNet() const { return m_trayShowNet; }
    void setTrayShowNet(bool v);
    QString trayIconMode() const { return m_trayIconMode; }
    void setTrayIconMode(const QString& mode);
    QString trayTextPreview() const { return m_trayText; }

    Q_INVOKABLE void pollNow();
    Q_INVOKABLE QVariantMap inspectProcess(int pid);
    Q_INVOKABLE QVariantMap processAction(int pid, const QString& action);
    Q_INVOKABLE QVariantMap appAction(const QVariantList& pids, const QString& action);
    Q_INVOKABLE QVariantMap setNice(int pid, int niceVal);
    Q_INVOKABLE QVariantMap setAffinity(int pid, const QString& coresCsv);
    Q_INVOKABLE QVariantMap setCgroupLimit(int pid, qulonglong memMb, uint cpuPct);

    Q_INVOKABLE QVariantList listServices(const QString& scope);
    Q_INVOKABLE QVariantMap serviceAction(const QString& scope, const QString& unit, const QString& action);
    Q_INVOKABLE QVariantList serviceLogs(const QString& scope, const QString& unit, int lines = 120);
    Q_INVOKABLE QVariantList bootAnalyze();
    Q_INVOKABLE QVariantList listAutostart();
    Q_INVOKABLE QVariantMap toggleAutostart(const QString& filename, bool enabled);

    Q_INVOKABLE QVariantList listContainers();
    Q_INVOKABLE QVariantMap containerAction(const QString& runtime, const QString& id, const QString& action);
    Q_INVOKABLE QVariantList listPorts();

    Q_INVOKABLE QVariantList spikeHistory();
    Q_INVOKABLE QVariantList aboutPc();
    Q_INVOKABLE QVariantList systemLogs(const QString& source, int maxPriority, int lines = 250);
    Q_INVOKABLE QString currentUsername() const;
    Q_INVOKABLE QString exportDiagnosticMarkdown();
    Q_INVOKABLE void copyToClipboard(const QString& text);

    static bool matchesFilter(const QVariantMap& proc, const QString& filterQuery);

signals:
    void metricsUpdated();
    void processesChanged();
    void settingsChanged();
    void hudVisibleChanged();
    void activeSectionChanged();
    void trayConfigChanged();
    void alertTriggered(const QString& title, const QString& message);
    void toggleMainWindowRequested();

private:
    void setupTray();
    void checkAlerts();
    void appendChartPoint(QVariantList& list, double value, int maxLen = 60);
    quint32 computePollMask() const;
    QString buildTrayText() const;
    void updateTrayIcon();

    MmEngine* m_engine = nullptr;
    QTimer m_timer;
    QSystemTrayIcon* m_tray = nullptr;

    QVariantMap m_cpu;
    QVariantMap m_memory;
    QVariantList m_gpus;
    QVariantList m_mounts;
    QVariantList m_diskIo;
    QVariantList m_network;
    QVariantList m_batteries;
    QVariantList m_sensors;
    QVariantList m_processes;
    QVariantList m_applications;

    QVariantList m_cpuHistory;
    QVariantList m_ramHistory;
    QVariantList m_netRxHistory;
    QVariantList m_netTxHistory;

    QString m_processFilter;
    QString m_appFilter;
    QString m_sortField = "cpu_pct";
    bool m_sortDescending = true;
    int m_refreshMs = 1000;

    bool m_alertsEnabled = true;
    double m_cpuTempAlertThreshold = 90.0;
    double m_ramPctAlertThreshold = 92.0;
    qint64 m_lastAlertEpoch = 0;
    bool m_hudVisible = false;
    int m_activePage = 0;
    int m_activePerfTab = 0;
    bool m_mainWindowVisible = true;

    bool m_trayShowCpuTemp = true;
    bool m_trayShowCpuPct = false;
    bool m_trayShowRam = false;
    bool m_trayShowGpu = false;
    bool m_trayShowNet = false;
    QString m_trayIconMode = "icon";
    QString m_lastTrayIconKey;
    QString m_trayText = "Max Monitor";
};
