import QtQuick

Rectangle {
    id: badge
    property string text: ""
    property color badgeColor: Theme.accentColor

    implicitWidth: label.implicitWidth + 14
    implicitHeight: 20
    radius: Theme.isGnome ? 10 : 4
    color: Qt.rgba(badgeColor.r, badgeColor.g, badgeColor.b, 0.16)
    border.color: Qt.rgba(badgeColor.r, badgeColor.g, badgeColor.b, 0.45)
    border.width: 1

    Text {
        id: label
        anchors.centerIn: parent
        text: badge.text
        color: badge.badgeColor
        font.pixelSize: 11
        font.weight: Font.DemiBold
    }
}
