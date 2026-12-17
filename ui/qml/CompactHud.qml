import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Window {
    id: hud
    width: 310
    height: 128
    visible: Monitor.hudVisible
    flags: Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.Tool
    color: "transparent"

    Rectangle {
        anchors.fill: parent
        radius: Theme.cardRadius
        color: Qt.rgba(Theme.surfaceColor.r, Theme.surfaceColor.g, Theme.surfaceColor.b, 0.92)
        border.color: Theme.borderColor
        border.width: 1

        MouseArea {
            anchors.fill: parent
            property point clickPos: Qt.point(0, 0)
            onPressed: (mouse) => { clickPos = Qt.point(mouse.x, mouse.y); }
            onPositionChanged: (mouse) => {
                if (pressed) {
                    hud.x += mouse.x - clickPos.x;
                    hud.y += mouse.y - clickPos.y;
                }
            }
        }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: 12
            spacing: 8

            RowLayout {
                Layout.fillWidth: true
                Text {
                    text: "Max Monitor HUD"
                    color: Theme.textPrimary
                    font.pixelSize: 12
                    font.weight: Font.Bold
                }
                Item { Layout.fillWidth: true }
                Button {
                    flat: true
                    implicitWidth: 24
                    implicitHeight: 24
                    onClicked: Monitor.hudVisible = false
                    contentItem: Image {
                        anchors.centerIn: parent
                        source: "qrc:/icons/close.svg"
                        sourceSize.width: 12
                        sourceSize.height: 12
                    }
                }
            }

            GridLayout {
                Layout.fillWidth: true
                columns: 3
                columnSpacing: 12
                rowSpacing: 4

                ColumnLayout {
                    spacing: 2
                    Text { text: "CPU"; color: Theme.textSecondary; font.pixelSize: 11 }
                    Text {
                        text: (Monitor.cpu.total_pct || 0).toFixed(1) + "%"
                        color: Theme.accentColor
                        font.pixelSize: 16
                        font.weight: Font.Bold
                    }
                }

                ColumnLayout {
                    spacing: 2
                    Text { text: "RAM"; color: Theme.textSecondary; font.pixelSize: 11 }
                    Text {
                        property real usedGb: (Monitor.memory.used_bytes || 0) / 1073741824.0
                        property real totGb: (Monitor.memory.total_bytes || 1) / 1073741824.0
                        text: usedGb.toFixed(1) + "/" + totGb.toFixed(0) + "G"
                        color: "#34d399"
                        font.pixelSize: 16
                        font.weight: Font.Bold
                    }
                }

                ColumnLayout {
                    spacing: 2
                    Text { text: "GPU"; color: Theme.textSecondary; font.pixelSize: 11 }
                    Text {
                        text: Monitor.gpus.length > 0 ? (Monitor.gpus[0].util_pct || 0).toFixed(0) + "%" : "N/A"
                        color: "#a78bfa"
                        font.pixelSize: 16
                        font.weight: Font.Bold
                    }
                }
            }
        }
    }
}
