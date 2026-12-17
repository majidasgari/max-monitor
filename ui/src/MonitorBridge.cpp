#include "MonitorBridge.h"
#include "max_monitor_core.h"

#include <QApplication>
#include <QClipboard>
#include <QDateTime>
#include <QIcon>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QMenu>
#include <QPainter>
#include <QPixmap>
#include <QProcess>
#include <QSettings>

#include <algorithm>

static QJsonDocument parseJsonAndFree(char* raw) {
    if (!raw) return QJsonDocument();
    QByteArray ba(raw);
    mm_free_string(raw);
    return QJsonDocument::fromJson(ba);
}

MonitorBridge::MonitorBridge(QObject* parent) : QObject(parent) {
    QSettings settings;
    m_activePerfTab = std::clamp(settings.value("ui/activePerfTab", 0).toInt(), 0, 5);
    m_trayShowCpuTemp = settings.value("tray/showCpuTemp", true).toBool();
    m_trayShowCpuPct = settings.value("tray/showCpuPct", false).toBool();
    m_trayShowRam = settings.value("tray/showRam", false).toBool();
    m_trayShowGpu = settings.value("tray/showGpu", false).toBool();
    m_trayShowNet = settings.value("tray/showNet", false).toBool();
    m_trayIconMode = settings.value("tray/iconMode", "icon").toString();
    m_engine = mm_engine_new();
    setupTray();

    connect(&m_timer, &QTimer::timeout, this, &MonitorBridge::pollNow);
    m_timer.start(m_refreshMs);
    pollNow();
}

MonitorBridge::~MonitorBridge() {
    m_timer.stop();
    if (m_engine) {
        mm_engine_free(m_engine);
        m_engine = nullptr;
    }
}

void MonitorBridge::setupTray() {
    if (!QSystemTrayIcon::isSystemTrayAvailable()) {
        return;
    }
    m_tray = new QSystemTrayIcon(QIcon(":/icons/max-monitor.svg"), this);
    auto* menu = new QMenu();
    auto* showAct = menu->addAction("Show / Hide Max Monitor");
    auto* hudAct = menu->addAction("Toggle Compact HUD");
    menu->addSeparator();
    auto* quitAct = menu->addAction("Quit");

    connect(showAct, &QAction::triggered, this, &MonitorBridge::toggleMainWindowRequested);
    connect(hudAct, &QAction::triggered, this, [this]() { setHudVisible(!m_hudVisible); });
    connect(quitAct, &QAction::triggered, qApp, &QApplication::quit);
    connect(m_tray, &QSystemTrayIcon::activated, this, [this](QSystemTrayIcon::ActivationReason reason) {
        if (reason == QSystemTrayIcon::Trigger) {
            emit toggleMainWindowRequested();
        }
    });

    m_tray->setContextMenu(menu);
    m_tray->setToolTip("Max Monitor");
    m_tray->show();
}

quint32 MonitorBridge::computePollMask() const {
    quint32 mask = MM_POLL_SENSORS; // Always monitor temperatures
    if (m_mainWindowVisible) {
        if (m_activePage == 0) {
            switch (m_activePerfTab) {
                case 0: mask |= MM_POLL_CPU; break;
                case 1: mask |= MM_POLL_MEMORY; break;
                case 2: mask |= MM_POLL_GPU; break;
                case 3: mask |= MM_POLL_STORAGE; break;
                case 4: mask |= MM_POLL_NETWORK; break;
                case 5: mask |= MM_POLL_BATTERY; break;
                default: break;
            }
        } else if (m_activePage == 1) {
            mask |= MM_POLL_PROCESSES;
        } else if (m_activePage == 2) {
            mask |= MM_POLL_PROCESSES | MM_POLL_CPU;
        } else if (m_activePage == 7) {
            mask |= MM_POLL_SPIKE;
        }
    }
    if (m_hudVisible) {
        mask |= MM_POLL_CPU | MM_POLL_MEMORY | MM_POLL_GPU;
    }
    if (m_tray) {
        if (m_trayShowCpuPct || m_trayIconMode == "cpu_pct") mask |= MM_POLL_CPU;
        if (m_trayShowRam || m_trayIconMode == "ram_pct") mask |= MM_POLL_MEMORY;
        if (m_trayShowGpu || m_trayIconMode == "gpu_temp") mask |= MM_POLL_GPU;
        if (m_trayShowNet) mask |= MM_POLL_NETWORK;
    }
    return mask;
}

