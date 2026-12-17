import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Button {
    id: btn
    property string iconSource: ""
    property color tagColor: Theme.accentColor
    property bool active: false
    property bool iconOnly: false

    padding: 0
    leftPadding: iconOnly ? 0 : 10
    rightPadding: iconOnly ? 0 : 10
    implicitHeight: iconOnly ? 28 : 32
    implicitWidth: iconOnly ? 28 : (row.implicitWidth + 20)

    background: Rectangle {
        radius: Theme.controlRadius
        color: btn.active
               ? btn.tagColor
               : (btn.hovered ? Theme.surfaceAltColor : Theme.surfaceColor)
        border.color: btn.active ? btn.tagColor : Theme.borderColor
        border.width: 1
    }

    contentItem: RowLayout {
        id: row
        spacing: btn.iconOnly ? 0 : 6
        Item { Layout.fillWidth: true }
        IconTag {
            visible: btn.iconSource !== ""
            source: btn.iconSource
            tagColor: btn.tagColor
            size: btn.iconOnly ? 20 : 18
            iconSize: btn.iconOnly ? 12 : 11
            active: true
        }
        Text {
            visible: !btn.iconOnly && btn.text !== ""
            text: btn.text
            color: btn.active ? "#ffffff" : Theme.textPrimary
            font.pixelSize: 12
            font.weight: Font.DemiBold
            elide: Text.ElideRight
            Layout.maximumWidth: Math.max(40, btn.width - 36)
        }
        Item { Layout.fillWidth: true }
    }
}
