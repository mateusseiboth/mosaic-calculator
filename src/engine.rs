//! Motor da calculadora padrão do Windows Phone: execução imediata, sem
//! precedência ("2 + 3 × 4 =" dá 20). "=" repetido refaz a última conta,
//! trocar de operador logo depois de outro só substitui o anterior.

use crate::format::{format_entry, format_number, split_sign};

#[cfg(test)]
mod tests {
    use super::*;

    /// Teclas separadas por espaço, como o QML as manda: `calc("1 2 + 3 =")`.
    fn calc(keys: &str) -> Engine {
        let mut engine = Engine::default();
        keys.split_whitespace().filter_map(Key::parse).for_each(|k| engine.press(k));
        engine
    }

    fn display(keys: &str) -> String {
        calc(keys).display()
    }

    #[test]
    fn starts_at_zero() {
        let engine = Engine::default();
        assert_eq!(engine.display(), "0");
        assert_eq!(engine.expression(), "");
        assert!(!engine.has_memory());
    }

    #[test]
    fn typing_digits() {
        assert_eq!(display("1 2 3"), "123");
        assert_eq!(display("0 0 7"), "7");
        assert_eq!(display("1 2 3 4 5 6 7"), "1.234.567");
    }

    #[test]
    fn typing_decimals() {
        assert_eq!(display("1 , 5"), "1,5");
        assert_eq!(display("1 2 ,"), "12,");
        assert_eq!(display("1 , , 2"), "1,2");
        assert_eq!(display(","), "0,");
        assert_eq!(display("0 , 0 5"), "0,05");
        assert_eq!(display("1 . 5"), "1,5");
    }

    #[test]
    fn digit_limit_is_fifteen() {
        assert_eq!(display(&"1 ".repeat(20)), "111.111.111.111.111");
        assert_eq!(display(&format!("0 , {}", "1 ".repeat(20))), "0,111111111111111");
    }

    #[test]
    fn simple_operations() {
        assert_eq!(display("2 + 3 ="), "5");
        assert_eq!(display("9 − 1 2 ="), "-3");
        assert_eq!(display("6 × 7 ="), "42");
        assert_eq!(display("1 ÷ 4 ="), "0,25");
        assert_eq!(display("1 ÷ 3 ="), "0,333333333333333");
        assert_eq!(display("0 , 1 + 0 , 2 ="), "0,3");
        assert_eq!(display("1 0 0 0 × 1 0 0 0 ="), "1.000.000");
    }

    #[test]
    fn ascii_operator_keys_work_too() {
        assert_eq!(display("8 - 3 * 2 / 5 ="), "2");
    }

    #[test]
    fn no_precedence_runs_left_to_right() {
        assert_eq!(display("2 + 3 × 4 ="), "20");
        assert_eq!(display("2 + 3 ×"), "5");
    }

    #[test]
    fn expression_shows_the_chain() {
        assert_eq!(calc("1 2 + 3 ×").expression(), "12 + 3 ×");
        assert_eq!(calc("1 2 3 4 , 5 ×").expression(), "1.234,5 ×");
        assert_eq!(calc("2 + 3 =").expression(), "");
    }

    #[test]
    fn second_operator_replaces_the_first() {
        assert_eq!(display("5 + − 3 ="), "2");
        assert_eq!(calc("5 + −").expression(), "5 −");
    }

    #[test]
    fn equals_repeats_the_last_operation() {
        assert_eq!(display("2 + 3 = ="), "8");
        assert_eq!(display("2 + 3 = = ="), "11");
        assert_eq!(display("2 + 3 = 7 ="), "10");
        assert_eq!(display("5 + ="), "10");
    }

    #[test]
    fn result_feeds_the_next_operation() {
        assert_eq!(display("2 + 3 = × 4 ="), "20");
        assert_eq!(display("2 + 3 = 4"), "4");
    }