QString MonitorBridge::buildTrayText() const {
    QStringList parts;
    if (m_trayShowCpuTemp) {
        double maxTemp = 0.0;
        for (const QVariant& v : m_sensors) {
            const QVariantMap s = v.toMap();
            if (s.value("kind").toString() == "temp") {
                maxTemp = std::max(maxTemp, s.value("value").toDouble());
            }
        }
        parts << QString("Temp: %1°C").arg(maxTemp, 0, 'f', 1);
    }
    if (m_trayShowCpuPct) {
        parts << QString("CPU: %1%").arg(m_cpu.value("total_pct").toDouble(), 0, 'f', 1);
    }
    if (m_trayShowRam) {
        const double tot = m_memory.value("total_bytes").toDouble();
        const double used = m_memory.value("used_bytes").toDouble();
        const double pct = tot > 0.0 ? (used / tot * 100.0) : 0.0;
        parts << QString("RAM: %1%").arg(pct, 0, 'f', 0);
    }
    if (m_trayShowGpu) {
        if (!m_gpus.isEmpty()) {
            const QVariantMap g = m_gpus.first().toMap();
            parts << QString("GPU: %1% %2°C")
                         .arg(g.value("util_pct").toDouble(), 0, 'f', 0)
                         .arg(g.value("temp_c").toDouble(), 0, 'f', 0);
        } else {
            parts << "GPU: N/A";
        }
    }
    if (m_trayShowNet) {
        double rx = 0.0;
        double tx = 0.0;
        for (const QVariant& v : m_network) {
            const QVariantMap n = v.toMap();
            if (n.value("kind").toString() != "Virtual") {
                rx += n.value("rx_bps").toDouble() / 1024.0;
                tx += n.value("tx_bps").toDouble() / 1024.0;
            }
        }
        parts << QString("Net: ↓%1 ↑%2 KB/s").arg(rx, 0, 'f', 0).arg(tx, 0, 'f', 0);
    }
    if (parts.isEmpty()) return "Max Monitor";
    return "Max Monitor — " + parts.join(" | ");
}

void MonitorBridge::pollNow() {
    if (!m_engine) return;
    const quint32 mask = computePollMask();
    const QJsonDocument doc = parseJsonAndFree(mm_engine_poll_section_json(m_engine, mask));
    if (!doc.isObject()) return;

    const QJsonObject root = doc.object();
    if (root.contains("sensors")) m_sensors = root.value("sensors").toArray().toVariantList();
    if (root.contains("cpu")) {
        m_cpu = root.value("cpu").toObject().toVariantMap();
        appendChartPoint(m_cpuHistory, m_cpu.value("total_pct").toDouble());
    }
    if (root.contains("memory")) {
        m_memory = root.value("memory").toObject().toVariantMap();
        const double memTotal = m_memory.value("total_bytes").toDouble();
        const double memUsed = m_memory.value("used_bytes").toDouble();
        const double ramPct = memTotal > 0.0 ? (memUsed / memTotal * 100.0) : 0.0;
        appendChartPoint(m_ramHistory, ramPct);
    }
    if (root.contains("gpus")) m_gpus = root.value("gpus").toArray().toVariantList();
    if (root.contains("mounts")) m_mounts = root.value("mounts").toArray().toVariantList();
    if (root.contains("disk_io")) m_diskIo = root.value("disk_io").toArray().toVariantList();
    if (root.contains("network")) {
        m_network = root.value("network").toArray().toVariantList();
        double totalRx = 0.0;
        double totalTx = 0.0;
        for (const QVariant& v : m_network) {
            const QVariantMap n = v.toMap();
            if (n.value("kind").toString() != "Virtual") {
                totalRx += n.value("rx_bps").toDouble();
                totalTx += n.value("tx_bps").toDouble();
            }
        }
        appendChartPoint(m_netRxHistory, totalRx / 1024.0);
        appendChartPoint(m_netTxHistory, totalTx / 1024.0);
    }
    if (root.contains("batteries")) m_batteries = root.value("batteries").toArray().toVariantList();

    const bool hasProcs = root.contains("processes");
    if (hasProcs) {
        m_processes = root.value("processes").toArray().toVariantList();
    }
    if (root.contains("applications")) {
        m_applications = root.value("applications").toArray().toVariantList();
    }

    m_trayText = buildTrayText();
    if (m_tray) {
        m_tray->setToolTip(m_trayText);
        updateTrayIcon();
    }

    checkAlerts();
    emit metricsUpdated();
    if (hasProcs) {
        emit processesChanged();
    }
}

