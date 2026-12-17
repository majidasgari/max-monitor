import QtQuick

Item {
    id: root
    property var values: []
    property color lineColor: Theme.accentColor
    property real maxValue: 100.0
    property bool autoScale: false
    property string unitSuffix: "%"

    implicitHeight: 110

    onValuesChanged: if (root.visible) canvas.requestPaint()
    onLineColorChanged: if (root.visible) canvas.requestPaint()
    onVisibleChanged: if (root.visible) canvas.requestPaint()

    Canvas {
        id: canvas
        anchors.fill: parent
        antialiasing: true

        onPaint: {
            const ctx = getContext("2d");
            const w = width;
            const h = height;
            ctx.clearRect(0, 0, w, h);

            if (w <= 4 || h <= 4) return;

            // Subtle horizontal grid lines
            ctx.strokeStyle = Qt.rgba(Theme.borderColor.r, Theme.borderColor.g, Theme.borderColor.b, 0.45);
            ctx.lineWidth = 1;
            for (let g = 1; g <= 3; g++) {
                const gy = (h / 4) * g;
                ctx.beginPath();
                ctx.moveTo(0, gy);
                ctx.lineTo(w, gy);
                ctx.stroke();
            }

            const pts = root.values || [];
            if (pts.length < 2) return;

            let maxV = root.maxValue;
            if (root.autoScale) {
                maxV = 1.0;
                for (let i = 0; i < pts.length; i++) {
                    if (pts[i] > maxV) maxV = pts[i];
                }
                maxV *= 1.15;
            }

            const stepX = w / Math.max(1, pts.length - 1);

            // Gradient fill
            const grad = ctx.createLinearGradient(0, 0, 0, h);
            grad.addColorStop(0.0, Qt.rgba(root.lineColor.r, root.lineColor.g, root.lineColor.b, 0.35));
            grad.addColorStop(1.0, Qt.rgba(root.lineColor.r, root.lineColor.g, root.lineColor.b, 0.02));

            ctx.beginPath();
            ctx.moveTo(0, h);
            for (let i = 0; i < pts.length; i++) {
                const x = i * stepX;
                const norm = Math.max(0, Math.min(1, pts[i] / maxV));
                const y = h - norm * (h - 8) - 4;
                ctx.lineTo(x, y);
            }
            ctx.lineTo((pts.length - 1) * stepX, h);
            ctx.closePath();
            ctx.fillStyle = grad;
            ctx.fill();

            // Crisp line stroke
            ctx.beginPath();
            for (let i = 0; i < pts.length; i++) {
                const x = i * stepX;
                const norm = Math.max(0, Math.min(1, pts[i] / maxV));
                const y = h - norm * (h - 8) - 4;
                if (i === 0) ctx.moveTo(x, y);
                else ctx.lineTo(x, y);
            }
            ctx.strokeStyle = root.lineColor;
            ctx.lineWidth = 2.2;
            ctx.stroke();
        }
    }
}
