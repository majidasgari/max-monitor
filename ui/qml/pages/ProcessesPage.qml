import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

Item {
    id: root
    property bool treeMode: false
    property int selectedPid: -1
    property var inspectedDetail: ({})
    property string actionFeedback: ""

    Shortcut {
        sequence: "F5"
        enabled: root.visible
        onActivated: root.treeMode = !root.treeMode
    }
    Shortcut {
        sequence: "F6"
        enabled: root.visible
        onActivated: {
            const fields = ["cpu_pct", "rss_bytes", "pid", "name", "threads", "nice"];
            const idx = fields.indexOf(Monitor.sortField);
            Monitor.sortField = fields[(idx + 1) % fields.length];
        }
    }
    Shortcut {
        sequence: "F9"
        enabled: root.visible && root.selectedPid > 1
        onActivated: {
            const res = Monitor.processAction(root.selectedPid, "terminate");
            root.actionFeedback = res.ok ? ("Terminated PID " + root.selectedPid) : res.error;
        }
    }
    Shortcut {
        sequence: "/"
        enabled: root.visible
        onActivated: searchBox.forceActiveFocus()
    }

    function selectProcess(pid) {
        selectedPid = pid;
        inspectedDetail = Monitor.inspectProcess(pid);
    }

    function badgeColorFor(b) {
        if (b === "Flatpak") return "#38bdf8";
        if (b === "Snap") return "#f97316";
        if (b === "AppImage") return "#34d399";
        if (b === "Wine/Proton") return "#a78bfa";
        return Theme.textSecondary;
    }

    GridLayout {
        anchors.fill: parent
        columns: root.width >= 900 ? 2 : 1
        columnSpacing: 14
        rowSpacing: 14

        // Main process / app list
        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 8

            // htop / btop live summary strip + quick filter chips
            Rectangle {
                Layout.fillWidth: true
                implicitHeight: summaryFlow.implicitHeight + 12
                radius: Theme.controlRadius
                color: Theme.surfaceColor
                border.color: Theme.borderColor

                Flow {
                    id: summaryFlow
                    anchors.fill: parent
                    anchors.margins: 6
                    spacing: 10

                    Text {
                        text: "Tasks: " + Monitor.processes.length +
                              "  •  CPU: " + (Monitor.cpu.total_pct || 0).toFixed(1) + "%" +
                              "  •  Load: " + (Monitor.cpu.load_1 || 0).toFixed(2) + " " +
                              (Monitor.cpu.load_5 || 0).toFixed(2) + " " +
                              (Monitor.cpu.load_15 || 0).toFixed(2) +
                              "  •  [F5 Tree | F6 Sort | F9 Kill | / Search]"
                        color: Theme.textSecondary
                        font.pixelSize: 11
                        font.family: "monospace"
                        height: 26
                        verticalAlignment: Text.AlignVCenter
                    }

                    RowLayout {
                        spacing: 4
                        Repeater {
                            model: [
                                { label: "All", q: "", col: "#64748b" },
                                { label: "My User", q: "user:" + Monitor.currentUsername(), col: "#0ea5e9" },
                                { label: "Running", q: "state:R", col: "#10b981" },
                                { label: "Zombies", q: "state:Z", col: "#ef4444" }
                            ]
                            ActionButton {
                                text: modelData.label
                                iconSource: "qrc:/icons/search.svg"
                                tagColor: modelData.col
                                implicitHeight: 26
                                active: Monitor.processFilter === modelData.q
                                onClicked: Monitor.processFilter = modelData.q
                            }
                        }
                    }
                }
            }

            // Toolbar
            RowLayout {
                Layout.fillWidth: true
                spacing: 8

                TextField {
                    id: searchBox
                    Layout.fillWidth: true
                    placeholderText: "Filter: name, PID, or queries like ram:>500MB cpu:>10 badge:Wine state:Z"
                    text: Monitor.processFilter
                    onTextChanged: Monitor.processFilter = text
                    color: Theme.textPrimary
                    placeholderTextColor: Theme.textSecondary
                    background: Rectangle {
                        radius: Theme.controlRadius
                        color: Theme.surfaceColor
                        border.color: searchBox.activeFocus ? Theme.accentColor : Theme.borderColor
                        border.width: 1
                    }
                }

                ActionButton {
                    text: root.treeMode ? "Process Tree" : "Flat List"
                    iconSource: "qrc:/icons/processes.svg"
                    tagColor: "#8b5cf6"
                    active: root.treeMode
                    onClicked: root.treeMode = !root.treeMode
                }
            }

            // Column headers
            Rectangle {
                Layout.fillWidth: true
                height: 34
                radius: Theme.controlRadius
                color: Theme.surfaceAltColor

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 12
                    anchors.rightMargin: 12
                    spacing: 10

                    Text {
                        text: root.treeMode ? "Process Tree (Name / PID)" : "Process (Name / PID)"
                        color: Theme.textSecondary
                        font.pixelSize: 12
                        font.weight: Font.Bold
                        Layout.fillWidth: true
                    }
                    Text {
                        text: "Runtime"
                        color: Theme.textSecondary
                        font.pixelSize: 12
                        font.weight: Font.Bold
                        Layout.preferredWidth: 90
                        Layout.minimumWidth: 90
                        Layout.maximumWidth: 90
                    }
                    Text {
                        text: "CPU%"
                        color: Theme.accentColor
                        font.pixelSize: 12
                        font.weight: Font.Bold
                        Layout.preferredWidth: 70
                        Layout.minimumWidth: 70
                        Layout.maximumWidth: 70
                        horizontalAlignment: Text.AlignRight
                        MouseArea {
                            anchors.fill: parent
                            onClicked: {
                                Monitor.sortField = "cpu_pct";
                                Monitor.sortDescending = !Monitor.sortDescending;
                            }
                        }
                    }
                    Text {
                        text: "RAM"
                        color: Theme.accentColor
                        font.pixelSize: 12
                        font.weight: Font.Bold
                        Layout.preferredWidth: 85
                        horizontalAlignment: Text.AlignRight
                        MouseArea {
                            anchors.fill: parent
                            onClicked: {
                                Monitor.sortField = "rss_bytes";
                                Monitor.sortDescending = !Monitor.sortDescending;
                            }
                        }
                    }
                }
            }

            // ListView
            ListView {
                id: procList
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                spacing: 4
                model: root.treeMode ? Monitor.processTree : Monitor.processes

                delegate: Rectangle {
                    width: procList.width
                    height: 44
                    clip: true
                    radius: Theme.controlRadius
                    property int rowPid: modelData.pid
                    property bool isSelected: rowPid === root.selectedPid
                    color: isSelected
                           ? Qt.rgba(Theme.accentColor.r, Theme.accentColor.g, Theme.accentColor.b, 0.18)
                           : Theme.surfaceColor
                    border.color: isSelected ? Theme.accentColor : Theme.borderColor
                    border.width: 1

                    MouseArea {
                        anchors.fill: parent
                        onClicked: root.selectProcess(rowPid)
                    }

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        spacing: 10

                        ColumnLayout {
                            Layout.fillWidth: true
                            Layout.minimumWidth: 100
                            Layout.leftMargin: root.treeMode ? Math.min(8, (modelData.depth || 0)) * 14 : 0
                            clip: true
                            spacing: 1
                            Text {
                                text: (root.treeMode && (modelData.depth || 0) > 0 ? "└─ " : "") + modelData.name + "  #" + modelData.pid
                                color: Theme.textPrimary
                                font.pixelSize: 13
                                font.weight: Font.DemiBold
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                            Text {
                                text: (modelData.user || "") + " • state: " + (modelData.state || "") + " • nice: " + (modelData.nice || 0)
                                color: Theme.textSecondary
                                font.pixelSize: 11
                            }
                        }

                        Item {
                            Layout.preferredWidth: 90
                            Layout.minimumWidth: 90
                            Layout.maximumWidth: 90
                            height: 22
                            Badge {
                                anchors.verticalCenter: parent.verticalCenter
                                text: modelData.runtime_badge || "Native"
                                badgeColor: root.badgeColorFor(modelData.runtime_badge)
                            }
                        }

                        Text {
                            Layout.preferredWidth: 70
                            Layout.minimumWidth: 70
                            Layout.maximumWidth: 70
                            horizontalAlignment: Text.AlignRight
                            text: Number(modelData.cpu_pct || 0).toFixed(1) + "%"
                            color: (modelData.cpu_pct > 50) ? "#f59e0b" : Theme.textPrimary
                            font.pixelSize: 13
                            font.weight: Font.Bold
                        }

                        Text {
                            Layout.preferredWidth: 85
                            Layout.minimumWidth: 85
                            Layout.maximumWidth: 85
                            horizontalAlignment: Text.AlignRight
                            text: (Number(modelData.rss_bytes || 0) / 1048576.0).toFixed(1) + " MiB"
                            color: Theme.textPrimary
                            font.pixelSize: 12
                        }
                    }
                }
            }
        }

        // Right-side Process Inspector Drawer (moves to bottom on narrow windows)
        Rectangle {
            visible: root.selectedPid > 0
            Layout.preferredWidth: root.width >= 900 ? 340 : root.width
            Layout.minimumWidth: root.width >= 900 ? 300 : 200
            Layout.preferredHeight: root.width >= 900 ? root.height : 280
            Layout.fillHeight: root.width >= 900
            Layout.fillWidth: root.width < 900
            radius: Theme.cardRadius
            color: Theme.surfaceColor
            border.color: Theme.borderColor
            border.width: 1

            ScrollView {
                anchors.fill: parent
                anchors.margins: 14
                contentWidth: availableWidth
                clip: true

                ColumnLayout {
                    width: parent.width
                    spacing: 10

                    RowLayout {
                        Layout.fillWidth: true
                        Text {
                            text: (root.inspectedDetail.name || "Inspector") + " (#" + root.selectedPid + ")"
                            color: Theme.textPrimary
                            font.pixelSize: 15
                            font.weight: Font.Bold
                            Layout.fillWidth: true
                            elide: Text.ElideRight
                        }
                        ActionButton {
                            iconOnly: true
                            iconSource: "qrc:/icons/close.svg"
                            tagColor: "#64748b"
                            onClicked: root.selectedPid = -1
                        }
                    }

                    // Signal buttons
                    GridLayout {
                        Layout.fillWidth: true
                        columns: 2
                        columnSpacing: 6
                        rowSpacing: 6

                        Repeater {
                            model: [
                                { label: "Terminate", act: "terminate", col: "#f59e0b", icon: "qrc:/icons/stop.svg" },
                                { label: "Force Kill", act: "kill", col: "#ef4444", icon: "qrc:/icons/kill.svg" },
                                { label: "Freeze", act: "freeze", col: "#0ea5e9", icon: "qrc:/icons/pause.svg" },
                                { label: "Resume", act: "resume", col: "#10b981", icon: "qrc:/icons/play.svg" }
                            ]
                            ActionButton {
                                Layout.fillWidth: true
                                text: modelData.label
                                iconSource: modelData.icon
                                tagColor: modelData.col
                                onClicked: {
                                    const res = Monitor.processAction(root.selectedPid, modelData.act);
                                    root.actionFeedback = res.ok ? ("Action '" + modelData.act + "' succeeded") : res.error;
                                }
                            }
                        }
                    }

                    // Nice & Affinity & cgroups v2
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 6
                        TextField {
                            id: niceInput
                            Layout.fillWidth: true
                            placeholderText: "Nice (-20..19)"
                            text: "0"
                            color: Theme.textPrimary
                        }
                        ActionButton {
                            text: "Set Nice"
                            iconSource: "qrc:/icons/settings.svg"
                            tagColor: "#6366f1"
                            onClicked: {
                                const res = Monitor.setNice(root.selectedPid, parseInt(niceInput.text) || 0);
                                root.actionFeedback = res.ok ? "Nice updated" : res.error;
                            }
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 6
                        TextField {
                            id: affInput
                            Layout.fillWidth: true
                            placeholderText: "CPU cores (e.g. 0,1,2)"
                            color: Theme.textPrimary
                        }
                        ActionButton {
                            text: "Affinity"
                            iconSource: "qrc:/icons/cpu.svg"
                            tagColor: "#0ea5e9"
                            onClicked: {
                                const res = Monitor.setAffinity(root.selectedPid, affInput.text);
                                root.actionFeedback = res.ok ? "CPU affinity updated" : res.error;
                            }
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 6
                        TextField {
                            id: cgRamInput
                            Layout.fillWidth: true
                            placeholderText: "Max RAM MiB"
                            text: "1024"
                            color: Theme.textPrimary
                        }
                        TextField {
                            id: cgCpuInput
                            Layout.preferredWidth: 70
                            placeholderText: "CPU%"
                            text: "50"
                            color: Theme.textPrimary
                        }
                        ActionButton {
                            text: "cgroup"
                            iconSource: "qrc:/icons/memory.svg"
                            tagColor: "#10b981"
                            onClicked: {
                                const res = Monitor.setCgroupLimit(
                                    root.selectedPid,
                                    parseInt(cgRamInput.text) || 0,
                                    parseInt(cgCpuInput.text) || 0
                                );
                                root.actionFeedback = res.ok ? "cgroup limit applied" : res.error;
                            }
                        }
                    }

                    Text {
                        visible: root.actionFeedback !== ""
                        text: root.actionFeedback
                        color: Theme.accentColor
                        font.pixelSize: 11
                        wrapMode: Text.Wrap
                        Layout.fillWidth: true
                    }

                    Text { text: "Command Line"; color: Theme.textSecondary; font.pixelSize: 11; font.weight: Font.Bold }
                    Text {
                        text: root.inspectedDetail.cmdline || "-"
                        color: Theme.textPrimary
                        font.pixelSize: 11
                        wrapMode: Text.WrapAnywhere
                        Layout.fillWidth: true
                    }

                    Text { text: "Executable & CWD"; color: Theme.textSecondary; font.pixelSize: 11; font.weight: Font.Bold }
                    Text {
                        text: (root.inspectedDetail.exe || "-") + "\n" + (root.inspectedDetail.cwd || "-")
                        color: Theme.textPrimary
                        font.pixelSize: 11
                        wrapMode: Text.WrapAnywhere
                        Layout.fillWidth: true
                    }

                    Text { text: "Memory (PSS) & Disk I/O"; color: Theme.textSecondary; font.pixelSize: 11; font.weight: Font.Bold }
                    Text {
                        text: "PSS: " + (Number(root.inspectedDetail.pss_bytes || 0) / 1048576.0).toFixed(1) + " MiB" +
                              "  •  Read: " + (Number(root.inspectedDetail.io_read_bytes || 0) / 1048576.0).toFixed(1) + " MiB" +
                              "  •  Write: " + (Number(root.inspectedDetail.io_write_bytes || 0) / 1048576.0).toFixed(1) + " MiB"
                        color: Theme.textPrimary
                        font.pixelSize: 11
                        font.family: "monospace"
                        wrapMode: Text.WrapAnywhere
                        Layout.fillWidth: true
                    }

                    Text { text: "Open Ports (" + ((root.inspectedDetail.open_ports || []).length) + ")"; color: Theme.textSecondary; font.pixelSize: 11; font.weight: Font.Bold }
                    Text {
                        text: {
                            const ports = root.inspectedDetail.open_ports || [];
                            if (ports.length === 0) return "None";
                            return ports.map(p => p.protocol + " " + p.local_addr + ":" + p.local_port + " (" + p.state + ")").join("\n");
                        }
                        color: Theme.accentColor
                        font.pixelSize: 11
                        font.family: "monospace"
                        wrapMode: Text.WrapAnywhere
                        Layout.fillWidth: true
                    }

                    Text { text: "Open Files (" + ((root.inspectedDetail.open_files || []).length) + ")"; color: Theme.textSecondary; font.pixelSize: 11; font.weight: Font.Bold }
                    Text {
                        text: (root.inspectedDetail.open_files || []).slice(0, 12).join("\n") || "None / restricted"
                        color: Theme.textSecondary
                        font.pixelSize: 10
                        wrapMode: Text.WrapAnywhere
                        Layout.fillWidth: true
                    }
                }
            }
        }
    }
}
