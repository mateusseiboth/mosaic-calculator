//! Elemento QML `Calculator`: o visor, a expressão e a memória como
//! propriedades; `press(key)` recebe cada tecla. A conta é feita em
//! `engine`.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("app_id.h");
        fn set_desktop_file_name(name: &QString);
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// O número grande (ou a mensagem de erro), já formatado em pt-BR.
        #[qproperty(QString, display)]
        /// A conta em curso, em letra pequena acima do visor ("12 + 3 ×").
        #[qproperty(QString, expression)]
        #[qproperty(bool, has_memory)]
        type Calculator = super::CalculatorRust;

        /// Uma tecla: "0".."9", ",", "+", "−", "×", "÷", "=", "C", "back",
        /// "neg", "%", "MC", "MR", "M+", "M−". Outras são ignoradas.
        #[qinvokable]
        fn press(self: Pin<&mut Calculator>, key: &QString);
    }
}

use core::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use crate::engine::{Engine, Key};

pub struct CalculatorRust {
    display: QString,
    expression: QString,
    has_memory: bool,
    engine: Engine,
}

impl Default for CalculatorRust {
    fn default() -> Self {
        let engine = Engine::default();
        Self {
            display: QString::from(&engine.display()),
            expression: QString::default(),
            has_memory: false,
            engine,
        }
    }
}

impl qobject::Calculator {
    fn press(mut self: Pin<&mut Self>, key: &QString) {
        let Some(key) = Key::parse(&key.to_string()) else {
            return;
        };
        self.as_mut().rust_mut().engine.press(key);
        self.publish();
    }

    fn publish(mut self: Pin<&mut Self>) {
        let display = QString::from(&self.engine.display());
        let expression = QString::from(&self.engine.expression());
        let has_memory = self.engine.has_memory();
        self.as_mut().set_display(display);
        self.as_mut().set_expression(expression);
        self.as_mut().set_has_memory(has_memory);
    }
}
