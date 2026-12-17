import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

Item {
    id: root
    property var historyList: []
    property int selectedIndex: -1

    function reload() {
        historyList = Monitor.spikeHistory();
        if (historyList.length > 0 && (selectedIndex < 0 || selectedIndex >= historyList.length)) {
            selectedIndex = historyList.length - 1;
        }
    }

    Component.onCompleted: reload()

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        RowLayout {
            Layout.fillWidth: true
            Text {
                text: "Spike Catcher — Historical Timeline"
                color: Theme.textPrimary
                font.pixelSize: 16
                font.weight: Font.Bold
            }
            Item { Layout.fillWidth: true }
            ActionButton {
                text: "Reload History (" + root.historyList.length + " samples)"
                iconSource: "qrc:/icons/refresh.svg"
                tagColor: "#0ea5e9"
                onClicked: root.reload()
            }
        }

        MetricCard {
            Layout.fillWidth: true
            title: "CPU & RAM Timeline Scrubber"
            subtitle: "Drag slider to inspect exact culprit process at any past second"

            LiveChart {
                Layout.fillWidth: true
                implicitHeight: 130
                values: root.historyList.map(s => s.cpu_pct)
                lineColor: Theme.accentColor
                maxValue: 100
            }

            Slider {
                id: scrubber
                Layout.fillWidth: true
                from: 0
                to: Math.max(0, root.historyList.length - 1)
                stepSize: 1
                value: root.selectedIndex
                onMoved: root.selectedIndex = Math.round(value)
            }

            Rectangle {
                visible: root.selectedIndex >= 0 && root.selectedIndex < root.historyList.length
                Layout.fillWidth: true
                height: 82
                radius: Theme.controlRadius
                color: Theme.surfaceAltColor

                property var sample: (root.selectedIndex >= 0 && root.selectedIndex < root.historyList.length)
                                     ? root.historyList[root.selectedIndex]
                                     : ({})

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 12
                    spacing: 4
                    Text {
                        text: "Sample #" + (root.selectedIndex + 1) +
                              "  •  CPU: " + Number(parent.parent.sample.cpu_pct || 0).toFixed(1) + "%" +
                              "  •  RAM: " + Number(parent.parent.sample.ram_pct || 0).toFixed(1) + "%"
                        color: Theme.textPrimary
                        font.pixelSize: 14
                        font.weight: Font.Bold
                    }
                    Text {
                        text: "Top CPU Culprit: " + (parent.parent.sample.top_cpu_proc || "-") +
                              " (" + Number(parent.parent.sample.top_cpu_pct || 0).toFixed(1) + "%)"
                        color: Theme.accentColor
                        font.pixelSize: 13
                    }
                    Text {
                        text: "Top RAM Culprit: " + (parent.parent.sample.top_ram_proc || "-") +
                              " (" + Number(parent.parent.sample.top_ram_mb || 0).toFixed(1) + " MiB)"
                        color: "#34d399"
                        font.pixelSize: 13
                    }
                }
            }
        }

        Item { Layout.fillHeight: true }
    }
}
