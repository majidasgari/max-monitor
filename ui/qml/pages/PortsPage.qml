import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

Item {
    id: root
    property var portsList: []
    property string searchQuery: ""
    property bool listeningOnly: true
    property var selectedPort: null
    property var inspectedDetail: ({})
    property string actionFeedback: ""

    function reload() {
        portsList = Monitor.listPorts();
    }

    function selectRow(portItem) {
        selectedPort = portItem;
        actionFeedback = "";
        if (portItem && portItem.pid > 0) {
            inspectedDetail = Monitor.inspectProcess(portItem.pid);
        } else {
            inspectedDetail = ({});
        }
    }

    Component.onCompleted: reload()

    Timer {
        interval: 2500
        running: root.visible
        repeat: true
        onTriggered: root.reload()
    }

    GridLayout {
        anchors.fill: parent
        columns: root.width >= 900 ? 2 : 1
        columnSpacing: 14
        rowSpacing: 14

        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 12

            RowLayout {
                Layout.fillWidth: true
                spacing: 10

                TextField {
                    Layout.fillWidth: true
                    placeholderText: "Filter by port, process, command, or working directory..."
                    onTextChanged: root.searchQuery = text.toLowerCase().trim()
                    color: Theme.textPrimary
                    placeholderTextColor: Theme.textSecondary
                    background: Rectangle {
                        radius: Theme.controlRadius
                        color: Theme.surfaceColor
                        border.color: activeFocus ? Theme.accentColor : Theme.borderColor
                    }
                }

                CheckBox {
                    text: "Listening Only"
                    checked: root.listeningOnly
                    onToggled: root.listeningOnly = checked
                    contentItem: Text {
                        text: parent.text
                        color: Theme.textPrimary
                        font.pixelSize: 12
                        leftPadding: parent.indicator.width + 6
                        verticalAlignment: Text.AlignVCenter
                    }
                }

                ActionButton {
                    text: "Refresh"
                    iconSource: "qrc:/icons/refresh.svg"
                    tagColor: "#0ea5e9"
                    onClicked: root.reload()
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

                    Text { text: "Proto"; color: Theme.textSecondary; font.pixelSize: 12; font.weight: Font.Bold; Layout.preferredWidth: 58; Layout.minimumWidth: 58; Layout.maximumWidth: 58 }
                    Text { text: "Local Port"; color: Theme.textSecondary; font.pixelSize: 12; font.weight: Font.Bold; Layout.preferredWidth: 185; Layout.minimumWidth: 185; Layout.maximumWidth: 185 }
                    Text { text: "State"; color: Theme.textSecondary; font.pixelSize: 12; font.weight: Font.Bold; Layout.preferredWidth: 96; Layout.minimumWidth: 96; Layout.maximumWidth: 96 }
                    Text { text: "Process, Command & Working Dir"; color: Theme.textSecondary; font.pixelSize: 12; font.weight: Font.Bold; Layout.fillWidth: true; Layout.minimumWidth: 100; elide: Text.ElideRight }
                }
            }

            ListView {
                id: portsView
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                spacing: 6

                model: root.portsList.filter(p => {
                    if (root.listeningOnly && p.state !== "LISTEN" && p.state !== "UNCONN") {
                        return false;
                    }
                    if (root.searchQuery === "") return true;
                    const q = root.searchQuery;
                    return String(p.local_port).includes(q) ||
                           p.local_addr.toLowerCase().includes(q) ||
                           p.protocol.toLowerCase().includes(q) ||
                           p.state.toLowerCase().includes(q) ||
                           (p.process_name && p.process_name.toLowerCase().includes(q)) ||
                           (p.cmdline && p.cmdline.toLowerCase().includes(q)) ||
                           (p.cwd && p.cwd.toLowerCase().includes(q)) ||
                           (p.pid > 0 && String(p.pid).includes(q));
                })

                delegate: Rectangle {
                    width: portsView.width
                    height: 70
                    clip: true
                    radius: Theme.controlRadius
                    property bool isSelected: root.selectedPort && root.selectedPort.inode === modelData.inode
                    color: isSelected
                           ? Qt.rgba(Theme.accentColor.r, Theme.accentColor.g, Theme.accentColor.b, 0.16)
                           : Theme.surfaceColor
                    border.color: isSelected ? Theme.accentColor : Theme.borderColor

                    MouseArea {
                        anchors.fill: parent
                        onClicked: root.selectRow(modelData)
                    }

                    RowLayout {
                        anchors.fill: parent
                        anchors.margins: 10
                        spacing: 10

                        Item {
                            Layout.preferredWidth: 58
                            Layout.minimumWidth: 58
                            Layout.maximumWidth: 58
                            height: 22
                            Badge {
                                anchors.verticalCenter: parent.verticalCenter
                                text: modelData.protocol
                                badgeColor: modelData.protocol.startsWith("TCP") ? "#38bdf8" : "#a78bfa"
                            }
                        }

                        ColumnLayout {
                            Layout.preferredWidth: 185
                            Layout.minimumWidth: 185
                            Layout.maximumWidth: 185
                            spacing: 2
                            Text {
                                text: modelData.local_addr + ":" + modelData.local_port
                                color: Theme.textPrimary
                                font.pixelSize: 13
                                font.weight: Font.Bold
                                font.family: "monospace"
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                            Text {
                                text: modelData.remote_port > 0 ? ("→ " + modelData.remote_addr + ":" + modelData.remote_port) : "Listening (*)"
                                color: Theme.textSecondary
                                font.pixelSize: 10
                                font.family: "monospace"
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                        }

                        Item {
                            Layout.preferredWidth: 96
                            Layout.minimumWidth: 96
                            Layout.maximumWidth: 96
                            height: 22
                            Badge {
                                anchors.verticalCenter: parent.verticalCenter
                                text: modelData.state
                                badgeColor: modelData.state === "LISTEN" ? "#34d399" : (modelData.state === "ESTABLISHED" ? Theme.accentColor : Theme.textSecondary)
                            }
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            Layout.minimumWidth: 100
                            clip: true
                            spacing: 2

                            Text {
                                text: modelData.pid > 0
                                      ? (modelData.process_name + " (#" + modelData.pid + ")")
                                      : "System / Other user (permission restricted)"
                                color: modelData.pid > 0 ? Theme.textPrimary : Theme.textSecondary
                                font.pixelSize: 13
                                font.weight: Font.DemiBold
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                            Text {
                                visible: modelData.pid > 0
                                text: "$ " + (modelData.cmdline || modelData.process_name).replace(/[\r\n\t]+/g, " ")
                                color: Theme.accentColor
                                font.pixelSize: 11
                                font.family: "monospace"
                                maximumLineCount: 1
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                            Text {
                                visible: modelData.pid > 0 && modelData.cwd !== ""
                                text: "cwd: " + modelData.cwd
                                color: Theme.textSecondary
                                font.pixelSize: 10
                                font.family: "monospace"
                                maximumLineCount: 1
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                        }
                    }
                }
            }
        }

        // Right-side Port & Process Command Inspector (moves to bottom on narrow windows)
        Rectangle {
            visible: root.selectedPort !== null
            Layout.preferredWidth: root.width >= 900 ? 360 : root.width
            Layout.minimumWidth: root.width >= 900 ? 300 : 200
            Layout.preferredHeight: root.width >= 900 ? root.height : 280
            Layout.fillHeight: root.width >= 900
            Layout.fillWidth: root.width < 900
            radius: Theme.cardRadius
            color: Theme.surfaceColor
            border.color: Theme.borderColor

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
                            text: root.selectedPort ? (root.selectedPort.protocol + " :" + root.selectedPort.local_port) : ""
                            color: Theme.textPrimary
                            font.pixelSize: 16
                            font.weight: Font.Bold
                            Layout.fillWidth: true
                        }
                        ActionButton {
                            iconOnly: true
                            iconSource: "qrc:/icons/close.svg"
                            tagColor: "#64748b"
                            onClicked: root.selectedPort = null
                        }
                    }

                    Text {
                        text: (root.selectedPort && root.selectedPort.pid > 0)
                              ? (root.selectedPort.process_name + " (PID #" + root.selectedPort.pid + ")")
                              : "Owned by another user or kernel"
                        color: Theme.accentColor
                        font.pixelSize: 13
                        font.weight: Font.DemiBold
                        wrapMode: Text.Wrap
                        Layout.fillWidth: true
                    }

                    // Full Command Line
                    RowLayout {
                        Layout.fillWidth: true
                        Text { text: "Full Command"; color: Theme.textSecondary; font.pixelSize: 11; font.weight: Font.Bold; Layout.fillWidth: true }
                        ActionButton {
                            visible: root.selectedPort && root.selectedPort.pid > 0
                            text: "Copy"
                            iconSource: "qrc:/icons/copy.svg"
                            tagColor: "#0ea5e9"
                            implicitHeight: 26
                            onClicked: Monitor.copyToClipboard(root.selectedPort.cmdline || "")
                        }
                    }
                    Rectangle {
                        Layout.fillWidth: true
                        implicitHeight: cmdText.implicitHeight + 16
                        radius: Theme.controlRadius
                        color: Theme.surfaceAltColor
                        Text {
                            id: cmdText
                            anchors.fill: parent
                            anchors.margins: 8
                            text: (root.selectedPort && root.selectedPort.cmdline) ? root.selectedPort.cmdline : "-"
                            color: Theme.textPrimary
                            font.pixelSize: 11
                            font.family: "monospace"
                            wrapMode: Text.WrapAnywhere
                        }
                    }

                    // Working Directory
                    RowLayout {
                        Layout.fillWidth: true
                        Text { text: "Working Directory (cwd)"; color: Theme.textSecondary; font.pixelSize: 11; font.weight: Font.Bold; Layout.fillWidth: true }
                        ActionButton {
                            visible: root.selectedPort && root.selectedPort.cwd !== ""
                            text: "Copy"
                            iconSource: "qrc:/icons/copy.svg"
                            tagColor: "#0ea5e9"
                            implicitHeight: 26
                            onClicked: Monitor.copyToClipboard(root.selectedPort.cwd || "")
                        }
                    }
                    Rectangle {
                        Layout.fillWidth: true
                        implicitHeight: cwdText.implicitHeight + 16
                        radius: Theme.controlRadius
                        color: Theme.surfaceAltColor
                        Text {
                            id: cwdText
                            anchors.fill: parent
                            anchors.margins: 8
                            text: (root.selectedPort && root.selectedPort.cwd) ? root.selectedPort.cwd : "-"
                            color: Theme.textPrimary
                            font.pixelSize: 11
                            font.family: "monospace"
                            wrapMode: Text.WrapAnywhere
                        }
                    }

                    Text { text: "Executable"; color: Theme.textSecondary; font.pixelSize: 11; font.weight: Font.Bold }
                    Text {
                        text: root.inspectedDetail.exe || "-"
                        color: Theme.textPrimary
                        font.pixelSize: 11
                        font.family: "monospace"
                        wrapMode: Text.WrapAnywhere
                        Layout.fillWidth: true
                    }

                    RowLayout {
                        visible: root.selectedPort && root.selectedPort.pid > 1
                        Layout.fillWidth: true
                        spacing: 8
                        ActionButton {
                            Layout.fillWidth: true
                            text: "Terminate"
                            iconSource: "qrc:/icons/stop.svg"
                            tagColor: "#f59e0b"
                            onClicked: {
                                const res = Monitor.processAction(root.selectedPort.pid, "terminate");
                                root.actionFeedback = res.ok ? "Terminated PID " + root.selectedPort.pid : res.error;
                                root.reload();
                            }
                        }
                        ActionButton {
                            Layout.fillWidth: true
                            text: "Force Kill"
                            iconSource: "qrc:/icons/kill.svg"
                            tagColor: "#ef4444"
                            onClicked: {
                                const res = Monitor.processAction(root.selectedPort.pid, "kill");
                                root.actionFeedback = res.ok ? "Killed PID " + root.selectedPort.pid : res.error;
                                root.reload();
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
                }
            }
        }
    }
}
