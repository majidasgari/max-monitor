import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

ColumnLayout {
    id: root
    spacing: 12

    property string source: "system"
    property int maxPriority: 6
    property int lineCount: 250
    property string searchQuery: ""
    property var logsList: []
    property bool autoRefresh: false
    property bool copied: false

    function reload() {
        logsList = Monitor.systemLogs(source, maxPriority, lineCount);
        copied = false;
    }

    function prioLabel(p) {
        if (p <= 3) return "ERR";
        if (p === 4) return "WARN";
        if (p === 5) return "NOTICE";
        if (p === 6) return "INFO";
        return "DEBUG";
    }

    function prioColor(p) {
        if (p <= 3) return "#ef4444";
        if (p === 4) return "#f59e0b";
        if (p === 5) return "#38bdf8";
        return Theme.textSecondary;
    }

    Component.onCompleted: reload()

    Timer {
        interval: 3000
        running: root.visible && root.autoRefresh
        repeat: true
        onTriggered: root.reload()
    }

    // Source selector bar (wrapping Flow for responsiveness)
    Flow {
        Layout.fillWidth: true
        spacing: 6

        Repeater {
            model: [
                { id: "system", label: "System Journal", icon: "qrc:/icons/logs.svg", col: "#0ea5e9" },
                { id: "kernel", label: "Kernel (dmesg)", icon: "qrc:/icons/cpu.svg", col: "#8b5cf6" },
                { id: "boot", label: "Boot Logs", icon: "qrc:/icons/power.svg", col: "#10b981" },
                { id: "user", label: "User Session", icon: "qrc:/icons/pc.svg", col: "#06b6d4" },
                { id: "auth", label: "Auth / Security", icon: "qrc:/icons/alert.svg", col: "#f43f5e" }
            ]
            ActionButton {
                text: modelData.label
                iconSource: modelData.icon
                tagColor: modelData.col
                active: root.source === modelData.id
                onClicked: {
                    root.source = modelData.id;
                    root.reload();
                }
            }
        }

        Item { Layout.fillWidth: true }

        CheckBox {
            text: "Auto-Refresh"
            checked: root.autoRefresh
            onToggled: root.autoRefresh = checked
            contentItem: Text {
                text: parent.text
                color: Theme.textPrimary
                font.pixelSize: 12
                leftPadding: parent.indicator.width + 6
                verticalAlignment: Text.AlignVCenter
            }
        }

        ActionButton {
            text: root.copied ? "Copied!" : "Copy"
            iconSource: "qrc:/icons/copy.svg"
            tagColor: "#10b981"
            onClicked: {
                const txt = root.logsList.map(l => l.ts + " " + l.unit + ": " + l.message).join("\n");
                Monitor.copyToClipboard(txt);
                root.copied = true;
            }
        }

        ActionButton {
            text: "Refresh"
            iconSource: "qrc:/icons/refresh.svg"
            tagColor: "#0ea5e9"
            onClicked: root.reload()
        }
    }

    // Severity filter + Search bar
    Flow {
        Layout.fillWidth: true
        spacing: 8

        TextField {
            width: Math.max(220, Math.min(420, root.width - 20))
            placeholderText: "Filter logs by unit, service, or message..."
            onTextChanged: root.searchQuery = text.toLowerCase().trim()
            color: Theme.textPrimary
            placeholderTextColor: Theme.textSecondary
            background: Rectangle {
                radius: Theme.controlRadius
                color: Theme.surfaceColor
                border.color: activeFocus ? Theme.accentColor : Theme.borderColor
            }
        }

        Repeater {
            model: [
                { prio: 3, label: "Errors", col: "#ef4444" },
                { prio: 4, label: "Warnings+", col: "#f59e0b" },
                { prio: 6, label: "Info+", col: "#0ea5e9" },
                { prio: 7, label: "All (Debug)", col: "#64748b" }
            ]
            ActionButton {
                text: modelData.label
                iconSource: "qrc:/icons/alert.svg"
                tagColor: modelData.col
                active: root.maxPriority === modelData.prio
                onClicked: {
                    root.maxPriority = modelData.prio;
                    root.reload();
                }
            }
        }
    }

    // Log table header
    Rectangle {
        Layout.fillWidth: true
        height: 32
        radius: Theme.controlRadius
        color: Theme.surfaceAltColor
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 12
            anchors.rightMargin: 12
            spacing: 10
            Text { text: "Level"; color: Theme.textSecondary; font.pixelSize: 11; font.weight: Font.Bold; Layout.preferredWidth: 64; Layout.minimumWidth: 64; Layout.maximumWidth: 64 }
            Text { text: "Timestamp"; color: Theme.textSecondary; font.pixelSize: 11; font.weight: Font.Bold; Layout.preferredWidth: 165; Layout.minimumWidth: 165; Layout.maximumWidth: 165 }
            Text { text: "Unit"; color: Theme.textSecondary; font.pixelSize: 11; font.weight: Font.Bold; Layout.preferredWidth: 170; Layout.minimumWidth: 170; Layout.maximumWidth: 170 }
            Text { text: "Message"; color: Theme.textSecondary; font.pixelSize: 11; font.weight: Font.Bold; Layout.fillWidth: true; Layout.minimumWidth: 100 }
        }
    }

    ListView {
        id: logView
        Layout.fillWidth: true
        Layout.fillHeight: true
        clip: true
        spacing: 3

        model: root.logsList.filter(l => {
            if (root.searchQuery === "") return true;
            return l.unit.toLowerCase().includes(root.searchQuery) ||
                   l.message.toLowerCase().includes(root.searchQuery);
        })

        delegate: Rectangle {
            width: logView.width
            height: 34
            clip: true
            radius: Theme.controlRadius
            color: Theme.surfaceColor
            border.color: Theme.borderColor

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 12
                anchors.rightMargin: 12
                spacing: 10

                Item {
                    Layout.preferredWidth: 64
                    Layout.minimumWidth: 64
                    Layout.maximumWidth: 64
                    height: 20
                    Badge {
                        anchors.verticalCenter: parent.verticalCenter
                        text: root.prioLabel(modelData.priority)
                        badgeColor: root.prioColor(modelData.priority)
                    }
                }

                Text {
                    Layout.preferredWidth: 165
                    Layout.minimumWidth: 165
                    Layout.maximumWidth: 165
                    text: modelData.ts
                    color: Theme.textSecondary
                    font.pixelSize: 11
                    font.family: "monospace"
                    elide: Text.ElideRight
                }

                Text {
                    Layout.preferredWidth: 170
                    Layout.minimumWidth: 170
                    Layout.maximumWidth: 170
                    text: modelData.unit
                    color: Theme.accentColor
                    font.pixelSize: 11
                    font.weight: Font.DemiBold
                    font.family: "monospace"
                    elide: Text.ElideRight
                }

                Text {
                    Layout.fillWidth: true
                    Layout.minimumWidth: 100
                    text: modelData.message
                    color: modelData.priority <= 3 ? "#ef4444" : Theme.textPrimary
                    font.pixelSize: 11
                    font.family: "monospace"
                    maximumLineCount: 1
                    elide: Text.ElideRight
                }
            }
        }
    }
}