    #[test]
    fn dividing_by_zero_is_an_error() {
        let engine = calc("5 ÷ 0 =");
        assert_eq!(engine.display(), "Não é possível dividir por zero");
        assert_eq!(engine.expression(), "");
        assert_eq!(display("0 ÷ 0 ="), "Resultado indefinido");
        assert_eq!(display("5 ÷ 0 +"), "Não é possível dividir por zero");
    }

    #[test]
    fn error_only_accepts_clear_or_a_new_number() {
        let ignored = calc("5 ÷ 0 = + × = % neg back MR M+");
        assert_eq!(ignored.display(), "Não é possível dividir por zero");
        assert!(!ignored.has_memory());
        assert_eq!(display("5 ÷ 0 = 7"), "7");
        assert_eq!(display("5 ÷ 0 = ,"), "0,");
        assert_eq!(display("5 ÷ 0 = C"), "0");
        assert_eq!(display("5 ÷ 0 = 7 + 1 ="), "8");
    }

    #[test]
    fn overflow_is_an_error() {
        assert_eq!(apply(Operator::Multiply, f64::MAX, 2.0), Err(CalcError::Overflow));
        assert_eq!(apply(Operator::Add, 1.0, 2.0), Ok(3.0));
        assert_eq!(apply(Operator::Divide, 0.0, 0.0), Err(CalcError::Undefined));
        assert_eq!(apply(Operator::Divide, 1.0, 0.0), Err(CalcError::DivideByZero));
        assert_eq!(apply(Operator::Divide, 0.0, 4.0), Ok(0.0));
    }

    #[test]
    fn clear_resets_everything_but_memory() {
        let engine = calc("5 M+ 2 + 3 C");
        assert_eq!(engine.display(), "0");
        assert_eq!(engine.expression(), "");
        assert!(engine.has_memory());
        assert_eq!(display("2 + 3 = C ="), "0");
    }

    #[test]
    fn backspace_erases_the_last_digit() {
        assert_eq!(display("1 2 3 back"), "12");
        assert_eq!(display("5 back"), "0");
        assert_eq!(display("1 , back"), "1");
        assert_eq!(display("5 neg back"), "0");
        assert_eq!(display("0 , 5 neg back back"), "0");
    }

    #[test]
    fn backspace_does_not_touch_a_result() {
        assert_eq!(display("2 + 3 = back"), "5");
    }

    #[test]
    fn negate() {
        assert_eq!(display("5 neg"), "-5");
        assert_eq!(display("5 neg neg"), "5");
        assert_eq!(display("neg"), "0");
        assert_eq!(display("1 2 3 4 neg"), "-1.234");
        assert_eq!(display("2 + 3 = neg"), "-5");
        assert_eq!(display("0 − 1 2 3 4 ="), "-1.234");
    }

    #[test]
    fn negate_after_operator_gives_the_right_operand() {
        assert_eq!(display("5 + neg ="), "0");
        assert_eq!(display("5 + neg × 2 ="), "0");
    }

    #[test]
    fn percent_like_windows() {
        assert_eq!(display("2 0 0 + 1 0 % ="), "220");
        assert_eq!(display("2 0 0 − 1 0 % ="), "180");
        assert_eq!(display("5 0 × 1 0 % ="), "5");
        assert_eq!(display("5 0 %"), "0,5");
    }

    #[test]
    fn memory_keys() {
        assert_eq!(display("5 M+ C MR"), "5");
        assert_eq!(display("5 M+ 3 M+ MR"), "8");
        assert_eq!(display("5 M+ 3"), "3");
        assert_eq!(display("5 M- MR"), "-5");
        assert_eq!(display("MR"), "0");
        let engine = calc("5 M+ MC");
        assert!(!engine.has_memory());
        assert!(calc("5 M+").has_memory());
    }

    #[test]
    fn huge_results_go_scientific() {
        assert_eq!(display(&format!("{}× 1 0 0 0 =", "9 ".repeat(15))), "9,99999999999999e+17");
    }