void MonitorBridge::appendChartPoint(QVariantList& list, double value, int maxLen) {
    list.append(value);
    while (list.size() > maxLen) {
        list.removeFirst();
    }
}

void MonitorBridge::checkAlerts() {
    if (!m_alertsEnabled) return;
    const qint64 now = QDateTime::currentSecsSinceEpoch();
    if (now - m_lastAlertEpoch < 60) return;

    double maxTemp = 0.0;
    for (const QVariant& v : m_sensors) {
        const QVariantMap s = v.toMap();
        if (s.value("kind").toString() == "temp") {
            maxTemp = std::max(maxTemp, s.value("value").toDouble());
        }
    }
    if (maxTemp >= m_cpuTempAlertThreshold) {
        m_lastAlertEpoch = now;
        const QString title = "High Temperature Alert";
        const QString msg = QString("Sensor reached %1°C (threshold %2°C)")
                                .arg(maxTemp, 0, 'f', 1)
                                .arg(m_cpuTempAlertThreshold, 0, 'f', 0);
        emit alertTriggered(title, msg);
        if (m_tray) m_tray->showMessage(title, msg, QSystemTrayIcon::Warning, 4000);
        return;
    }

    const double memTotal = m_memory.value("total_bytes").toDouble();
    const double memUsed = m_memory.value("used_bytes").toDouble();
    const double ramPct = memTotal > 0.0 ? (memUsed / memTotal * 100.0) : 0.0;
    if (ramPct >= m_ramPctAlertThreshold) {
        m_lastAlertEpoch = now;
        const QString title = "High Memory Usage Alert";
        const QString msg = QString("RAM usage reached %1% (threshold %2%)")
                                .arg(ramPct, 0, 'f', 1)
                                .arg(m_ramPctAlertThreshold, 0, 'f', 0);
        emit alertTriggered(title, msg);
        if (m_tray) m_tray->showMessage(title, msg, QSystemTrayIcon::Warning, 4000);
    }
}

bool MonitorBridge::matchesFilter(const QVariantMap& proc, const QString& filterQuery) {
    const QString q = filterQuery.trimmed();
    if (q.isEmpty()) return true;

    const QStringList tokens = q.split(' ', Qt::SkipEmptyParts);
    for (const QString& tok : tokens) {
        const QString lower = tok.toLower();
        if (lower.startsWith("ram:>")) {
            QString valStr = lower.mid(5);
            double mult = 1024.0 * 1024.0;
            if (valStr.endsWith("gb")) {
                mult = 1024.0 * 1024.0 * 1024.0;
                valStr.chop(2);
            } else if (valStr.endsWith("mb")) {
                valStr.chop(2);
            }
            bool ok = false;
            double threshold = valStr.toDouble(&ok) * mult;
            if (ok && proc.value("rss_bytes").toDouble() <= threshold) return false;
        } else if (lower.startsWith("cpu:>")) {
            bool ok = false;
            double threshold = lower.mid(5).toDouble(&ok);
            if (ok && proc.value("cpu_pct").toDouble() <= threshold) return false;
        } else if (lower.startsWith("state:")) {
            const QString st = lower.mid(6);
            if (!proc.value("state").toString().toLower().startsWith(st)) return false;
        } else if (lower.startsWith("badge:")) {
            const QString bd = lower.mid(6);
            if (!proc.value("runtime_badge").toString().toLower().contains(bd)) return false;
        } else if (lower.startsWith("user:")) {
            const QString us = lower.mid(5);
            if (!proc.value("user").toString().toLower().contains(us)) return false;
        } else {
            const QString name = proc.value("name").toString().toLower();
            const QString cmd = proc.value("cmdline").toString().toLower();
            const QString pid = QString::number(proc.value("pid").toInt());
            if (!name.contains(lower) && !cmd.contains(lower) && !pid.contains(lower)) {
                return false;
            }
        }
    }
    return true;
}

