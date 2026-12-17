import QtQuick

Rectangle {
    id: root
    property string source: ""
    property color tagColor: Theme.accentColor
    property int size: 26
    property int iconSize: 15
    property bool active: false

    implicitWidth: size
    implicitHeight: size
    radius: Theme.isGnome ? 8 : 5
    color: active ? tagColor : Qt.rgba(tagColor.r, tagColor.g, tagColor.b, 0.85)

    Image {
        anchors.centerIn: parent
        source: root.source
        sourceSize.width: root.iconSize
        sourceSize.height: root.iconSize
        smooth: true
    }
}
