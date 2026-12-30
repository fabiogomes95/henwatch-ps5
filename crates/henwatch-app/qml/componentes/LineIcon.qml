// Os ícones de ação, em traço, na cor de quem usa.
import QtQuick
import io.github.fabiogomes95.henwatch

Canvas {
    id: icon

    // gear, plus, down ou more.
    property string kind: "plus"
    property color ink: Theme.text

    width: 16
    height: 16
    onKindChanged: requestPaint()
    onInkChanged: requestPaint()

    onPaint: {
        const pen = getContext("2d");
        pen.reset();
        pen.strokeStyle = ink;
        pen.lineWidth = 1.3;
        pen.lineCap = "round";
        pen.lineJoin = "round";
        pen.beginPath();
        if (kind === "gear") {
            // Oito dentes: quatro pontos por dente, entre o raio de dentro e o de fora.
            for (let i = 0; i < 32; i++) {
                const radius = i % 4 < 2 ? 7.2 : 5.4;
                const angle = (i - 0.5 + (i % 2 ? -0.15 : 0.15)) * Math.PI / 16;
                pen.lineTo(8 + radius * Math.cos(angle), 8 + radius * Math.sin(angle));
            }
            pen.closePath();
            pen.moveTo(10.3, 8);
            pen.arc(8, 8, 2.3, 0, 2 * Math.PI);
        } else if (kind === "down") {
            pen.moveTo(4.5, 6.5);
            pen.lineTo(8, 10);
            pen.lineTo(11.5, 6.5);
        } else if (kind === "more") {
            pen.fillStyle = ink;
            for (const x of [3, 8, 13]) {
                pen.moveTo(x + 1.3, 8);
                pen.arc(x, 8, 1.3, 0, 2 * Math.PI);
            }
            pen.fill();
            return;
        } else {
            pen.moveTo(8, 3);
            pen.lineTo(8, 13);
            pen.moveTo(3, 8);
            pen.lineTo(13, 8);
        }
        pen.stroke();
    }
}