QVariantList MonitorBridge::filteredProcesses() const {
    QVariantList out;
    for (const QVariant& v : m_processes) {
        const QVariantMap p = v.toMap();
        if (matchesFilter(p, m_processFilter)) {
            out.append(p);
        }
    }
    std::sort(out.begin(), out.end(), [this](const QVariant& a, const QVariant& b) {
        const QVariantMap ma = a.toMap();
        const QVariantMap mb = b.toMap();
        if (m_sortField == "name") {
            const int cmp = QString::compare(ma.value("name").toString(), mb.value("name").toString(), Qt::CaseInsensitive);
            return m_sortDescending ? (cmp > 0) : (cmp < 0);
        }
        const double va = ma.value(m_sortField).toDouble();
        const double vb = mb.value(m_sortField).toDouble();
        return m_sortDescending ? (va > vb) : (va < vb);
    });
    return out;
}

QVariantList MonitorBridge::processTree() const {
    QMap<int, QVariantMap> byPid;
    QMap<int, QList<int>> children;
    for (const QVariant& v : m_processes) {
        const QVariantMap p = v.toMap();
        const int pid = p.value("pid").toInt();
        const int ppid = p.value("ppid").toInt();
        byPid.insert(pid, p);
        children[ppid].append(pid);
    }

    QVariantList out;
    QSet<int> visited;
    std::function<void(int, int)> dfs = [&](int pid, int depth) {
        if (visited.contains(pid) || !byPid.contains(pid)) return;
        visited.insert(pid);
        QVariantMap row = byPid.value(pid);
        row["depth"] = depth;
        if (matchesFilter(row, m_processFilter)) {
            out.append(row);
        }
        const QList<int> ch = children.value(pid);
        for (int c : ch) {
            dfs(c, depth + 1);
        }
    };

    for (const QVariant& v : m_processes) {
        const QVariantMap p = v.toMap();
        const int pid = p.value("pid").toInt();
        const int ppid = p.value("ppid").toInt();
        if (!byPid.contains(ppid) || ppid == pid) {
            dfs(pid, 0);
        }
    }
    return out;
}

QVariantList MonitorBridge::filteredApplications() const {
    const QString q = m_appFilter.trimmed().toLower();
    if (q.isEmpty()) return m_applications;
    QVariantList out;
    for (const QVariant& v : m_applications) {
        const QVariantMap a = v.toMap();
        if (a.value("name").toString().toLower().contains(q) ||
            a.value("runtime_badge").toString().toLower().contains(q)) {
            out.append(a);
        }
    }
    return out;
}

QVariantList MonitorBridge::groupedApps() const {
    QMap<QString, QVariantMap> groups;
    for (const QVariant& v : m_processes) {
        const QVariantMap p = v.toMap();
        if (!matchesFilter(p, m_processFilter)) continue;
        const QString grp = p.value("app_group").toString();
        auto it = groups.find(grp);
        if (it == groups.end()) {
            QVariantMap entry;
            entry["app_group"] = grp;
            entry["runtime_badge"] = p.value("runtime_badge");
            entry["cpu_pct"] = p.value("cpu_pct").toDouble();
            entry["rss_bytes"] = p.value("rss_bytes").toDouble();
            entry["count"] = 1;
            entry["lead_pid"] = p.value("pid").toInt();
            groups.insert(grp, entry);
        } else {
            it.value()["cpu_pct"] = it.value()["cpu_pct"].toDouble() + p.value("cpu_pct").toDouble();
            it.value()["rss_bytes"] = it.value()["rss_bytes"].toDouble() + p.value("rss_bytes").toDouble();
            it.value()["count"] = it.value()["count"].toInt() + 1;
        }
    }
    QVariantList out = QVariantList();
    for (const QVariantMap& g : groups) {
        out.append(g);
    }
    std::sort(out.begin(), out.end(), [](const QVariant& a, const QVariant& b) {
        return a.toMap().value("cpu_pct").toDouble() > b.toMap().value("cpu_pct").toDouble();
    });
    return out;
}

