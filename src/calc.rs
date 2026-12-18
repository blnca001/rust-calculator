//! Разбор и вычисление арифметических выражений.
//!
//! Поддерживаются:
//! - числа (в том числе десятичные и в экспоненциальной записи);
//! - операции `+`, `−`, `×`, `÷` с обычным приоритетом;
//! - скобки и унарный минус;
//! - постфиксные операции `%` (деление на 100) и `²` (возведение в квадрат).

use std::fmt;

/// Ошибка разбора или вычисления выражения.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcError {
    /// Пустая строка.
    Empty,
    /// Выражение закончилось раньше времени, например `12 +`.
    Incomplete,
    /// Символ, который не может встречаться в выражении.
    UnexpectedChar(char),
    /// Синтаксическая ошибка.
    Syntax,
    /// Не закрыта открывающая скобка.
    MissingClosingParen,
    /// Закрывающая скобка без пары.
    ExtraClosingParen,
    /// Деление на ноль.
    DivisionByZero,
    /// Результат перестал помещаться в `f64`.
    Overflow,
}

impl CalcError {
    /// Текст ошибки для показа пользователю.
    pub fn message(&self) -> String {
        match self {
            Self::Empty => "Введите выражение".to_owned(),
            Self::Incomplete => "Незавершённое выражение".to_owned(),
            Self::UnexpectedChar(c) => format!("Неизвестный символ: {c}"),
            Self::Syntax => "Неверное выражение".to_owned(),
            Self::MissingClosingParen => "Не хватает закрывающей скобки".to_owned(),
            Self::ExtraClosingParen => "Лишняя закрывающая скобка".to_owned(),
            Self::DivisionByZero => "Деление на ноль".to_owned(),
            Self::Overflow => "Число слишком велико".to_owned(),
        }
    }

    /// Ошибки, которые полезно показывать сразу при вводе, не дожидаясь `=`.
    pub fn is_live_visible(&self) -> bool {
        matches!(self, Self::DivisionByZero | Self::Overflow)
    }
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}

impl std::error::Error for CalcError {}

/// Вычисляет выражение.
pub fn evaluate(input: &str) -> Result<f64, CalcError> {
    if input.trim().is_empty() {
        return Err(CalcError::Empty);
    }

    let normalized = normalize(input);
    let mut parser = Parser::new(&normalized);
    let value = parser.parse_expr()?;

    parser.skip_whitespace();
    if let Some(ch) = parser.peek() {
        return Err(if ch == ')' {
            CalcError::ExtraClosingParen
        } else {
            CalcError::Syntax
        });
    }

    Ok(value)
}

/// Применяет постфиксную операцию к уже вычисленному значению.
pub fn apply_postfix(value: f64, op: char) -> Result<f64, CalcError> {
    match op {
        '%' => finite(value / 100.0),
        '²' => finite(value * value),
        _ => Err(CalcError::Syntax),
    }
}

/// Форматирует результат для показа и для продолжения вычислений.
///
/// Результат всегда можно снова передать в [`evaluate`].
pub fn format_result(value: f64) -> String {
    if !value.is_finite() {
        return "Ошибка".to_owned();
    }
    if value == 0.0 {
        return "0".to_owned();
    }

    let abs = value.abs();
    let raw = if abs >= 1e12 || abs < 1e-9 {
        trim_scientific(&format!("{value:.8e}"))
    } else {
        trim_decimal_zeros(&format!("{value:.10}")).to_owned()
    };

    raw.replace('-', "−")
}

/// Превращает компактную строку выражения в удобочитаемую:
/// `12+3×(4−1)` → `12 + 3 × (4 − 1)`.
pub fn format_expression(input: &str) -> String {
    let chars: Vec<char> = input
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            '*' => '×',
            '/' => '÷',
            '-' => '−',
            ',' => '.',
            other => other,
        })
        .collect();

    let mut out = String::with_capacity(input.len() + 8);
    let mut prev: Option<char> = None;

    for &ch in &chars {
        // Знак приклеивается к числу, если это унарный минус или знак экспоненты.
        let attached_sign = matches!(ch, '+' | '−')
            && (prev.is_none() || matches!(prev, Some('e' | 'E' | '+' | '−' | '×' | '÷' | '(')));

        if attached_sign {
            out.push(ch);
        } else if matches!(ch, '+' | '−' | '×' | '÷') {
            while out.ends_with(' ') {
                out.pop();
            }
            if !out.is_empty() {
                out.push(' ');
            }
            out.push(ch);
            out.push(' ');
        } else if ch == ')' {
            while out.ends_with(' ') {
                out.pop();
            }
            out.push(')');
        } else {
            out.push(ch);
        }

        prev = Some(ch);
    }

    out.trim_end().to_owned()
}

// ---------------------------------------------------------------------------
// Внутренняя реализация
// ---------------------------------------------------------------------------

/// Приводит символы к ASCII-виду, понятному парсеру.
fn normalize(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            '−' => '-',
            '×' => '*',
            '÷' => '/',
            ',' => '.',
            other => other,
        })
        .collect()
}

