import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

ColumnLayout {
    id: root
    spacing: 12

    property int activeTab: 0
    property string snapshotPreview: ""
    property bool copied: false

    // Tab bar (wrapping Flow)
    Rectangle {
        Layout.fillWidth: true
        implicitHeight: settingsTabFlow.implicitHeight + 12
        radius: Theme.cardRadius
        color: Theme.surfaceColor
        border.color: Theme.borderColor

        Flow {
            id: settingsTabFlow
            anchors.fill: parent
            anchors.margins: 6
            spacing: 6

            Repeater {
                model: [
                    { title: "Appearance", icon: "qrc:/icons/pc.svg", tag: "#6366f1" },
                    { title: "System Tray", icon: "qrc:/icons/thermometer.svg", tag: "#f43f5e" },
                    { title: "Smart Alerts", icon: "qrc:/icons/alert.svg", tag: "#f59e0b" },
                    { title: "Diagnostics", icon: "qrc:/icons/logs.svg", tag: "#10b981" }
                ]
                ActionButton {
                    text: modelData.title
                    iconSource: modelData.icon
                    tagColor: modelData.tag
                    active: root.activeTab === index
                    onClicked: root.activeTab = index
                }
            }
        }
    }

    ScrollView {
        id: settingsScroll
        Layout.fillWidth: true
        Layout.fillHeight: true
        contentWidth: availableWidth
        clip: true

        ColumnLayout {
            width: settingsScroll.availableWidth
            spacing: 14

            // Tab 0: Appearance
            MetricCard {
                visible: root.activeTab === 0
                Layout.fillWidth: true
                title: "Appearance & Desktop Integration"
                subtitle: "Detected Desktop: " + Theme.desktopEnv + "  •  Corner Radius: " + Theme.cardRadius + "px"

                Rectangle {
                    Layout.fillWidth: true
                    height: 48
                    radius: Theme.controlRadius
                    color: Theme.surfaceAltColor
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        ColumnLayout {
                            spacing: 1
                            Text { text: "Dark Mode"; color: Theme.textPrimary; font.pixelSize: 13; font.weight: Font.DemiBold }
                            Text { text: "Override portal light/dark color scheme"; color: Theme.textSecondary; font.pixelSize: 11 }
                        }
                        Item { Layout.fillWidth: true }
                        Switch { checked: Theme.isDark; onToggled: Theme.toggleDarkMode() }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 48
                    radius: Theme.controlRadius
                    color: Theme.surfaceAltColor
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        ColumnLayout {
                            spacing: 1
                            Text { text: "Compact Floating HUD"; color: Theme.textPrimary; font.pixelSize: 13; font.weight: Font.DemiBold }
                            Text { text: "Always-on-top mini overlay for CPU, RAM, and GPU"; color: Theme.textSecondary; font.pixelSize: 11 }
                        }
                        Item { Layout.fillWidth: true }
                        Switch { checked: Monitor.hudVisible; onToggled: Monitor.hudVisible = checked }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 48
                    radius: Theme.controlRadius
                    color: Theme.surfaceAltColor
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        ColumnLayout {
                            spacing: 1
                            Text { text: "Polling Interval (ms)"; color: Theme.textPrimary; font.pixelSize: 13; font.weight: Font.DemiBold }
                            Text { text: "Lower values update faster; 1000ms recommended"; color: Theme.textSecondary; font.pixelSize: 11 }
                        }
                        Item { Layout.fillWidth: true }
                        SpinBox {
                            from: 250
                            to: 5000
                            stepSize: 250
                            value: Monitor.refreshMs
                            onValueModified: Monitor.refreshMs = value
                        }
                    }
                }
            }

            // Tab 1: System Tray
            MetricCard {
                visible: root.activeTab === 1
                Layout.fillWidth: true
                title: "System Tray Icon & Tooltip"
                subtitle: "Choose what appears on the tray icon itself and in its hover tooltip"

                Text { text: "Tray Icon Mode"; color: Theme.textSecondary; font.pixelSize: 12; font.weight: Font.Bold }
                Flow {
                    Layout.fillWidth: true
                    spacing: 6
                    Repeater {
                        model: [
                            { id: "icon", label: "App Icon", icon: "qrc:/icons/pc.svg", col: "#64748b" },
                            { id: "cpu_temp", label: "CPU Temp", icon: "qrc:/icons/thermometer.svg", col: "#f43f5e" },
                            { id: "cpu_pct", label: "CPU %", icon: "qrc:/icons/cpu.svg", col: "#0ea5e9" },
                            { id: "ram_pct", label: "RAM %", icon: "qrc:/icons/memory.svg", col: "#10b981" },
                            { id: "gpu_temp", label: "GPU Temp", icon: "qrc:/icons/gpu.svg", col: "#8b5cf6" }
                        ]
                        ActionButton {
                            text: modelData.label
                            iconSource: modelData.icon
                            tagColor: modelData.col
                            active: Monitor.trayIconMode === modelData.id
                            onClicked: Monitor.trayIconMode = modelData.id
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 36
                    radius: Theme.controlRadius
                    color: Theme.surfaceAltColor
                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.margins: 12
                        text: "Tooltip Preview: " + Monitor.trayTextPreview
                        color: Theme.accentColor
                        font.pixelSize: 12
                        font.weight: Font.DemiBold
                        elide: Text.ElideRight
                    }
                }

                Text { text: "Tooltip Metrics"; color: Theme.textSecondary; font.pixelSize: 12; font.weight: Font.Bold }

                Repeater {
                    model: [
                        { label: "CPU / System Temperature (°C)", prop: "trayShowCpuTemp" },
                        { label: "CPU Usage (%)", prop: "trayShowCpuPct" },
                        { label: "Memory / RAM (%)", prop: "trayShowRam" },
                        { label: "GPU Usage & Temp", prop: "trayShowGpu" },
                        { label: "Network Throughput (KB/s)", prop: "trayShowNet" }
                    ]
                    Rectangle {
                        Layout.fillWidth: true
                        height: 44
                        radius: Theme.controlRadius
                        color: Theme.surfaceAltColor
                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 12
                            anchors.rightMargin: 12
                            Text { text: modelData.label; color: Theme.textPrimary; font.pixelSize: 13; Layout.fillWidth: true }
                            Switch {
                                checked: Monitor[modelData.prop]
                                onToggled: Monitor[modelData.prop] = checked
                            }
                        }
                    }
                }
            }

            // Tab 2: Smart Alerts
            MetricCard {
                visible: root.activeTab === 2
                Layout.fillWidth: true
                title: "Smart Desktop Alerts"
                subtitle: "Triggers system tray notifications when thresholds are exceeded"

                Rectangle {
                    Layout.fillWidth: true
                    height: 46
                    radius: Theme.controlRadius
                    color: Theme.surfaceAltColor
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        Text { text: "Enable Desktop Alerts"; color: Theme.textPrimary; font.pixelSize: 13; font.weight: Font.DemiBold; Layout.fillWidth: true }
                        Switch {
                            checked: Monitor.alertsEnabled
                            onToggled: Monitor.alertsEnabled = checked
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 48
                    radius: Theme.controlRadius
                    color: Theme.surfaceAltColor
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        Text { text: "Temperature Alert Threshold (°C)"; color: Theme.textPrimary; font.pixelSize: 13; Layout.fillWidth: true }
                        SpinBox {
                            from: 60
                            to: 110
                            value: Monitor.cpuTempAlertThreshold
                            onValueModified: Monitor.cpuTempAlertThreshold = value
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 48
                    radius: Theme.controlRadius
                    color: Theme.surfaceAltColor
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        Text { text: "RAM Usage Alert Threshold (%)"; color: Theme.textPrimary; font.pixelSize: 13; Layout.fillWidth: true }
                        SpinBox {
                            from: 50
                            to: 99
                            value: Monitor.ramPctAlertThreshold
                            onValueModified: Monitor.ramPctAlertThreshold = value
                        }
                    }
                }
            }

            // Tab 3: Diagnostics
            MetricCard {
                visible: root.activeTab === 3
                Layout.fillWidth: true
                title: "Diagnostic Snapshot"
                subtitle: "Generate sanitized Markdown system report for bug reports"

                RowLayout {
                    spacing: 8
                    ActionButton {
                        text: root.copied ? "Copied to Clipboard!" : "Generate & Copy Snapshot"
                        iconSource: "qrc:/icons/copy.svg"
                        tagColor: "#10b981"
                        onClicked: {
                            root.snapshotPreview = Monitor.exportDiagnosticMarkdown();
                            Monitor.copyToClipboard(root.snapshotPreview);
                            root.copied = true;
                        }
                    }
                }

                TextArea {
                    visible: root.snapshotPreview !== ""
                    Layout.fillWidth: true
                    implicitHeight: 280
                    readOnly: true
                    text: root.snapshotPreview
                    color: Theme.textPrimary
                    font.family: "monospace"
                    font.pixelSize: 11
                    background: Rectangle {
                        radius: Theme.controlRadius
                        color: Theme.surfaceAltColor
                    }
                }
            }
        }
    }
}