void MonitorBridge::setProcessFilter(const QString& f) {
    if (m_processFilter != f) {
        m_processFilter = f;
        emit processesChanged();
    }
}

void MonitorBridge::setAppFilter(const QString& f) {
    if (m_appFilter != f) {
        m_appFilter = f;
        emit processesChanged();
    }
}

void MonitorBridge::setSortField(const QString& f) {
    if (m_sortField != f) {
        m_sortField = f;
        emit processesChanged();
    }
}

void MonitorBridge::setSortDescending(bool desc) {
    if (m_sortDescending != desc) {
        m_sortDescending = desc;
        emit processesChanged();
    }
}

void MonitorBridge::setRefreshMs(int ms) {
    const int clamped = std::clamp(ms, 250, 10000);
    if (m_refreshMs != clamped) {
        m_refreshMs = clamped;
        m_timer.setInterval(m_refreshMs);
        emit settingsChanged();
    }
}

void MonitorBridge::setAlertsEnabled(bool e) {
    if (m_alertsEnabled != e) {
        m_alertsEnabled = e;
        emit settingsChanged();
    }
}

void MonitorBridge::setCpuTempAlertThreshold(double t) {
    m_cpuTempAlertThreshold = t;
    emit settingsChanged();
}

void MonitorBridge::setRamPctAlertThreshold(double p) {
    m_ramPctAlertThreshold = p;
    emit settingsChanged();
}

void MonitorBridge::setHudVisible(bool v) {
    if (m_hudVisible != v) {
        m_hudVisible = v;
        emit hudVisibleChanged();
        pollNow();
    }
}

void MonitorBridge::setActivePage(int page) {
    if (m_activePage != page) {
        m_activePage = page;
        emit activeSectionChanged();
        pollNow();
    }
}

void MonitorBridge::setActivePerfTab(int tab) {
    const int clamped = std::clamp(tab, 0, 5);
    if (m_activePerfTab != clamped) {
        m_activePerfTab = clamped;
        QSettings settings;
        settings.setValue("ui/activePerfTab", m_activePerfTab);
        emit activeSectionChanged();
        pollNow();
    }
}

void MonitorBridge::setMainWindowVisible(bool vis) {
    if (m_mainWindowVisible != vis) {
        m_mainWindowVisible = vis;
        emit activeSectionChanged();
        if (vis) pollNow();
    }
}

void MonitorBridge::setTrayShowCpuTemp(bool v) {
    if (m_trayShowCpuTemp != v) {
        m_trayShowCpuTemp = v;
        QSettings().setValue("tray/showCpuTemp", v);
        emit trayConfigChanged();
        pollNow();
    }
}

void MonitorBridge::setTrayShowCpuPct(bool v) {
    if (m_trayShowCpuPct != v) {
        m_trayShowCpuPct = v;
        QSettings().setValue("tray/showCpuPct", v);
        emit trayConfigChanged();
        pollNow();
    }
}

void MonitorBridge::setTrayShowRam(bool v) {
    if (m_trayShowRam != v) {
        m_trayShowRam = v;
        QSettings().setValue("tray/showRam", v);
        emit trayConfigChanged();
        pollNow();
    }
}

void MonitorBridge::setTrayShowGpu(bool v) {
    if (m_trayShowGpu != v) {
        m_trayShowGpu = v;
        QSettings().setValue("tray/showGpu", v);
        emit trayConfigChanged();
        pollNow();
    }
}

void MonitorBridge::setTrayShowNet(bool v) {
    if (m_trayShowNet != v) {
        m_trayShowNet = v;
        QSettings().setValue("tray/showNet", v);
        emit trayConfigChanged();
        pollNow();
    }
}

void MonitorBridge::setTrayIconMode(const QString& mode) {
    if (m_trayIconMode != mode) {
        m_trayIconMode = mode;
        m_lastTrayIconKey.clear();
        QSettings().setValue("tray/iconMode", mode);
        emit trayConfigChanged();
        pollNow();
    }
}