    #[test]
    fn parses_keys() {
        assert_eq!(Key::parse("7"), Some(Key::Digit(7)));
        assert_eq!(Key::parse("÷"), Some(Key::Operator(Operator::Divide)));
        assert_eq!(Key::parse("−"), Some(Key::Operator(Operator::Subtract)));
        assert_eq!(Key::parse("M−"), Some(Key::MemorySubtract));
        assert_eq!(Key::parse("±"), Some(Key::Negate));
        assert_eq!(Key::parse("⌫"), Some(Key::Backspace));
        assert_eq!(Key::parse("12"), None);
        assert_eq!(Key::parse(""), None);
        assert_eq!(Key::parse("x"), None);
    }
}

/// Dígitos que cabem no visor (o f64 guarda 15 com exatidão).
pub const MAX_DIGITS: usize = 15;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

impl Operator {
    pub fn symbol(self) -> &'static str {
        match self {
            Operator::Add => "+",
            Operator::Subtract => "−",
            Operator::Multiply => "×",
            Operator::Divide => "÷",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Digit(u8),
    Comma,
    Operator(Operator),
    Equals,
    Clear,
    Backspace,
    Negate,
    Percent,
    MemoryClear,
    MemoryRecall,
    MemoryAdd,
    MemorySubtract,
}

impl Key {
    /// O nome que o QML manda em `press(key)`: "0".."9", ",", "+", "−" (ou
    /// "-"), "×" (ou "*"), "÷" (ou "/"), "=", "C", "back", "neg", "%", "MC",
    /// "MR", "M+", "M−" (ou "M-").
    pub fn parse(text: &str) -> Option<Self> {
        let key = match text {
            "+" => Key::Operator(Operator::Add),
            "-" | "−" => Key::Operator(Operator::Subtract),
            "*" | "×" => Key::Operator(Operator::Multiply),
            "/" | "÷" => Key::Operator(Operator::Divide),
            "," | "." => Key::Comma,
            "=" => Key::Equals,
            "C" | "c" => Key::Clear,
            "back" | "⌫" => Key::Backspace,
            "neg" | "±" => Key::Negate,
            "%" => Key::Percent,
            "MC" => Key::MemoryClear,
            "MR" => Key::MemoryRecall,
            "M+" => Key::MemoryAdd,
            "M-" | "M−" => Key::MemorySubtract,
            _ => return parse_digit(text),
        };
        Some(key)
    }
}

fn parse_digit(text: &str) -> Option<Key> {
    let mut chars = text.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return None;
    };
    c.to_digit(10).map(|d| Key::Digit(d as u8))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcError {
    DivideByZero,
    /// 0 ÷ 0.
    Undefined,
    /// O resultado passou do maior número que o f64 representa.
    Overflow,
}

impl CalcError {
    pub fn message(self) -> &'static str {
        match self {
            CalcError::DivideByZero => "Não é possível dividir por zero",
            CalcError::Undefined => "Resultado indefinido",
            CalcError::Overflow => "Estouro",
        }
    }
}

pub fn apply(op: Operator, left: f64, right: f64) -> Result<f64, CalcError> {
    let result = match op {
        Operator::Add => left + right,
        Operator::Subtract => left - right,
        Operator::Multiply => left * right,
        Operator::Divide => return divide(left, right),
    };
    require_finite(result)
}

fn divide(left: f64, right: f64) -> Result<f64, CalcError> {
    match (left == 0.0, right == 0.0) {
        (true, true) => Err(CalcError::Undefined),
        (false, true) => Err(CalcError::DivideByZero),
        _ => require_finite(left / right),
    }
}

fn require_finite(value: f64) -> Result<f64, CalcError> {
    value.is_finite().then_some(value).ok_or(CalcError::Overflow)
}

