import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

ColumnLayout {
    id: root
    spacing: 12

    property int perfTab: Monitor.activePerfTab
    onPerfTabChanged: Monitor.activePerfTab = perfTab

    function formatBytes(b) {
        if (!b || b <= 0) return "0 B";
        const units = ["B", "KiB", "MiB", "GiB", "TiB"];
        let i = 0;
        let val = b;
        while (val >= 1024 && i < units.length - 1) {
            val /= 1024;
            i++;
        }
        return val.toFixed(1) + " " + units[i];
    }

    function formatRate(bps) {
        return formatBytes(bps) + "/s";
    }

    // Performance Sub-Tab Bar (wrapping Flow for full responsiveness)
    Rectangle {
        Layout.fillWidth: true
        implicitHeight: perfTabFlow.implicitHeight + 12
        radius: Theme.cardRadius
        color: Theme.surfaceColor
        border.color: Theme.borderColor

        Flow {
            id: perfTabFlow
            anchors.fill: parent
            anchors.margins: 6
            spacing: 6

            Repeater {
                model: [
                    { title: "CPU", icon: "qrc:/icons/cpu.svg", tag: "#0ea5e9" },
                    { title: "Memory", icon: "qrc:/icons/memory.svg", tag: "#10b981" },
                    { title: "GPU", icon: "qrc:/icons/gpu.svg", tag: "#8b5cf6" },
                    { title: "Storage", icon: "qrc:/icons/storage.svg", tag: "#f59e0b" },
                    { title: "Network", icon: "qrc:/icons/network.svg", tag: "#06b6d4" },
                    { title: "Power & Sensors", icon: "qrc:/icons/thermometer.svg", tag: "#f43f5e" }
                ]
                ActionButton {
                    text: modelData.title
                    iconSource: modelData.icon
                    tagColor: modelData.tag
                    active: root.perfTab === index
                    onClicked: root.perfTab = index
                }
            }
        }
    }

    StackLayout {
        Layout.fillWidth: true
        Layout.fillHeight: true
        currentIndex: root.perfTab

        // Tab 0: CPU
        ScrollView {
            id: cpuScroll
            contentWidth: availableWidth
            clip: true
            ColumnLayout {
                width: cpuScroll.availableWidth
                spacing: 14

                MetricCard {
                    Layout.fillWidth: true
                    title: "CPU — " + (Monitor.cpu.model || "Processor")
                    subtitle: "Governor: " + (Monitor.cpu.governor || "unknown") +
                              "  •  Load: " + (Monitor.cpu.load_1 || 0).toFixed(2) + ", " +
                              (Monitor.cpu.load_5 || 0).toFixed(2) + ", " +
                              (Monitor.cpu.load_15 || 0).toFixed(2) +
                              (Monitor.cpu.power_watts !== null && Monitor.cpu.power_watts !== undefined
                                ? "  •  " + Number(Monitor.cpu.power_watts).toFixed(1) + " W" : "")

                    RowLayout {
                        Layout.fillWidth: true
                        Text {
                            text: (Monitor.cpu.total_pct || 0).toFixed(1) + "%"
                            color: Theme.accentColor
                            font.pixelSize: 34
                            font.weight: Font.Bold
                        }
                        Item { Layout.fillWidth: true }
                        RowLayout {
                            spacing: 6
                            Repeater {
                                model: [
                                    { id: "power-saver", label: "Saver", col: "#10b981" },
                                    { id: "balanced", label: "Balanced", col: "#0ea5e9" },
                                    { id: "performance", label: "Perf", col: "#f43f5e" }
                                ]
                                ActionButton {
                                    text: modelData.label
                                    iconSource: "qrc:/icons/power.svg"
                                    tagColor: modelData.col
                                    active: Theme.activePowerProfile === modelData.id
                                    implicitHeight: 30
                                    onClicked: Theme.setPowerProfile(modelData.id)
                                }
                            }
                        }
                    }

                    LiveChart {
                        Layout.fillWidth: true
                        implicitHeight: 190
                        visible: root.perfTab === 0
                        values: Monitor.cpuHistory
                        lineColor: Theme.accentColor
                        maxValue: 100
                    }

                    Flow {
                        Layout.fillWidth: true
                        spacing: 8
                        Repeater {
                            model: Monitor.cpu.core_pcts || []
                            Rectangle {
                                width: 88
                                height: 46
                                radius: Theme.controlRadius
                                color: Theme.surfaceAltColor
                                ColumnLayout {
                                    anchors.fill: parent
                                    anchors.margins: 6
                                    spacing: 3
                                    Text {
                                        property var freqs: Monitor.cpu.core_freqs_mhz || []
                                        text: "Core " + index + " • " + Number(modelData).toFixed(0) + "%"
                                        color: Theme.textPrimary
                                        font.pixelSize: 11
                                        font.weight: Font.DemiBold
                                    }
                                    Rectangle {
                                        Layout.fillWidth: true
                                        height: 6
                                        radius: 3
                                        color: Theme.borderColor
                                        Rectangle {
                                            width: parent.width * Math.min(1, Math.max(0, modelData / 100.0))
                                            height: parent.height
                                            radius: 3
                                            color: modelData > 85 ? "#ef4444" : Theme.accentColor
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Tab 1: Memory
        ScrollView {
            id: memScroll
            contentWidth: availableWidth
            clip: true
            ColumnLayout {
                width: memScroll.availableWidth
                spacing: 14

                MetricCard {
                    id: memCard
                    Layout.fillWidth: true
                    title: "Memory, Swap & ZRAM"
                    subtitle: "Cached: " + root.formatBytes(Monitor.memory.cached_bytes) +
                              "  •  Buffers: " + root.formatBytes(Monitor.memory.buffers_bytes) +
                              "  •  PSI avg10: " + (Monitor.memory.psi_some_avg10 || 0).toFixed(2)

                    property real usedBytes: Monitor.memory.used_bytes || 0
                    property real totalBytes: Monitor.memory.total_bytes || 1
                    property real ramPct: (usedBytes / totalBytes) * 100.0

                    RowLayout {
                        Layout.fillWidth: true
                        Text {
                            text: memCard.ramPct.toFixed(1) + "%"
                            color: "#34d399"
                            font.pixelSize: 34
                            font.weight: Font.Bold
                        }
                        Text {
                            text: root.formatBytes(memCard.usedBytes) + " / " + root.formatBytes(memCard.totalBytes)
                            color: Theme.textSecondary
                            font.pixelSize: 14
                        }
                        Item { Layout.fillWidth: true }
                    }

                    LiveChart {
                        Layout.fillWidth: true
                        implicitHeight: 200
                        visible: root.perfTab === 1
                        values: Monitor.ramHistory
                        lineColor: "#34d399"
                        maxValue: 100
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 20
                        Text {
                            text: "Swap: " + root.formatBytes(Monitor.memory.swap_used_bytes) + " / " + root.formatBytes(Monitor.memory.swap_total_bytes)
                            color: Theme.textPrimary
                            font.pixelSize: 13
                        }
                        Text {
                            visible: (Monitor.memory.zram_orig_bytes || 0) > 0
                            text: "ZRAM: " + root.formatBytes(Monitor.memory.zram_comp_bytes) + " (orig " + root.formatBytes(Monitor.memory.zram_orig_bytes) + ")"
                            color: Theme.textPrimary
                            font.pixelSize: 13
                        }
                    }
                }
            }
        }

        // Tab 2: GPU
        ScrollView {
            id: gpuScroll
            contentWidth: availableWidth
            clip: true
            ColumnLayout {
                width: gpuScroll.availableWidth
                spacing: 14

                MetricCard {
                    Layout.fillWidth: true
                    title: "Graphics Adapters (GPU)"
                    subtitle: Monitor.gpus.length > 0 ? "Detected " + Monitor.gpus.length + " adapter(s)" : "No discrete or DRM GPU metrics exposed"

                    Repeater {
                        model: Monitor.gpus
                        Rectangle {
                            Layout.fillWidth: true
                            height: 92
                            radius: Theme.controlRadius
                            color: Theme.surfaceAltColor
                            ColumnLayout {
                                anchors.fill: parent
                                anchors.margins: 12
                                spacing: 6
                                RowLayout {
                                    Layout.fillWidth: true
                                    Text {
                                        text: modelData.name
                                        color: Theme.textPrimary
                                        font.pixelSize: 15
                                        font.weight: Font.Bold
                                    }
                                    Badge { text: modelData.vendor; badgeColor: "#a78bfa" }
                                    Item { Layout.fillWidth: true }
                                    Text {
                                        text: Number(modelData.util_pct).toFixed(0) + "%  •  " + Number(modelData.temp_c).toFixed(0) + "°C"
                                        color: Theme.textPrimary
                                        font.pixelSize: 16
                                        font.weight: Font.Bold
                                    }
                                }
                                Text {
                                    text: "VRAM: " + Number(modelData.vram_used_mb).toFixed(0) + " / " + Number(modelData.vram_total_mb).toFixed(0) + " MiB" +
                                          (modelData.power_watts > 0 ? "  •  Power: " + Number(modelData.power_watts).toFixed(1) + " W" : "") +
                                          (modelData.fan_pct !== null ? "  •  Fan: " + Number(modelData.fan_pct).toFixed(0) + "%" : "")
                                    color: Theme.textSecondary
                                    font.pixelSize: 13
                                }
                            }
                        }
                    }
                }
            }
        }

        // Tab 3: Storage
        ScrollView {
            id: storageScroll
            contentWidth: availableWidth
            clip: true
            ColumnLayout {
                width: storageScroll.availableWidth
                spacing: 14

                MetricCard {
                    Layout.fillWidth: true
                    title: "Disk I/O & Mounted Filesystems"
                    subtitle: "Live read/write rates and capacity"

                    Repeater {
                        model: Monitor.diskIo
                        RowLayout {
                            Layout.fillWidth: true
                            Text { text: modelData.name; color: Theme.textPrimary; font.pixelSize: 13; font.weight: Font.DemiBold }
                            Item { Layout.fillWidth: true }
                            Text {
                                text: "Read: " + root.formatRate(modelData.read_bps) + "   •   Write: " + root.formatRate(modelData.write_bps)
                                color: Theme.accentColor
                                font.pixelSize: 13
                                font.weight: Font.DemiBold
                            }
                        }
                    }

                    Repeater {
                        model: Monitor.mounts
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 4
                            RowLayout {
                                Layout.fillWidth: true
                                Text { text: modelData.mount_point + " (" + modelData.fs_type + ") — " + modelData.device; color: Theme.textPrimary; font.pixelSize: 13 }
                                Item { Layout.fillWidth: true }
                                Text {
                                    text: root.formatBytes(modelData.used_bytes) + " / " + root.formatBytes(modelData.total_bytes)
                                    color: Theme.textSecondary
                                    font.pixelSize: 12
                                }
                            }
                            Rectangle {
                                Layout.fillWidth: true
                                height: 8
                                radius: 4
                                color: Theme.surfaceAltColor
                                Rectangle {
                                    property real pct: modelData.total_bytes > 0 ? (modelData.used_bytes / modelData.total_bytes) : 0
                                    width: parent.width * Math.min(1, pct)
                                    height: parent.height
                                    radius: 4
                                    color: pct > 0.9 ? "#ef4444" : Theme.accentColor
                                }
                            }
                        }
                    }
                }
            }
        }

        // Tab 4: Network
        ScrollView {
            id: netScroll
            contentWidth: availableWidth
            clip: true
            ColumnLayout {
                width: netScroll.availableWidth
                spacing: 14

                MetricCard {
                    Layout.fillWidth: true
                    title: "Network Throughput"
                    subtitle: "Live Download (Cyan) & Upload (Amber)"

                    GridLayout {
                        Layout.fillWidth: true
                        columns: netScroll.availableWidth > 680 ? 2 : 1
                        columnSpacing: 14
                        rowSpacing: 14
                        ColumnLayout {
                            Layout.fillWidth: true
                            Text { text: "Download (KiB/s)"; color: "#38bdf8"; font.pixelSize: 12; font.weight: Font.Bold }
                            LiveChart {
                                Layout.fillWidth: true
                                implicitHeight: 150
                                visible: root.perfTab === 4
                                values: Monitor.netRxHistory
                                lineColor: "#38bdf8"
                                autoScale: true
                            }
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            Text { text: "Upload (KiB/s)"; color: "#f59e0b"; font.pixelSize: 12; font.weight: Font.Bold }
                            LiveChart {
                                Layout.fillWidth: true
                                implicitHeight: 150
                                visible: root.perfTab === 4
                                values: Monitor.netTxHistory
                                lineColor: "#f59e0b"
                                autoScale: true
                            }
                        }
                    }

                    Repeater {
                        model: Monitor.network
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 10
                            Text { text: modelData.name; color: Theme.textPrimary; font.pixelSize: 13; font.weight: Font.DemiBold }
                            Badge {
                                text: modelData.kind
                                badgeColor: modelData.is_up ? "#38bdf8" : Theme.textSecondary
                            }
                            Item { Layout.fillWidth: true }
                            Text {
                                text: "↓ " + root.formatRate(modelData.rx_bps) + "   ↑ " + root.formatRate(modelData.tx_bps)
                                color: Theme.textPrimary
                                font.pixelSize: 13
                            }
                        }
                    }
                }
            }
        }

        // Tab 5: Power & Sensors
        ScrollView {
            id: sensorScroll
            contentWidth: availableWidth
            clip: true
            ColumnLayout {
                width: sensorScroll.availableWidth
                spacing: 14

                MetricCard {
                    Layout.fillWidth: true
                    title: "Battery & Hardware Sensors"
                    subtitle: Monitor.sensors.length + " hwmon sensors active (always monitored)"

                    Repeater {
                        model: Monitor.batteries
                        RowLayout {
                            Layout.fillWidth: true
                            Text {
                                text: modelData.name + " (" + modelData.status + "): " + modelData.capacity_pct + "%"
                                color: Theme.textPrimary
                                font.pixelSize: 14
                                font.weight: Font.Bold
                            }
                            Item { Layout.fillWidth: true }
                            Text {
                                text: Number(modelData.power_watts).toFixed(1) + " W" +
                                      (modelData.health_pct !== null ? " • Health " + Number(modelData.health_pct).toFixed(0) + "%" : "") +
                                      (modelData.cycle_count !== null ? " • Cycles: " + modelData.cycle_count : "")
                                color: "#34d399"
                                font.pixelSize: 13
                            }
                        }
                    }

                    Flow {
                        Layout.fillWidth: true
                        spacing: 10
                        Repeater {
                            model: Monitor.sensors
                            Rectangle {
                                width: 195
                                height: 48
                                radius: Theme.controlRadius
                                color: Theme.surfaceAltColor
                                ColumnLayout {
                                    anchors.fill: parent
                                    anchors.margins: 8
                                    spacing: 2
                                    Text {
                                        text: modelData.label
                                        color: Theme.textSecondary
                                        font.pixelSize: 10
                                        elide: Text.ElideRight
                                        Layout.fillWidth: true
                                    }
                                    Text {
                                        text: Number(modelData.value).toFixed(1) + " " + modelData.unit
                                        color: (modelData.kind === "temp" && modelData.value >= 85) ? "#ef4444" : Theme.textPrimary
                                        font.pixelSize: 14
                                        font.weight: Font.Bold
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
