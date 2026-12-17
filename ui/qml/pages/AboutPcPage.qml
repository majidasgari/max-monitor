import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

ColumnLayout {
    id: root
    spacing: 12

    property var sections: []
    property var tabMeta: [
        { name: "OS & Desktop", icon: "qrc:/icons/pc.svg", tag: "#6366f1" },
        { name: "Kernel & Security", icon: "qrc:/icons/alert.svg", tag: "#f43f5e" },
        { name: "Board & BIOS", icon: "qrc:/icons/services.svg", tag: "#f59e0b" },
        { name: "CPU & Memory", icon: "qrc:/icons/cpu.svg", tag: "#0ea5e9" },
        { name: "GPU & Storage", icon: "qrc:/icons/gpu.svg", tag: "#8b5cf6" },
        { name: "Network", icon: "qrc:/icons/network.svg", tag: "#06b6d4" }
    ]
    property var tabNames: ["OS & Desktop", "Kernel & Security", "Board & BIOS", "CPU & Memory", "GPU & Storage", "Network"]
    property int activeTab: 0
    property bool copied: false

    function reload() {
        sections = Monitor.aboutPc();
        copied = false;
    }

    function copyAll() {
        let lines = ["# About This PC\n"];
        for (let i = 0; i < sections.length; i++) {
            const s = sections[i];
            lines.push("## " + s.title);
            for (let j = 0; j < s.items.length; j++) {
                lines.push("- **" + s.items[j].label + "**: " + s.items[j].value);
            }
            lines.push("");
        }
        Monitor.copyToClipboard(lines.join("\n"));
        copied = true;
    }

    Component.onCompleted: reload()

    RowLayout {
        Layout.fillWidth: true
        Text {
            text: "About This PC"
            color: Theme.textPrimary
            font.pixelSize: 18
            font.weight: Font.Bold
        }
        Item { Layout.fillWidth: true }
        ActionButton {
            text: root.copied ? "Copied!" : "Copy All Specs"
            iconSource: "qrc:/icons/copy.svg"
            tagColor: "#10b981"
            onClicked: root.copyAll()
        }
        ActionButton {
            text: "Refresh"
            iconSource: "qrc:/icons/refresh.svg"
            tagColor: "#0ea5e9"
            onClicked: root.reload()
        }
    }

    // Tab bar (wrapping Flow)
    Rectangle {
        Layout.fillWidth: true
        implicitHeight: aboutTabFlow.implicitHeight + 12
        radius: Theme.cardRadius
        color: Theme.surfaceColor
        border.color: Theme.borderColor

        Flow {
            id: aboutTabFlow
            anchors.fill: parent
            anchors.margins: 6
            spacing: 6

            Repeater {
                model: root.tabMeta
                ActionButton {
                    text: modelData.name
                    iconSource: modelData.icon
                    tagColor: modelData.tag
                    active: root.activeTab === index
                    onClicked: root.activeTab = index
                }
            }
        }
    }

    ScrollView {
        id: aboutScroll
        Layout.fillWidth: true
        Layout.fillHeight: true
        contentWidth: availableWidth
        clip: true

        ColumnLayout {
            width: aboutScroll.availableWidth
            spacing: 14

            Repeater {
                model: root.sections.filter(s => s.tab === root.tabNames[root.activeTab])
                MetricCard {
                    Layout.fillWidth: true
                    title: modelData.title

                    Repeater {
                        model: modelData.items
                        Rectangle {
                            Layout.fillWidth: true
                            implicitHeight: valTxt.implicitHeight + 14
                            radius: Theme.controlRadius
                            color: Theme.surfaceAltColor

                            RowLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 12
                                anchors.rightMargin: 12
                                spacing: 12

                                Text {
                                    text: modelData.label
                                    color: Theme.textSecondary
                                    font.pixelSize: 12
                                    font.weight: Font.DemiBold
                                    Layout.preferredWidth: 200
                                    elide: Text.ElideRight
                                }
                                Text {
                                    id: valTxt
                                    text: modelData.value
                                    color: Theme.textPrimary
                                    font.pixelSize: 12
                                    wrapMode: Text.WrapAnywhere
                                    Layout.fillWidth: true
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
