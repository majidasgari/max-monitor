import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

Item {
    id: root
    property var selectedApp: null
    property string actionFeedback: ""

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

        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 10

            RowLayout {
                Layout.fillWidth: true
                spacing: 8

                TextField {
                    Layout.fillWidth: true
                    placeholderText: "Search applications (e.g. Firefox, Steam, Flatpak)..."
                    text: Monitor.appFilter
                    onTextChanged: Monitor.appFilter = text
                    color: Theme.textPrimary
                    placeholderTextColor: Theme.textSecondary
                    background: Rectangle {
                        radius: Theme.controlRadius
                        color: Theme.surfaceColor
                        border.color: activeFocus ? Theme.accentColor : Theme.borderColor
                    }
                }
            }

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

                    Text { text: "Application"; color: Theme.textSecondary; font.pixelSize: 12; font.weight: Font.Bold; Layout.fillWidth: true; Layout.minimumWidth: 120 }
                    Text { text: "Runtime"; color: Theme.textSecondary; font.pixelSize: 12; font.weight: Font.Bold; Layout.preferredWidth: 90; Layout.minimumWidth: 90; Layout.maximumWidth: 90 }
                    Text { text: "Procs"; color: Theme.textSecondary; font.pixelSize: 12; font.weight: Font.Bold; Layout.preferredWidth: 55; Layout.minimumWidth: 55; Layout.maximumWidth: 55; horizontalAlignment: Text.AlignRight }
                    Text { text: "CPU%"; color: Theme.accentColor; font.pixelSize: 12; font.weight: Font.Bold; Layout.preferredWidth: 70; Layout.minimumWidth: 70; Layout.maximumWidth: 70; horizontalAlignment: Text.AlignRight }
                    Text { text: "Memory"; color: Theme.accentColor; font.pixelSize: 12; font.weight: Font.Bold; Layout.preferredWidth: 90; Layout.minimumWidth: 90; Layout.maximumWidth: 90; horizontalAlignment: Text.AlignRight }
                }
            }

            ListView {
                id: appsList
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                spacing: 4
                model: Monitor.applications

                delegate: Rectangle {
                    width: appsList.width
                    height: 48
                    clip: true
                    radius: Theme.controlRadius
                    property bool isSelected: root.selectedApp && root.selectedApp.id === modelData.id
                    color: isSelected
                           ? Qt.rgba(Theme.accentColor.r, Theme.accentColor.g, Theme.accentColor.b, 0.18)
                           : Theme.surfaceColor
                    border.color: isSelected ? Theme.accentColor : Theme.borderColor

                    MouseArea {
                        anchors.fill: parent
                        onClicked: {
                            root.selectedApp = modelData;
                            root.actionFeedback = "";
                        }
                    }

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        spacing: 10

                        Image {
                            source: "image://xdg/" + (modelData.icon || "application-x-executable")
                            sourceSize.width: 26
                            sourceSize.height: 26
                            Layout.preferredWidth: 26
                            Layout.preferredHeight: 26
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            Layout.minimumWidth: 100
                            spacing: 1
                            Text {
                                text: modelData.name
                                color: Theme.textPrimary
                                font.pixelSize: 13
                                font.weight: Font.DemiBold
                                maximumLineCount: 1
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                            Text {
                                text: modelData.threads + " threads"
                                color: Theme.textSecondary
                                font.pixelSize: 10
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
                            Layout.preferredWidth: 55
                            Layout.minimumWidth: 55
                            Layout.maximumWidth: 55
                            horizontalAlignment: Text.AlignRight
                            text: modelData.count
                            color: Theme.textSecondary
                            font.pixelSize: 12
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
                            Layout.preferredWidth: 90
                            Layout.minimumWidth: 90
                            Layout.maximumWidth: 90
                            horizontalAlignment: Text.AlignRight
                            text: (Number(modelData.rss_bytes || 0) / 1048576.0).toFixed(1) + " MiB"
                            color: Theme.textPrimary
                            font.pixelSize: 12
                        }
                    }
                }
            }
        }

        // Right-side Application Inspector (moves to bottom on narrow windows)
        Rectangle {
            visible: root.selectedApp !== null
            Layout.preferredWidth: root.width >= 900 ? 320 : root.width
            Layout.minimumWidth: root.width >= 900 ? 300 : 200
            Layout.preferredHeight: root.width >= 900 ? root.height : 260
            Layout.fillHeight: root.width >= 900
            Layout.fillWidth: root.width < 900
            radius: Theme.cardRadius
            color: Theme.surfaceColor
            border.color: Theme.borderColor

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 10

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10
                    Image {
                        visible: root.selectedApp !== null
                        source: root.selectedApp ? ("image://xdg/" + (root.selectedApp.icon || "application-x-executable")) : ""
                        sourceSize.width: 28
                        sourceSize.height: 28
                    }
                    Text {
                        text: root.selectedApp ? root.selectedApp.name : ""
                        color: Theme.textPrimary
                        font.pixelSize: 15
                        font.weight: Font.Bold
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }
                    ActionButton {
                        iconOnly: true
                        iconSource: "qrc:/icons/close.svg"
                        tagColor: "#64748b"
                        onClicked: root.selectedApp = null
                    }
                }

                Text {
                    visible: root.selectedApp !== null
                    text: root.selectedApp
                          ? (root.selectedApp.count + " processes  •  " +
                             Number(root.selectedApp.cpu_pct || 0).toFixed(1) + "% CPU  •  " +
                             (Number(root.selectedApp.rss_bytes || 0) / 1048576.0).toFixed(1) + " MiB")
                          : ""
                    color: Theme.textSecondary
                    font.pixelSize: 12
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    ActionButton {
                        Layout.fillWidth: true
                        text: "Quit App"
                        iconSource: "qrc:/icons/stop.svg"
                        tagColor: "#f59e0b"
                        onClicked: {
                            const res = Monitor.appAction(root.selectedApp.pids, "terminate");
                            root.actionFeedback = res.ok ? "Sent Quit (SIGTERM) to application" : res.error;
                        }
                    }
                    ActionButton {
                        Layout.fillWidth: true
                        text: "Force Quit"
                        iconSource: "qrc:/icons/kill.svg"
                        tagColor: "#ef4444"
                        onClicked: {
                            const res = Monitor.appAction(root.selectedApp.pids, "kill");
                            root.actionFeedback = res.ok ? "Force Killed application" : res.error;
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

                Text { text: "Process IDs (PIDs)"; color: Theme.textSecondary; font.pixelSize: 12; font.weight: Font.Bold }

                ListView {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    spacing: 4
                    model: root.selectedApp ? root.selectedApp.pids : []
                    delegate: Rectangle {
                        width: ListView.view.width
                        height: 30
                        radius: Theme.controlRadius
                        color: Theme.surfaceAltColor
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.left: parent.left
                            anchors.leftMargin: 10
                            text: "PID #" + modelData
                            color: Theme.textPrimary
                            font.pixelSize: 12
                            font.family: "monospace"
                        }
                    }
                }
            }
        }
    }
}
