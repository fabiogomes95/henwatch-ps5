// Os ícones de estado, desenhados na cor do tema.
import QtQuick
import io.github.fabiogomes95.henwatch

Canvas {
    id: icon

    property string kind: "upToDate"
    readonly property color ink: ({
        upToDate: Theme.ok,
        worth: Theme.warning,
        failed: Theme.danger
    })[kind] ?? Theme.text

    width: 16
    height: 16
    onKindChanged: requestPaint()
    onInkChanged: requestPaint()

    onPaint: {
        const pen = getContext("2d");
        pen.reset();
        pen.strokeStyle = ink;
        pen.fillStyle = ink;
        pen.lineWidth = 1.6;
        pen.lineCap = "round";
        pen.lineJoin = "round";
        pen.beginPath();
        if (kind === "upToDate") {
            pen.moveTo(3, 8.5);
            pen.lineTo(6.5, 12);
            pen.lineTo(13.5, 4.5);
        } else if (kind === "worth") {
            pen.moveTo(8, 2);
            pen.lineTo(14.5, 13.5);
            pen.lineTo(1.5, 13.5);
            pen.closePath();
            pen.moveTo(8, 6.5);
            pen.lineTo(8, 9.3);
            pen.moveTo(8, 11.4);
            pen.lineTo(8, 11.5);
        } else if (kind === "failed") {
            pen.moveTo(4, 4);
            pen.lineTo(12, 12);
            pen.moveTo(12, 4);
            pen.lineTo(4, 12);
        } else if (kind === "checking") {
            pen.arc(8, 8, 5.5, 0, 1.5 * Math.PI);
        } else {
            pen.arc(8, 8, 3, 0, 2 * Math.PI);
            pen.fill();
            return;
        }
        pen.stroke();
    }

    RotationAnimation on rotation {
        running: icon.kind === "checking" && icon.visible
        loops: Animation.Infinite
        from: 0
        to: 360
        duration: 900
        onRunningChanged: if (!running) icon.rotation = 0
    }
}