/// O que o visor grande mostra.
#[derive(Debug, Clone, PartialEq)]
enum Input {
    /// Número sendo digitado, com "." decimal e sem separadores ("-1234.5").
    Typing(String),
    /// Resultado ou valor pronto: o próximo dígito começa um número novo.
    Value(f64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Engine {
    input: Input,
    /// Operando da esquerda da conta pendente.
    accumulator: f64,
    pending: Option<Operator>,
    /// Acabou de apertar um operador: ainda não há operando da direita.
    awaiting_operand: bool,
    /// Última conta feita pelo "=", refeita quando ele é apertado de novo.
    repeat: Option<(Operator, f64)>,
    memory: Option<f64>,
    error: Option<CalcError>,
    /// Operandos e operadores da conta em curso, já formatados.
    expression: Vec<String>,
}

impl Default for Engine {
    fn default() -> Self {
        Self {
            input: Input::Value(0.0),
            accumulator: 0.0,
            pending: None,
            awaiting_operand: false,
            repeat: None,
            memory: None,
            error: None,
            expression: Vec::new(),
        }
    }
}

impl Engine {
    pub fn display(&self) -> String {
        if let Some(error) = self.error {
            return error.message().to_string();
        }
        match &self.input {
            Input::Typing(entry) => format_entry(entry),
            Input::Value(value) => format_number(*value),
        }
    }

    pub fn expression(&self) -> String {
        self.expression.join(" ")
    }

    pub fn has_memory(&self) -> bool {
        self.memory.is_some()
    }

    pub fn press(&mut self, key: Key) {
        if self.error.is_some() {
            return self.press_after_error(key);
        }
        match key {
            Key::Digit(digit) => self.type_digit(digit),
            Key::Comma => self.type_comma(),
            Key::Operator(op) => self.choose_operator(op),
            Key::Equals => self.calculate(),
            Key::Clear => self.clear(),
            Key::Backspace => self.erase_last(),
            Key::Negate => self.negate(),
            Key::Percent => self.apply_percent(),
            Key::MemoryClear => self.memory = None,
            Key::MemoryRecall => self.recall_memory(),
            Key::MemoryAdd => self.add_to_memory(1.0),
            Key::MemorySubtract => self.add_to_memory(-1.0),
        }
    }

    /// Com o erro na tela só o C e as teclas que começam um número novo
    /// fazem alguma coisa (como no Windows).
    fn press_after_error(&mut self, key: Key) {
        match key {
            Key::Digit(_) | Key::Comma | Key::Clear => {
                self.clear();
                self.press(key);
            }
            _ => {}
        }
    }

    fn type_digit(&mut self, digit: u8) {
        let entry = append_digit(self.take_entry(), digit);
        self.set_entry(entry);
    }

    fn type_comma(&mut self) {
        let entry = append_comma(self.take_entry());
        self.set_entry(entry);
    }

    fn set_entry(&mut self, entry: String) {
        self.input = Input::Typing(entry);
        self.awaiting_operand = false;
    }

    /// O número em digitação; depois de um resultado, um novo a partir do zero.
    fn take_entry(&self) -> String {
        match &self.input {
            Input::Typing(entry) => entry.clone(),
            Input::Value(_) => "0".to_string(),
        }
    }

    fn current_value(&self) -> f64 {
        match &self.input {
            Input::Typing(entry) => parse_entry(entry),
            Input::Value(value) => *value,
        }
    }

    fn choose_operator(&mut self, op: Operator) {
        if self.awaiting_operand && self.pending.is_some() {
            return self.replace_operator(op);
        }
        let operand = self.current_value();
        let Some(total) = self.settle(operand) else {
            return;
        };
        self.expression.push(format_number(operand));
        self.expression.push(op.symbol().to_string());
        self.accumulator = total;
        self.input = Input::Value(total);
        self.pending = Some(op);
        self.awaiting_operand = true;
        self.repeat = None;
    }

    fn replace_operator(&mut self, op: Operator) {
        self.pending = Some(op);
        if let Some(last) = self.expression.last_mut() {
            *last = op.symbol().to_string();
        }
    }

    /// Fecha a conta pendente com `operand`. None quando deu erro (que já
    /// ficou na tela).
    fn settle(&mut self, operand: f64) -> Option<f64> {
        let Some(op) = self.pending else {
            return Some(operand);
        };
        self.check(apply(op, self.accumulator, operand))
    }

    fn calculate(&mut self) {
        let operand = self.current_value();
        let step = match (self.pending, self.repeat) {
            (Some(op), _) => Some((op, self.accumulator, operand)),
            (None, Some((op, right))) => Some((op, operand, right)),
            (None, None) => None,
        };
        self.expression.clear();
        self.pending = None;
        self.awaiting_operand = false;
        self.input = Input::Value(operand);
        let Some((op, left, right)) = step else {
            return;
        };
        let Some(result) = self.check(apply(op, left, right)) else {
            return;
        };
        self.repeat = Some((op, right));
        self.input = Input::Value(result);
    }

    fn check(&mut self, result: Result<f64, CalcError>) -> Option<f64> {
        result.map_err(|error| self.fail(error)).ok()
    }

    fn fail(&mut self, error: CalcError) {
        *self = Self { memory: self.memory, error: Some(error), ..Self::default() };
    }

    fn clear(&mut self) {
        *self = Self { memory: self.memory, ..Self::default() };
    }

    fn erase_last(&mut self) {
        let Input::Typing(entry) = &self.input else {
            return;
        };
        let entry = remove_last_char(entry);
        self.input = Input::Typing(entry);
    }

    fn negate(&mut self) {
        self.input = match &self.input {
            Input::Typing(entry) => Input::Typing(toggle_sign(entry)),
            Input::Value(value) => Input::Value(-value),
        };
        self.awaiting_operand = false;
    }

    /// Como o Windows: com + ou − pendente, a porcentagem é do primeiro
    /// operando ("200 + 10 %" soma 20); senão é só o número dividido por 100.
    fn apply_percent(&mut self) {
        let value = self.current_value();
        let percent = match self.pending {
            Some(Operator::Add | Operator::Subtract) => self.accumulator * value / 100.0,
            _ => value / 100.0,
        };
        self.input = Input::Value(percent);
        self.awaiting_operand = false;
    }

    fn recall_memory(&mut self) {
        let Some(memory) = self.memory else {
            return;
        };
        self.input = Input::Value(memory);
        self.awaiting_operand = false;
    }

    fn add_to_memory(&mut self, sign: f64) {
        let value = self.current_value();
        self.memory = Some(self.memory.unwrap_or(0.0) + sign * value);
        self.input = Input::Value(value);
    }
}

fn append_digit(entry: String, digit: u8) -> String {
    if count_digits(&entry) >= MAX_DIGITS {
        return entry;
    }
    let (sign, unsigned) = split_sign(&entry);
    if unsigned == "0" {
        return format!("{sign}{digit}");
    }
    format!("{entry}{digit}")
}

fn append_comma(entry: String) -> String {
    if entry.contains('.') {
        return entry;
    }
    entry + "."
}

/// Dígitos que contam para o limite: o zero sozinho antes da vírgula não conta.
fn count_digits(entry: &str) -> usize {
    let digits = entry.chars().filter(char::is_ascii_digit).count();
    let (_, unsigned) = split_sign(entry);
    digits - usize::from(unsigned.starts_with('0'))
}

fn remove_last_char(entry: &str) -> String {
    let mut out = entry.to_string();
    out.pop();
    match out.as_str() {
        "" | "-" | "-0" => "0".to_string(),
        _ => out,
    }
}

fn toggle_sign(entry: &str) -> String {
    if entry == "0" {
        return entry.to_string();
    }
    match entry.strip_prefix('-') {
        Some(rest) => rest.to_string(),
        None => format!("-{entry}"),
    }
}

fn parse_entry(entry: &str) -> f64 {
    entry.trim_end_matches('.').parse().unwrap_or(0.0)
}