void MonitorBridge::updateTrayIcon() {
    if (!m_tray) return;
    if (m_trayIconMode == "icon") {
        if (m_lastTrayIconKey != "icon") {
            m_lastTrayIconKey = "icon";
            m_tray->setIcon(QIcon(":/icons/max-monitor.svg"));
        }
        return;
    }

    QString label = "--";
    QColor accent("#38bdf8");

    if (m_trayIconMode == "cpu_temp") {
        double maxTemp = 0.0;
        for (const QVariant& v : m_sensors) {
            const QVariantMap s = v.toMap();
            if (s.value("kind").toString() == "temp") {
                maxTemp = std::max(maxTemp, s.value("value").toDouble());
            }
        }
        const int t = qRound(maxTemp);
        label = QString("%1°").arg(t);
        accent = (t >= 85) ? QColor("#ef4444") : (t >= 70 ? QColor("#f59e0b") : QColor("#34d399"));
    } else if (m_trayIconMode == "cpu_pct") {
        const int pct = qRound(m_cpu.value("total_pct").toDouble());
        label = (pct >= 100) ? "99%" : QString("%1%").arg(pct);
        accent = (pct >= 85) ? QColor("#ef4444") : (pct >= 50 ? QColor("#f59e0b") : QColor("#38bdf8"));
    } else if (m_trayIconMode == "ram_pct") {
        const double tot = m_memory.value("total_bytes").toDouble();
        const double used = m_memory.value("used_bytes").toDouble();
        const int pct = tot > 0.0 ? qRound(used / tot * 100.0) : 0;
        label = (pct >= 100) ? "99%" : QString("%1%").arg(pct);
        accent = (pct >= 90) ? QColor("#ef4444") : (pct >= 75 ? QColor("#f59e0b") : QColor("#34d399"));
    } else if (m_trayIconMode == "gpu_temp") {
        if (!m_gpus.isEmpty()) {
            const int t = qRound(m_gpus.first().toMap().value("temp_c").toDouble());
            label = QString("%1°").arg(t);
            accent = (t >= 85) ? QColor("#ef4444") : (t >= 70 ? QColor("#f59e0b") : QColor("#a78bfa"));
        }
    }

    const QString key = m_trayIconMode + ":" + label + ":" + accent.name();
    if (key == m_lastTrayIconKey) {
        return; // Avoid redundant D-Bus pixmap updates when value hasn't changed
    }
    m_lastTrayIconKey = key;

    QPixmap pm(32, 32);
    pm.fill(Qt::transparent);
    QPainter p(&pm);
    p.setRenderHint(QPainter::Antialiasing, true);
    p.setBrush(QColor("#0f172a"));
    p.setPen(QPen(accent, 2.0));
    p.drawRoundedRect(1, 1, 30, 30, 7, 7);

    QFont f = p.font();
    f.setBold(true);
    f.setPixelSize(label.length() >= 3 ? 12 : 14);
    p.setFont(f);
    p.setPen(accent);
    p.drawText(pm.rect(), Qt::AlignCenter, label);
    p.end();

    m_tray->setIcon(QIcon(pm));
}

QVariantMap MonitorBridge::inspectProcess(int pid) {
    return parseJsonAndFree(mm_engine_inspect_process_json(m_engine, pid)).object().toVariantMap();
}

QVariantMap MonitorBridge::processAction(int pid, const QString& action) {
    const QByteArray act = action.toUtf8();
    const QVariantMap res = parseJsonAndFree(mm_engine_process_action(pid, act.constData())).object().toVariantMap();
    pollNow();
    return res;
}

QVariantMap MonitorBridge::appAction(const QVariantList& pids, const QString& action) {
    const QByteArray act = action.toUtf8();
    int okCount = 0;
    QString lastErr;
    for (const QVariant& v : pids) {
        const int pid = v.toInt();
        if (pid <= 1) continue;
        const QVariantMap r = parseJsonAndFree(mm_engine_process_action(pid, act.constData())).object().toVariantMap();
        if (r.value("ok").toBool()) {
            okCount++;
        } else {
            lastErr = r.value("error").toString();
        }
    }
    pollNow();
    QVariantMap out;
    out["ok"] = okCount > 0;
    out["error"] = okCount > 0 ? QString() : (lastErr.isEmpty() ? "No processes affected" : lastErr);
    return out;
}

