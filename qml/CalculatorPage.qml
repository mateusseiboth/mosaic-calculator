import QtQuick
import Mosaic.Controls

// Calculadora padrão em retrato: o visor no alto, alinhado à direita, com a
// conta em curso em letra pequena acima, e o teclado em grade embaixo.
Page {
    id: page

    property var calculator

    readonly property real gap: 2.7                     // 3 no WP
    readonly property real keypadHeight: height * 0.62
    readonly property real keyWidth: (width - gap * 5) / 4
    // Cinco linhas inteiras e a de memória, mais baixa.
    readonly property real keyHeight: (keypadHeight - gap * 6) / 5.55
    readonly property real memoryHeight: keyHeight * 0.55
    readonly property bool hasMemory: calculator ? calculator.hasMemory : false

    // Linhas do teclado, de cima para baixo. `code` vai para press(); `kind`
    // escolhe a cor; `needsMemory` apaga a tecla enquanto a memória está vazia.
    readonly property var rows: [
        [
            { code: "MC", kind: "memory", needsMemory: true },
            { code: "MR", kind: "memory", needsMemory: true },
            { code: "M+", kind: "memory" },
            { code: "M−", kind: "memory" }
        ],
        [
            { code: "C", kind: "operator" },
            { code: "back", icon: "backspace", kind: "operator" },
            { code: "%", kind: "operator" },
            { code: "÷", kind: "operator" }
        ],
        [ { code: "7" }, { code: "8" }, { code: "9" }, { code: "×", kind: "operator" } ],
        [ { code: "4" }, { code: "5" }, { code: "6" }, { code: "−", kind: "operator" } ],
        [ { code: "1" }, { code: "2" }, { code: "3" }, { code: "+", kind: "operator" } ],
        [
            { code: "neg", label: "±", kind: "operator" },
            { code: "0" },
            { code: "," },
            { code: "=", kind: "equals" }
        ]
    ]

    // Teclado físico: teclas especiais por código, o resto pelo caractere.
    readonly property var keyCodes: ({
        [Qt.Key_Return]: "=",
        [Qt.Key_Enter]: "=",
        [Qt.Key_Backspace]: "back",
        [Qt.Key_Delete]: "C"
    })
    readonly property var keyTexts: ({
        "+": "+", "-": "−", "*": "×", "/": "÷", "=": "=", "%": "%", ",": ",", ".": ","
    })

    function press(code) {
        if (calculator) calculator.press(code)
    }

    function findCode(event) {
        if (keyCodes[event.key]) return keyCodes[event.key]
        if (/^[0-9]$/.test(event.text)) return event.text
        return keyTexts[event.text] || ""
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Text {
        id: memoryMark
        anchors { left: parent.left; leftMargin: Theme.pageMargin; verticalCenter: expression.verticalCenter }
        visible: page.hasMemory
        text: "M"
        color: Theme.subtle
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontMedium
    }

    Text {
        id: expression
        anchors {
            left: memoryMark.right; leftMargin: Theme.margin
            right: parent.right; rightMargin: Theme.pageMargin
            bottom: display.top
        }
        text: page.calculator ? page.calculator.expression : ""
        horizontalAlignment: Text.AlignRight
        elide: Text.ElideLeft
        color: Theme.subtle
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontMedium
    }

    // O número grande: diminui quando não cabe na largura.
    Text {
        id: display
        anchors {
            left: parent.left; right: parent.right; margins: Theme.pageMargin
            bottom: keypad.top; bottomMargin: Theme.margin
        }
        height: 110
        text: page.calculator ? page.calculator.display : "0"
        horizontalAlignment: Text.AlignRight
        verticalAlignment: Text.AlignBottom
        wrapMode: Text.NoWrap
        fontSizeMode: Text.HorizontalFit
        minimumPixelSize: 22
        color: Theme.foreground
        font.family: Theme.fontFamily
        font.weight: Font.Light
        font.pixelSize: 86                               // 96 no WP (×0,9); pixelSize é inteiro
    }

    Column {
        id: keypad
        x: page.gap
        anchors.bottom: parent.bottom
        anchors.bottomMargin: page.gap
        spacing: page.gap

        Repeater {
            model: page.rows
            delegate: Row {
                id: row
                required property var modelData
                required property int index
                spacing: page.gap

                Repeater {
                    model: row.modelData
                    delegate: CalcKey {
                        required property var modelData
                        width: page.keyWidth
                        height: row.index === 0 ? page.memoryHeight : page.keyHeight
                        code: modelData.code
                        label: modelData.label || modelData.code
                        icon: modelData.icon || ""
                        kind: modelData.kind || "digit"
                        active: !modelData.needsMemory || page.hasMemory
                        onActivated: (code) => page.press(code)
                    }
                }
            }
        }
    }

    // Recebe o teclado físico; Voltar e Esc seguem para o PageStack.
    Item {
        focus: true
        Component.onCompleted: forceActiveFocus()
        Keys.onPressed: (event) => {
            const code = page.findCode(event)
            if (!code) return
            page.press(code)
            event.accepted = true
        }
    }
}
