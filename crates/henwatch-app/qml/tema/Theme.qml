// Única fonte de cor, fonte e medida. Os papéis estão no docs/DESIGN.md.
pragma Singleton
import QtQuick

QtObject {
    id: theme

    // Segue o tema do sistema, inclusive se ele mudar com o app aberto.
    property SystemPalette system: SystemPalette {}
    readonly property bool dark: system.window.hslLightness < 0.5

    readonly property color bg: dark ? "#121312" : "#e6e8e5"
    readonly property color surface: dark ? "#1b1c1b" : "#f6f7f5"
    readonly property color raised: dark ? "#262826" : "#ffffff"
    readonly property color line: dark ? "#313331" : "#cdd0cb"
    readonly property color lineStrong: dark ? "#757873" : "#70746e"
    readonly property color text: dark ? "#e9eae6" : "#1b1d1a"
    readonly property color textMuted: dark ? "#a7aaa4" : "#515550"
    // Só na linha selecionada e no botão principal. O neutro forte fica com foco, chave ligada e traço novo.
    readonly property color accent: dark ? "#8fa8bd" : "#3f5b73"
    readonly property color strong: dark ? "#e6e6df" : "#262825"
    readonly property color accentText: dark ? "#181917" : "#f6f7f5"
    readonly property color ok: dark ? "#93c9a1" : "#2c6e40"
    readonly property color warning: dark ? "#eeb366" : "#875000"
    readonly property color danger: dark ? "#f2948a" : "#a8321f"

    // A fonte geral é a do sistema. A de largura fixa chega do Rust, na abertura.
    readonly property real size: Qt.application.font.pointSize > 0 ? Qt.application.font.pointSize : 10
    readonly property real sizeSmall: size - 1
    readonly property real sizeTitle: size + 3
    property string mono: "monospace"

    readonly property int radius: 5
    readonly property int topBar: 48
    readonly property int control: 32
    readonly property int statusBar: 28
    readonly property int row: 56
    readonly property int list: 236
    readonly property int quick: 120
}
