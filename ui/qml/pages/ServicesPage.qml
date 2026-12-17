import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

Item {
    id: root
    property int subTab: 0 // 0: Services, 1: Autostart, 2: Boot Analyzer
    property string scope: "user"
    property string searchQuery: ""
    property var servicesList: []
    property var autostartList: []
    property var bootBlameList: []
    property string selectedUnit: ""
    property var unitLogs: []
    property string statusMsg: ""

    function reloadAll() {
        servicesList = Monitor.listServices(scope);
        autostartList = Monitor.listAutostart();
        bootBlameList = Monitor.bootAnalyze();
    }

    Component.onCompleted: reloadAll()

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        // Sub-navigation bar (wrapping Flow)
        Flow {
            Layout.fillWidth: true
            spacing: 8

            Repeater {
                model: [
                    { title: "systemd Services", icon: "qrc:/icons/services.svg", tag: "#f59e0b" },
                    { title: "XDG Autostart", icon: "qrc:/icons/play.svg", tag: "#10b981" },
                    { title: "Boot Analyzer", icon: "qrc:/icons/spike.svg", tag: "#0ea5e9" }
                ]
                ActionButton {
                    text: modelData.title
                    iconSource: modelData.icon
                    tagColor: modelData.tag
                    active: root.subTab === index
                    onClicked: root.subTab = index
                }
            }

            Item { Layout.fillWidth: true }

            ActionButton {
                visible: root.subTab === 0
                text: "Scope: " + (root.scope === "user" ? "User (--user)" : "System (Polkit)")
                iconSource: "qrc:/icons/settings.svg"
                tagColor: "#6366f1"
                onClicked: {
                    root.scope = root.scope === "user" ? "system" : "user";
                    root.servicesList = Monitor.listServices(root.scope);
                }
            }

            ActionButton {
                text: "Refresh"
                iconSource: "qrc:/icons/refresh.svg"
                tagColor: "#0ea5e9"
                onClicked: root.reloadAll()
            }
        }

        // Sub-tab 0: systemd Services + journalctl
        GridLayout {
            visible: root.subTab === 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            columns: root.width >= 900 ? 2 : 1
            columnSpacing: 12
            rowSpacing: 12

            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 8

                TextField {
                    Layout.fillWidth: true
                    placeholderText: "Search systemd units..."
                    onTextChanged: root.searchQuery = text.toLowerCase()
                    color: Theme.textPrimary
                }

                ListView {
                    id: svcView
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    spacing: 4
                    model: root.servicesList.filter(s => root.searchQuery === "" || s.unit.toLowerCase().includes(root.searchQuery) || s.description.toLowerCase().includes(root.searchQuery))

                    delegate: Rectangle {
                        width: svcView.width
                        height: 48
                        clip: true
                        radius: Theme.controlRadius
                        color: root.selectedUnit === modelData.unit
                               ? Qt.rgba(Theme.accentColor.r, Theme.accentColor.g, Theme.accentColor.b, 0.16)
                               : Theme.surfaceColor
                        border.color: Theme.borderColor

                        MouseArea {
                            anchors.fill: parent
                            onClicked: {
                                root.selectedUnit = modelData.unit;
                                root.unitLogs = Monitor.serviceLogs(root.scope, modelData.unit, 100);
                            }
                        }

                        RowLayout {
                            anchors.fill: parent
                            anchors.margins: 10
                            spacing: 8

                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 1
                                Text { text: modelData.unit; color: Theme.textPrimary; font.pixelSize: 13; font.weight: Font.DemiBold; elide: Text.ElideRight; Layout.fillWidth: true }
                                Text { text: modelData.description; color: Theme.textSecondary; font.pixelSize: 11; elide: Text.ElideRight; Layout.fillWidth: true }
                            }

                            Badge {
                                text: modelData.active + " (" + modelData.sub + ")"
                                badgeColor: modelData.active === "active" ? "#34d399" : (modelData.active === "failed" ? "#ef4444" : Theme.textSecondary)
                            }
                        }
                    }
                }
            }

            // Right log & control panel (moves to bottom on narrow windows)
            Rectangle {
                visible: root.selectedUnit !== ""
                Layout.preferredWidth: root.width >= 900 ? 380 : root.width
                Layout.minimumWidth: root.width >= 900 ? 300 : 200
                Layout.preferredHeight: root.width >= 900 ? root.height : 260
                Layout.fillHeight: root.width >= 900
                Layout.fillWidth: root.width < 900
                radius: Theme.cardRadius
                color: Theme.surfaceColor
                border.color: Theme.borderColor

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 12
                    spacing: 8

                    Text {
                        text: root.selectedUnit
                        color: Theme.textPrimary
                        font.pixelSize: 14
                        font.weight: Font.Bold
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }

                    RowLayout {
                        Layout.fillWidth: true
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
                                    const res = Monitor.serviceAction(root.scope, root.selectedUnit, modelData.id);
                                    root.statusMsg = res.ok ? (modelData.id + " ok") : res.error;
                                    root.servicesList = Monitor.listServices(root.scope);
                                    root.unitLogs = Monitor.serviceLogs(root.scope, root.selectedUnit, 100);
                                }
                            }
                        }
                    }

                    Text {
                        visible: root.statusMsg !== ""
                        text: root.statusMsg
                        color: Theme.accentColor
                        font.pixelSize: 11
                        wrapMode: Text.Wrap
                        Layout.fillWidth: true
                    }

                    Text { text: "journalctl Logs"; color: Theme.textSecondary; font.pixelSize: 12; font.weight: Font.Bold }

                    ListView {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        clip: true
                        model: root.unitLogs
                        delegate: Text {
                            width: ListView.view.width
                            text: modelData
                            color: modelData.toLowerCase().includes("error") || modelData.toLowerCase().includes("fail")
                                   ? "#ef4444" : Theme.textSecondary
                            font.pixelSize: 11
                            font.family: "monospace"
                            wrapMode: Text.WrapAnywhere
                        }
                    }
                }
            }
        }

        // Sub-tab 1: XDG Autostart
        ListView {
            visible: root.subTab === 1
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 6
            model: root.autostartList

            delegate: Rectangle {
                width: ListView.view.width
                height: 54
                radius: Theme.controlRadius
                color: Theme.surfaceColor
                border.color: Theme.borderColor

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 12
                    spacing: 12

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2
                        Text { text: modelData.name; color: Theme.textPrimary; font.pixelSize: 13; font.weight: Font.DemiBold }
                        Text { text: modelData.exec; color: Theme.textSecondary; font.pixelSize: 11; elide: Text.ElideRight; Layout.fillWidth: true }
                    }

                    Switch {
                        checked: modelData.enabled
                        onToggled: {
                            Monitor.toggleAutostart(modelData.filename, checked);
                            root.autostartList = Monitor.listAutostart();
                        }
                    }
                }
            }
        }

        // Sub-tab 2: Boot Analyzer
        ListView {
            id: bootView
            visible: root.subTab === 2
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 6
            model: root.bootBlameList

            property real maxMs: {
                let m = 100.0;
                for (let i = 0; i < root.bootBlameList.length; i++) {
                    if (root.bootBlameList[i].time_ms > m) m = root.bootBlameList[i].time_ms;
                }
                return m;
            }

            delegate: Rectangle {
                width: bootView.width
                height: 36
                radius: Theme.controlRadius
                color: Theme.surfaceColor
                border.color: Theme.borderColor

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 8
                    spacing: 10

                    Text {
                        text: modelData.time_str
                        color: Theme.accentColor
                        font.pixelSize: 12
                        font.weight: Font.Bold
                        Layout.preferredWidth: 75
                    }
                    Text {
                        text: modelData.unit
                        color: Theme.textPrimary
                        font.pixelSize: 12
                        Layout.preferredWidth: 260
                        elide: Text.ElideRight
                    }
                    Rectangle {
                        Layout.fillWidth: true
                        height: 10
                        radius: 5
                        color: Theme.surfaceAltColor
                        Rectangle {
                            width: parent.width * Math.min(1, modelData.time_ms / bootView.maxMs)
                            height: parent.height
                            radius: 5
                            color: Theme.accentColor
                        }
                    }
                }
            }
        }
    }
}
