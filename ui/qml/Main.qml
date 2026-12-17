import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "components"
import "pages"

ApplicationWindow {
    id: win
    width: 1240
    height: 800
    minimumWidth: 620
    minimumHeight: 520
    visible: true
    title: "Max Monitor"
    color: Theme.bgColor

    property bool compactSidebar: win.width < 820

    property int currentTab: 0
    property string alertBannerText: ""

    onCurrentTabChanged: Monitor.activePage = currentTab
    onVisibleChanged: Monitor.mainWindowVisible = visible
    Component.onCompleted: {
        Monitor.activePage = currentTab;
        Monitor.mainWindowVisible = visible;
    }

    CompactHud {}

    Connections {
        target: Monitor
        function onToggleMainWindowRequested() {
            if (win.visible) {
                win.hide();
            } else {
                win.show();
                win.raise();
                win.requestActivate();
            }
        }
        function onAlertTriggered(title, message) {
            win.alertBannerText = title + ": " + message;
            alertHideTimer.restart();
        }
    }

    Timer {
        id: alertHideTimer
        interval: 6000
        onTriggered: win.alertBannerText = ""
    }

    Shortcut {
        sequence: "Ctrl+K"
        onActivated: commandPalette.openPalette()
    }

    RowLayout {
        anchors.fill: parent
        spacing: 0

        // Adaptive Sidebar (Adwaita/Breeze style, collapses on narrow windows)
        Rectangle {
            Layout.preferredWidth: win.compactSidebar ? 64 : 216
            Layout.minimumWidth: win.compactSidebar ? 64 : 216
            Layout.maximumWidth: win.compactSidebar ? 64 : 216
            Layout.fillHeight: true
            color: Theme.surfaceColor
            border.color: Theme.borderColor
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: win.compactSidebar ? 8 : 12
                spacing: 6

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10
                    Image {
                        source: "qrc:/icons/max-monitor.svg"
                        sourceSize.width: 28
                        sourceSize.height: 28
                        Layout.alignment: Qt.AlignHCenter
                    }
                    ColumnLayout {
                        visible: !win.compactSidebar
                        spacing: 0
                        Text {
                            text: "Max Monitor"
                            color: Theme.textPrimary
                            font.pixelSize: 15
                            font.weight: Font.Bold
                        }
                        Text {
                            text: Theme.desktopEnv + (Theme.isDark ? " • Dark" : " • Light")
                            color: Theme.textSecondary
                            font.pixelSize: 10
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 1
                    color: Theme.borderColor
                    Layout.topMargin: 4
                    Layout.bottomMargin: 4
                }

                Repeater {
                    model: [
                        { title: "Performance", icon: "qrc:/icons/cpu.svg", tag: "#0ea5e9" },
                        { title: "Applications", icon: "qrc:/icons/pc.svg", tag: "#3b82f6" },
                        { title: "Processes", icon: "qrc:/icons/processes.svg", tag: "#8b5cf6" },
                        { title: "Open Ports", icon: "qrc:/icons/ports.svg", tag: "#10b981" },
                        { title: "Services & Boot", icon: "qrc:/icons/services.svg", tag: "#f59e0b" },
                        { title: "System Logs", icon: "qrc:/icons/logs.svg", tag: "#14b8a6" },
                        { title: "Containers", icon: "qrc:/icons/containers.svg", tag: "#06b6d4" },
                        { title: "Spike Catcher", icon: "qrc:/icons/spike.svg", tag: "#f43f5e" },
                        { title: "About This PC", icon: "qrc:/icons/pc.svg", tag: "#6366f1" },
                        { title: "Settings & Alerts", icon: "qrc:/icons/settings.svg", tag: "#64748b" }
                    ]
                    Button {
                        Layout.fillWidth: true
                        implicitHeight: 38
                        ToolTip.visible: win.compactSidebar && hovered
                        ToolTip.text: modelData.title
                        onClicked: win.currentTab = index
                        background: Rectangle {
                            radius: Theme.controlRadius
                            color: win.currentTab === index
                                   ? Qt.rgba(Theme.accentColor.r, Theme.accentColor.g, Theme.accentColor.b, 0.2)
                                   : "transparent"
                        }
                        contentItem: RowLayout {
                            spacing: 10
                            Item { Layout.fillWidth: win.compactSidebar }
                            IconTag {
                                source: modelData.icon
                                tagColor: modelData.tag
                                size: 24
                                iconSize: 14
                                active: win.currentTab === index
                            }
                            Text {
                                visible: !win.compactSidebar
                                text: modelData.title
                                color: win.currentTab === index ? Theme.accentColor : Theme.textPrimary
                                font.pixelSize: 13
                                font.weight: win.currentTab === index ? Font.Bold : Font.Medium
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                            Item { Layout.fillWidth: win.compactSidebar }
                        }
                    }
                }

                Item { Layout.fillHeight: true }

                ActionButton {
                    Layout.fillWidth: true
                    implicitHeight: 34
                    iconOnly: win.compactSidebar
                    text: "Command Palette"
                    iconSource: "qrc:/icons/search.svg"
                    tagColor: "#8b5cf6"
                    onClicked: commandPalette.openPalette()
                }

                ActionButton {
                    Layout.fillWidth: true
                    implicitHeight: 34
                    iconOnly: win.compactSidebar
                    text: Monitor.hudVisible ? "Hide HUD" : "Compact HUD"
                    iconSource: "qrc:/icons/pc.svg"
                    tagColor: "#06b6d4"
                    active: Monitor.hudVisible
                    onClicked: Monitor.hudVisible = !Monitor.hudVisible
                }
            }
        }

        // Main Content Area
        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 0

            // Alert Toast Banner
            Rectangle {
                visible: win.alertBannerText !== ""
                Layout.fillWidth: true
                height: 36
                color: "#ef4444"
                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 16
                    anchors.rightMargin: 16
                    Image {
                        source: "qrc:/icons/alert.svg"
                        sourceSize.width: 16
                        sourceSize.height: 16
                    }
                    Text {
                        text: win.alertBannerText
                        color: "#ffffff"
                        font.pixelSize: 12
                        font.weight: Font.Bold
                        Layout.fillWidth: true
                    }
                    ActionButton {
                        text: "Dismiss"
                        iconSource: "qrc:/icons/close.svg"
                        tagColor: "#b91c1c"
                        onClicked: win.alertBannerText = ""
                    }
                }
            }

            StackLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.margins: 16
                currentIndex: win.currentTab

                DashboardPage {}
                ApplicationsPage {}
                ProcessesPage {}
                PortsPage {}
                ServicesPage {}
                LogsPage {}
                ContainersPage {}
                SpikeCatcherPage {}
                AboutPcPage {}
                SettingsPage {}
            }
        }
    }

    // Ctrl+K Command Palette
    Popup {
        id: commandPalette
        width: 480
        height: 340
        anchors.centerIn: parent
        modal: true
        focus: true

        property string query: ""
        property var commands: [
            { name: "Go to Performance Dashboard", action: () => { win.currentTab = 0; } },
            { name: "Go to Applications", action: () => { win.currentTab = 1; } },
            { name: "Go to Processes & Tree", action: () => { win.currentTab = 2; } },
            { name: "Go to Open Ports & Sockets", action: () => { win.currentTab = 3; } },
            { name: "Go to Services & Boot Analyzer", action: () => { win.currentTab = 4; } },
            { name: "Go to System Logs (KSystemLog)", action: () => { win.currentTab = 5; } },
            { name: "Go to Containers (Docker/Podman)", action: () => { win.currentTab = 6; } },
            { name: "Go to Spike Catcher Timeline", action: () => { win.currentTab = 7; } },
            { name: "Go to About This PC", action: () => { win.currentTab = 8; } },
            { name: "Go to Settings & Alerts", action: () => { win.currentTab = 9; } },
            { name: "Toggle Compact Floating HUD", action: () => { Monitor.hudVisible = !Monitor.hudVisible; } },
            { name: "Toggle Dark / Light Mode", action: () => { Theme.toggleDarkMode(); } },
            { name: "Copy Diagnostic Snapshot (Markdown)", action: () => { Monitor.copyToClipboard(Monitor.exportDiagnosticMarkdown()); } },
            { name: "Refresh Metrics Now", action: () => { Monitor.pollNow(); } }
        ]

        function openPalette() {
            query = "";
            cmdInput.text = "";
            open();
            cmdInput.forceActiveFocus();
        }

        background: Rectangle {
            radius: Theme.cardRadius
            color: Theme.surfaceColor
            border.color: Theme.accentColor
            border.width: 1.5
        }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: 12
            spacing: 8

            TextField {
                id: cmdInput
                Layout.fillWidth: true
                placeholderText: "Type a command..."
                color: Theme.textPrimary
                onTextChanged: commandPalette.query = text.toLowerCase()
            }

            ListView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                spacing: 4
                model: commandPalette.commands.filter(c => commandPalette.query === "" || c.name.toLowerCase().includes(commandPalette.query))

                delegate: Rectangle {
                    width: ListView.view.width
                    height: 36
                    radius: Theme.controlRadius
                    color: ma.containsMouse ? Theme.surfaceAltColor : "transparent"

                    MouseArea {
                        id: ma
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: {
                            modelData.action();
                            commandPalette.close();
                        }
                    }

                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.leftMargin: 10
                        text: modelData.name
                        color: Theme.textPrimary
                        font.pixelSize: 13
                    }
                }
            }
        }
    }
}