fn finite(value: f64) -> Result<f64, CalcError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(CalcError::Overflow)
    }
}

fn trim_decimal_zeros(text: &str) -> &str {
    if !text.contains('.') {
        return text;
    }
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" { "0" } else { trimmed }
}

fn trim_scientific(text: &str) -> String {
    let Some((mantissa, exponent)) = text.split_once('e') else {
        return text.to_owned();
    };
    let mantissa = if mantissa.contains('.') {
        let trimmed = mantissa.trim_end_matches('0').trim_end_matches('.');
        if trimmed == "-0" { "0" } else { trimmed }
    } else {
        mantissa
    };
    format!("{mantissa}e{exponent}")
}

/// Рекурсивный спуск по грамматике:
///
/// ```text
/// expr    := term (('+' | '-') term)*
/// term    := unary (('*' | '/') unary)*
/// unary   := ('+' | '-') unary | postfix
/// postfix := primary ('%' | '²')*
/// primary := NUMBER | '(' expr ')'
/// ```
struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn new(src: &str) -> Self {
        Self {
            chars: src.chars().collect(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn skip_whitespace(&mut self) {
        while self.peek().is_some_and(|c| c.is_whitespace()) {
            self.pos += 1;
        }
    }

    fn parse_expr(&mut self) -> Result<f64, CalcError> {
        let mut value = self.parse_term()?;

        loop {
            self.skip_whitespace();
            match self.peek() {
                Some('+') => {
                    self.pos += 1;
                    let rhs = self.parse_term()?;
                    value = finite(value + rhs)?;
                }
                Some('-') => {
                    self.pos += 1;
                    let rhs = self.parse_term()?;
                    value = finite(value - rhs)?;
                }
                _ => break,
            }
        }

        Ok(value)
    }

    fn parse_term(&mut self) -> Result<f64, CalcError> {
        let mut value = self.parse_unary()?;

        loop {
            self.skip_whitespace();
            match self.peek() {
                Some('*') => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    value = finite(value * rhs)?;
                }
                Some('/') => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    if rhs == 0.0 {
                        return Err(CalcError::DivisionByZero);
                    }
                    value = finite(value / rhs)?;
                }
                _ => break,
            }
        }

        Ok(value)
    }

    fn parse_unary(&mut self) -> Result<f64, CalcError> {
        self.skip_whitespace();
        match self.peek() {
            Some('+') => {
                self.pos += 1;
                self.parse_unary()
            }
            Some('-') => {
                self.pos += 1;
                let value = self.parse_unary()?;
                Ok(-value)
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<f64, CalcError> {
        let mut value = self.parse_primary()?;

        loop {
            self.skip_whitespace();
            match self.peek() {
                Some('%') => {
                    self.pos += 1;
                    value /= 100.0;
                }
                Some('²') => {
                    self.pos += 1;
                    value = finite(value * value)?;
                }
                _ => break,
            }
        }

        Ok(value)
    }

    fn parse_primary(&mut self) -> Result<f64, CalcError> {
        self.skip_whitespace();
        match self.peek() {
            None => Err(CalcError::Incomplete),
            Some('(') => {
                self.pos += 1;
                let value = self.parse_expr()?;
                self.skip_whitespace();
                match self.peek() {
                    Some(')') => {
                        self.pos += 1;
                        Ok(value)
                    }
                    None => Err(CalcError::MissingClosingParen),
                    Some(_) => Err(CalcError::Syntax),
                }
            }
            Some(')') => Err(CalcError::Syntax),
            Some(c) if c.is_ascii_digit() || c == '.' => self.parse_number(),
            Some(c) => Err(CalcError::UnexpectedChar(c)),
        }
    }

    fn parse_number(&mut self) -> Result<f64, CalcError> {
        let start = self.pos;
        let mut has_digit = false;

        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
            has_digit = true;
        }

        if self.peek() == Some('.') {
            self.pos += 1;
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.pos += 1;
                has_digit = true;
            }
        }

        if !has_digit {
            return Err(CalcError::Syntax);
        }

        // Экспоненциальная запись: 1e10, 2.5e−3, 1E+4.
        if matches!(self.peek(), Some('e' | 'E')) {
            let exponent_start = self.pos;
            self.pos += 1;
            if matches!(self.peek(), Some('+' | '-')) {
                self.pos += 1;
            }
            let digits_start = self.pos;
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.pos += 1;
            }
            if self.pos == digits_start {
                // Нет цифр после e — не считаем это экспонентой.
                self.pos = exponent_start;
            }
        }

        let raw: String = self.chars[start..self.pos].iter().collect();
        let normalized = if raw.ends_with('.') {
            format!("{raw}0")
        } else if raw.starts_with('.') {
            format!("0{raw}")
        } else {
            raw
        };

        let value: f64 = normalized.parse().map_err(|_| CalcError::Syntax)?;
        finite(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(input: &str) -> Result<f64, CalcError> {
        evaluate(input)
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "получено {actual}, ожидалось {expected}"
        );
    }

    #[test]
    fn basic_arithmetic_and_precedence() {
        assert_close(eval("2+2*2").unwrap(), 6.0);
        assert_close(eval("2 + 2 × 2").unwrap(), 6.0);
        assert_close(eval("(2 + 2) × 2").unwrap(), 8.0);
        assert_close(eval("10 / 4").unwrap(), 2.5);
        assert_close(eval("12 ÷ 3 ÷ 2").unwrap(), 2.0);
        assert_close(eval("10 − 3 − 2").unwrap(), 5.0);
    }

    #[test]
    fn unary_minus_and_parentheses() {
        assert_close(eval("−5 + 2").unwrap(), -3.0);
        assert_close(eval("−2 × 3").unwrap(), -6.0);
        assert_close(eval("2 × −3").unwrap(), -6.0);
        assert_close(eval("2 × (−3 + 5)").unwrap(), 4.0);
        assert_close(eval("−(−3) − (2 + 1)").unwrap(), 0.0);
        assert_close(eval("−2²").unwrap(), -4.0);
        assert_close(eval("(−2)²").unwrap(), 4.0);
    }

    #[test]
    fn decimals_and_scientific_notation() {
        assert_close(eval("0.1 + 0.2").unwrap(), 0.3);
        assert_close(eval(".5 + 1.25").unwrap(), 1.75);
        assert_close(eval("2. + 3").unwrap(), 5.0);
        assert_close(eval("1,5 × 2").unwrap(), 3.0);
        assert_close(eval("1e3 + 1").unwrap(), 1001.0);
        assert_close(eval("1.5e−2").unwrap(), 0.015);
        assert_close(eval("2E+3").unwrap(), 2000.0);
    }

    #[test]
    fn percent_and_square() {
        assert_close(eval("50%").unwrap(), 0.5);
        assert_close(eval("200 × 10%").unwrap(), 20.0);
        assert_close(eval("3² + 1").unwrap(), 10.0);
        assert_close(eval("(1 + 2)²").unwrap(), 9.0);
        assert_close(eval("(2 + 3)²%").unwrap(), 0.25);
        assert_close(apply_postfix(-3.0, '²').unwrap(), 9.0);
        assert_close(apply_postfix(25.0, '%').unwrap(), 0.25);
    }

    #[test]
    fn whitespace_is_ignored() {
        assert_close(eval("  12 × ( 3 + 1 ) ÷ 2 ").unwrap(), 24.0);
    }

    #[test]
    fn syntax_and_runtime_errors() {
        assert_eq!(eval(""), Err(CalcError::Empty));
        assert_eq!(eval("   "), Err(CalcError::Empty));
        assert_eq!(eval("2 +"), Err(CalcError::Incomplete));
        assert_eq!(eval("(2 + 3"), Err(CalcError::MissingClosingParen));
        assert_eq!(eval("2 + 3)"), Err(CalcError::ExtraClosingParen));
        assert_eq!(eval("()"), Err(CalcError::Syntax));
        assert_eq!(eval("2 3"), Err(CalcError::Syntax));
        assert_eq!(eval("2 + a"), Err(CalcError::UnexpectedChar('a')));
        assert_eq!(eval("@"), Err(CalcError::UnexpectedChar('@')));
        assert_eq!(eval("5 ÷ 0"), Err(CalcError::DivisionByZero));
        assert_eq!(eval("0 / 0"), Err(CalcError::DivisionByZero));
        assert_eq!(eval("1e308 × 10"), Err(CalcError::Overflow));
        assert_eq!(eval("1e999"), Err(CalcError::Overflow));
    }

    #[test]
    fn result_formatting() {
        assert_eq!(format_result(0.0), "0");
        assert_eq!(format_result(-0.0), "0");
        assert_eq!(format_result(3.0), "3");
        assert_eq!(format_result(-3.0), "−3");
        assert_eq!(format_result(0.1 + 0.2), "0.3");
        assert_eq!(format_result(1.0 / 3.0), "0.3333333333");
        assert_eq!(format_result(42.5), "42.5");
        assert_eq!(format_result(-0.000_000_000_1), "−1e−10");
        assert_eq!(format_result(1e20), "1e20");
        assert_eq!(format_result(1.25e-12), "1.25e−12");
    }

    #[test]
    fn formatted_results_can_be_evaluated_again() {
        for value in [123.456, -0.000_000_000_5, 9.87e25, -42.0, 0.1 + 0.2] {
            let text = format_result(value);
            let parsed = eval(&text).unwrap();
            assert_close(parsed, value);
        }
    }

    #[test]
    fn expression_formatting() {
        assert_eq!(format_expression("12+3×4"), "12 + 3 × 4");
        assert_eq!(format_expression("−3×(4−1)"), "−3 × (4 − 1)");
        assert_eq!(format_expression("12×−3"), "12 × −3");
        assert_eq!(format_expression("2×(−3)"), "2 × (−3)");
        assert_eq!(format_expression("50%+3²"), "50% + 3²");
        assert_eq!(format_expression("12+"), "12 +");
        assert_eq!(format_expression("1e−10+2"), "1e−10 + 2");
        assert_eq!(format_expression("12*3/4"), "12 × 3 ÷ 4");
        assert_eq!(format_expression(""), "");
    }
}
