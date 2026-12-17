import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

Item {
    id: root
    property var containersList: []
    property string feedback: ""

    function reload() {
        containersList = Monitor.listContainers();
    }

    Component.onCompleted: reload()

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        RowLayout {
            Layout.fillWidth: true
            Text {
                text: "Docker & Podman Containers"
                color: Theme.textPrimary
                font.pixelSize: 16
                font.weight: Font.Bold
            }
            Item { Layout.fillWidth: true }
            ActionButton {
                text: "Refresh"
                iconSource: "qrc:/icons/refresh.svg"
                tagColor: "#0ea5e9"
                onClicked: root.reload()
            }
        }

        Text {
            visible: root.feedback !== ""
            text: root.feedback
            color: Theme.accentColor
            font.pixelSize: 12
        }

        Text {
            visible: root.containersList.length === 0
            text: "No Docker or Podman containers detected (or daemon not accessible)."
            color: Theme.textSecondary
            font.pixelSize: 13
        }

        ListView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 6
            model: root.containersList

            delegate: Rectangle {
                width: ListView.view.width
                height: 60
                radius: Theme.controlRadius
                color: Theme.surfaceColor
                border.color: Theme.borderColor

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 12
                    spacing: 10

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2
                        RowLayout {
                            spacing: 8
                            Text { text: modelData.name; color: Theme.textPrimary; font.pixelSize: 14; font.weight: Font.Bold }
                            Badge { text: modelData.runtime; badgeColor: "#38bdf8" }
                            Badge {
                                text: modelData.state
                                badgeColor: modelData.state === "running" ? "#34d399" : Theme.textSecondary
                            }
                        }
                        Text {
                            text: modelData.image + "  •  " + modelData.status
                            color: Theme.textSecondary
                            font.pixelSize: 11
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }

                    RowLayout {
                        spacing: 6
                        Repeater {
                            model: [
                                { id: "start", icon: "qrc:/icons/play.svg", col: "#10b981" },
                                { id: "stop", icon: "qrc:/icons/stop.svg", col: "#f59e0b" },
                                { id: "restart", icon: "qrc:/icons/refresh.svg", col: "#0ea5e9" }
                            ]
                            ActionButton {
                                text: modelData.id
                                iconSource: modelData.icon
                                tagColor: modelData.col
                                onClicked: {
                                    const res = Monitor.containerAction(parent.parent.parent.modelData.runtime, parent.parent.parent.modelData.id, modelData.id);
                                    root.feedback = res.ok ? ("Container " + modelData.id + " succeeded") : res.error;
                                    root.reload();
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
