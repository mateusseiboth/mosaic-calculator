import QtQuick
import Mosaic.Controls

// Uma tecla da calculadora: retângulo sem cantos arredondados que clareia
// enquanto o dedo está em cima, como no Windows Phone.
Rectangle {
    id: cell

    // O que vai para Calculator.press().
    property string code
    property string label: code
    // Glifo do conjunto de ícones no lugar do texto (ex.: "backspace").
    property string icon: ""
    // digit | operator | memory | equals: escolhe a cor e o tamanho do texto.
    property string kind: "digit"
    property bool active: true
    signal activated(string code)

    // Cor em repouso e pressionada de cada tipo de tecla, no tema escuro e
    // no claro (cinzas claros sobre o fundo branco).
    readonly property var darkColors: ({
        digit: { idle: "#333333", pressed: "#5c5c5c" },
        operator: { idle: "#262626", pressed: "#4d4d4d" },
        memory: { idle: "#1a1a1a", pressed: "#404040" }
    })
    readonly property var lightColors: ({
        digit: { idle: "#e6e6e6", pressed: "#c4c4c4" },
        operator: { idle: "#d9d9d9", pressed: "#b8b8b8" },
        memory: { idle: "#f2f2f2", pressed: "#cccccc" }
    })
    readonly property var colors: kind === "equals"
        ? { idle: Theme.accent, pressed: Qt.lighter(Theme.accent, 1.35) }
        : (Theme.light ? lightColors : darkColors)[kind] || (Theme.light ? lightColors : darkColors).digit
    // Sobre a cor de destaque o texto fica branco nos dois temas.
    readonly property color ink: kind === "equals" ? "#ffffff" : Theme.foreground

    color: area.pressed ? colors.pressed : colors.idle
    opacity: active ? 1 : 0.4

    Text {
        anchors.centerIn: parent
        visible: cell.icon.length === 0
        text: cell.label
        color: cell.ink
        font.family: Theme.fontFamily
        font.pixelSize: cell.kind === "memory" ? Theme.fontMedium : Theme.fontExtraLarge
        font.weight: cell.kind === "memory" ? Font.Normal : Font.Light
    }

    Icon {
        anchors.centerIn: parent
        visible: cell.icon.length > 0
        name: cell.icon
        size: 30
        color: cell.ink
    }

    MouseArea {
        id: area
        anchors.fill: parent
        enabled: cell.active
        onClicked: cell.activated(cell.code)
    }
}