QVariantMap MonitorBridge::setNice(int pid, int niceVal) {
    const QVariantMap res = parseJsonAndFree(mm_engine_set_nice(pid, niceVal)).object().toVariantMap();
    pollNow();
    return res;
}

QVariantMap MonitorBridge::setAffinity(int pid, const QString& coresCsv) {
    const QByteArray csv = coresCsv.toUtf8();
    return parseJsonAndFree(mm_engine_set_affinity(pid, csv.constData())).object().toVariantMap();
}

QVariantMap MonitorBridge::setCgroupLimit(int pid, qulonglong memMb, uint cpuPct) {
    return parseJsonAndFree(mm_engine_set_cgroup_limit(pid, memMb, cpuPct)).object().toVariantMap();
}

QVariantList MonitorBridge::listServices(const QString& scope) {
    const QByteArray s = scope.toUtf8();
    return parseJsonAndFree(mm_engine_list_services_json(s.constData())).array().toVariantList();
}

QVariantMap MonitorBridge::serviceAction(const QString& scope, const QString& unit, const QString& action) {
    const QByteArray s = scope.toUtf8();
    const QByteArray u = unit.toUtf8();
    const QByteArray a = action.toUtf8();
    return parseJsonAndFree(mm_engine_service_action(s.constData(), u.constData(), a.constData())).object().toVariantMap();
}

QVariantList MonitorBridge::serviceLogs(const QString& scope, const QString& unit, int lines) {
    const QByteArray s = scope.toUtf8();
    const QByteArray u = unit.toUtf8();
    return parseJsonAndFree(mm_engine_service_logs_json(s.constData(), u.constData(), static_cast<uint32_t>(lines))).array().toVariantList();
}

QVariantList MonitorBridge::bootAnalyze() {
    return parseJsonAndFree(mm_engine_boot_analyze_json()).array().toVariantList();
}

QVariantList MonitorBridge::listAutostart() {
    return parseJsonAndFree(mm_engine_list_autostart_json()).array().toVariantList();
}

QVariantMap MonitorBridge::toggleAutostart(const QString& filename, bool enabled) {
    const QByteArray f = filename.toUtf8();
    return parseJsonAndFree(mm_engine_toggle_autostart(f.constData(), enabled ? 1 : 0)).object().toVariantMap();
}

QVariantList MonitorBridge::listContainers() {
    return parseJsonAndFree(mm_engine_list_containers_json()).array().toVariantList();
}

QVariantMap MonitorBridge::containerAction(const QString& runtime, const QString& id, const QString& action) {
    const QByteArray r = runtime.toUtf8();
    const QByteArray i = id.toUtf8();
    const QByteArray a = action.toUtf8();
    return parseJsonAndFree(mm_engine_container_action(r.constData(), i.constData(), a.constData())).object().toVariantMap();
}

QVariantList MonitorBridge::listPorts() {
    return parseJsonAndFree(mm_engine_list_ports_json()).array().toVariantList();
}

QVariantList MonitorBridge::spikeHistory() {
    return parseJsonAndFree(mm_engine_history_json(m_engine)).array().toVariantList();
}

QVariantList MonitorBridge::aboutPc() {
    return parseJsonAndFree(mm_engine_about_pc_json()).array().toVariantList();
}

QVariantList MonitorBridge::systemLogs(const QString& source, int maxPriority, int lines) {
    const QByteArray s = source.toUtf8();
    const uint8_t prio = static_cast<uint8_t>(std::clamp(maxPriority, 0, 7));
    return parseJsonAndFree(mm_engine_system_logs_json(s.constData(), prio, static_cast<uint32_t>(lines)))
        .array()
        .toVariantList();
}

QString MonitorBridge::currentUsername() const {
    return qEnvironmentVariable("USER", "maxv");
}

QString MonitorBridge::exportDiagnosticMarkdown() {
    char* raw = mm_engine_diagnostic_markdown(m_engine);
    if (!raw) return QString();
    QString md = QString::fromUtf8(raw);
    mm_free_string(raw);
    return md;
}

void MonitorBridge::copyToClipboard(const QString& text) {
    if (auto* cb = QApplication::clipboard()) {
        cb->setText(text);
    }
}
