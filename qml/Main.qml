import QtQuick
import QtQuick.Window
import Mosaic.Controls
import Mosaic.Calculator

Window {
    id: win
    width: 432
    height: 960
    visible: true
    visibility: Qt.platform.pluginName === "eglfs" ? Window.FullScreen : Window.Windowed
    color: Theme.background
    title: "Calculadora"

    Calculator { id: calculator }

    PageStack {
        id: stack
        anchors.fill: parent
        anchors.topMargin: Qt.platform.pluginName === "wayland" ? 0 : 26
        Component.onCompleted: push(Qt.resolvedUrl("CalculatorPage.qml"), { calculator: calculator })
    }

    // Desenvolvimento: `--screenshots=<dir>` salva uma conta sendo digitada,
    // o resultado e o erro de divisão por zero.
    Timer {
        readonly property string dir: {
            const a = Qt.application.arguments.find(s => s.startsWith("--screenshots="))
            return a ? a.split("=")[1] : ""
        }
        property int step: 0
        interval: 1300
        repeat: true
        running: dir.length > 0
        onTriggered: {
            const save = n => win.contentItem.grabToImage(r => r.saveToFile(dir + "/" + n + ".png"))
            const type = keys => keys.split(" ").forEach(k => calculator.press(k))
            const steps = [
                () => type("M+ C 1 2 3 4 , 5 × 3"),
                () => save("typing"),
                () => type("="),
                () => save("result"),
                () => type("C 5 ÷ 0 ="),
                () => save("error"),
            ]
            if (step < steps.length) steps[step]()
            else Qt.quit()
            step++
        }
    }
}
