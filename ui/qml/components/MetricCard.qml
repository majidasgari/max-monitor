import QtQuick
import QtQuick.Layouts

Rectangle {
    id: card
    property string title: ""
    property string subtitle: ""
    default property alias content: bodyCol.data

    color: Theme.surfaceColor
    border.color: Theme.borderColor
    border.width: 1
    radius: Theme.cardRadius
    implicitHeight: mainCol.implicitHeight + 28

    ColumnLayout {
        id: mainCol
        anchors.fill: parent
        anchors.margins: 14
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            visible: card.title !== ""
            ColumnLayout {
                spacing: 2
                Text {
                    text: card.title
                    color: Theme.textPrimary
                    font.pixelSize: 15
                    font.weight: Font.DemiBold
                }
                Text {
                    visible: card.subtitle !== ""
                    text: card.subtitle
                    color: Theme.textSecondary
                    font.pixelSize: 12
                }
            }
            Item { Layout.fillWidth: true }
        }

        ColumnLayout {
            id: bodyCol
            Layout.fillWidth: true
            spacing: 8
        }
    }
}
