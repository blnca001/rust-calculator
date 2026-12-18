//! Состояние калькулятора, обработка ввода и отрисовка интерфейса.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Event, FontId, Key, Painter, Rect, Sense, Stroke,
    StrokeKind, pos2, vec2,
};

use crate::calc::{self, CalcError};

const PADDING: i8 = 18;
const MAX_CONTENT_WIDTH: f32 = 440.0;
const MAX_INPUT_LEN: usize = 36;
const HEADER_HEIGHT: f32 = 22.0;
const DISPLAY_HEIGHT: f32 = 136.0;
const GRID_GAP: f32 = 8.0;

// ---------------------------------------------------------------------------
// Кнопки
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Digit(u8),
    Decimal,
    Add,
    Subtract,
    Multiply,
    Divide,
    OpenParen,
    CloseParen,
    Percent,
    Square,
    Negate,
    Clear,
    Backspace,
    Equals,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ButtonKind {
    Digit,
    Function,
    Operator,
    Equals,
}

struct KeySpec {
    label: &'static str,
    action: Action,
    kind: ButtonKind,
    col: u8,
    row: u8,
    span: u8,
    tooltip: Option<&'static str>,
}

const fn key(
    label: &'static str,
    action: Action,
    kind: ButtonKind,
    col: u8,
    row: u8,
    span: u8,
    tooltip: Option<&'static str>,
) -> KeySpec {
    KeySpec {
        label,
        action,
        kind,
        col,
        row,
        span,
        tooltip,
    }
}

const KEYS: [KeySpec; 23] = [
    key(
        "C",
        Action::Clear,
        ButtonKind::Function,
        0,
        0,
        1,
        Some("Очистить (Esc)"),
    ),
    key(
        "←",
        Action::Backspace,
        ButtonKind::Function,
        1,
        0,
        1,
        Some("Удалить последний символ (Backspace)"),
    ),
    key(
        "(",
        Action::OpenParen,
        ButtonKind::Function,
        2,
        0,
        1,
        Some("Открывающая скобка"),
    ),
    key(
        ")",
        Action::CloseParen,
        ButtonKind::Function,
        3,
        0,
        1,
        Some("Закрывающая скобка"),
    ),
    key("7", Action::Digit(7), ButtonKind::Digit, 0, 1, 1, None),
    key("8", Action::Digit(8), ButtonKind::Digit, 1, 1, 1, None),
    key("9", Action::Digit(9), ButtonKind::Digit, 2, 1, 1, None),
    key(
        "÷",
        Action::Divide,
        ButtonKind::Operator,
        3,
        1,
        1,
        Some("Деление"),
    ),
    key("4", Action::Digit(4), ButtonKind::Digit, 0, 2, 1, None),
    key("5", Action::Digit(5), ButtonKind::Digit, 1, 2, 1, None),
    key("6", Action::Digit(6), ButtonKind::Digit, 2, 2, 1, None),
    key(
        "×",
        Action::Multiply,
        ButtonKind::Operator,
        3,
        2,
        1,
        Some("Умножение"),
    ),
    key("1", Action::Digit(1), ButtonKind::Digit, 0, 3, 1, None),
    key("2", Action::Digit(2), ButtonKind::Digit, 1, 3, 1, None),
    key("3", Action::Digit(3), ButtonKind::Digit, 2, 3, 1, None),
    key(
        "−",
        Action::Subtract,
        ButtonKind::Operator,
        3,
        3,
        1,
        Some("Вычитание"),
    ),
    key("0", Action::Digit(0), ButtonKind::Digit, 0, 4, 1, None),
    key(
        ".",
        Action::Decimal,
        ButtonKind::Digit,
        1,
        4,
        1,
        Some("Десятичная точка"),
    ),
    key(
        "±",
        Action::Negate,
        ButtonKind::Function,
        2,
        4,
        1,
        Some("Сменить знак"),
    ),
    key(
        "+",
        Action::Add,
        ButtonKind::Operator,
        3,
        4,
        1,
        Some("Сложение"),
    ),
    key(
        "%",
        Action::Percent,
        ButtonKind::Function,
        0,
        5,
        1,
        Some("Процент: x% = x / 100"),
    ),
    key(
        "x²",
        Action::Square,
        ButtonKind::Function,
        1,
        5,
        1,
        Some("Возвести в квадрат"),
    ),
    key(
        "=",
        Action::Equals,
        ButtonKind::Equals,
        2,
        5,
        2,
        Some("Вычислить (Enter)"),
    ),
];

// ---------------------------------------------------------------------------
// Палитра
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct ButtonColors {
    bg: Color32,
    hover: Color32,
    active: Color32,
    text: Color32,
}

struct Palette {
    dark: bool,
    bg: Color32,
    display_bg: Color32,
    display_border: Color32,
    text: Color32,
    muted: Color32,
    accent: Color32,
    preview: Color32,
    error: Color32,
    digit_border: Color32,
    digit: ButtonColors,
    function: ButtonColors,
    operator: ButtonColors,
    equals: ButtonColors,
}

impl Palette {
    fn for_dark(dark: bool) -> Self {
        if dark {
            Self {
                dark,
                bg: Color32::from_rgb(17, 19, 24),
                display_bg: Color32::from_rgb(26, 29, 36),
                display_border: Color32::from_rgb(41, 46, 58),
                text: Color32::from_rgb(244, 246, 250),
                muted: Color32::from_rgb(140, 148, 166),
                accent: Color32::from_rgb(255, 159, 67),
                preview: Color32::from_rgb(255, 179, 92),
                error: Color32::from_rgb(255, 120, 120),
                digit_border: Color32::TRANSPARENT,
                digit: ButtonColors {
                    bg: Color32::from_rgb(37, 42, 52),
                    hover: Color32::from_rgb(48, 54, 68),
                    active: Color32::from_rgb(58, 66, 82),
                    text: Color32::from_rgb(244, 246, 250),
                },
                function: ButtonColors {
                    bg: Color32::from_rgb(52, 58, 71),
                    hover: Color32::from_rgb(65, 73, 89),
                    active: Color32::from_rgb(77, 86, 106),
                    text: Color32::from_rgb(232, 236, 244),
                },
                operator: ButtonColors {
                    bg: Color32::from_rgb(58, 50, 40),
                    hover: Color32::from_rgb(73, 61, 45),
                    active: Color32::from_rgb(89, 73, 50),
                    text: Color32::from_rgb(255, 184, 102),
                },
                equals: ButtonColors {
                    bg: Color32::from_rgb(255, 159, 67),
                    hover: Color32::from_rgb(255, 177, 92),
                    active: Color32::from_rgb(232, 140, 48),
                    text: Color32::from_rgb(27, 19, 8),
                },
            }
        } else {
            Self {
                dark,
                bg: Color32::from_rgb(238, 240, 245),
                display_bg: Color32::from_rgb(255, 255, 255),
                display_border: Color32::from_rgb(221, 225, 234),
                text: Color32::from_rgb(21, 25, 34),
                muted: Color32::from_rgb(104, 113, 132),
                accent: Color32::from_rgb(255, 149, 0),
                preview: Color32::from_rgb(184, 92, 0),
                error: Color32::from_rgb(192, 57, 43),
                digit_border: Color32::from_rgb(222, 226, 235),
                digit: ButtonColors {
                    bg: Color32::from_rgb(255, 255, 255),
                    hover: Color32::from_rgb(245, 247, 251),
                    active: Color32::from_rgb(232, 236, 243),
                    text: Color32::from_rgb(21, 25, 34),
                },
                function: ButtonColors {
                    bg: Color32::from_rgb(225, 229, 238),
                    hover: Color32::from_rgb(213, 219, 232),
                    active: Color32::from_rgb(201, 208, 224),
                    text: Color32::from_rgb(42, 49, 64),
                },
                operator: ButtonColors {
                    bg: Color32::from_rgb(255, 233, 210),
                    hover: Color32::from_rgb(255, 221, 184),
                    active: Color32::from_rgb(255, 208, 160),
                    text: Color32::from_rgb(173, 82, 0),
                },
                equals: ButtonColors {
                    bg: Color32::from_rgb(255, 149, 0),
                    hover: Color32::from_rgb(255, 167, 38),
                    active: Color32::from_rgb(240, 136, 0),
                    text: Color32::from_rgb(255, 255, 255),
                },
            }
        }
    }

    fn for_kind(&self, kind: ButtonKind) -> ButtonColors {
        match kind {
            ButtonKind::Digit => self.digit,
            ButtonKind::Function => self.function,
            ButtonKind::Operator => self.operator,
            ButtonKind::Equals => self.equals,
        }
    }
}

fn mix_color(from: Color32, to: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix =
        |a: u8, b: u8| -> u8 { (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8 };
    Color32::from_rgba_premultiplied(
        mix(from.r(), to.r()),
        mix(from.g(), to.g()),
        mix(from.b(), to.b()),
        mix(from.a(), to.a()),
    )
}

// ---------------------------------------------------------------------------
// Приложение
// ---------------------------------------------------------------------------

#[derive(Default)]
pub struct CalculatorApp {
    /// Текущее выражение в компактной записи: `12+3×4`.
    input: String,
    /// Вычисленное выражение для верхней строки дисплея: `12 + 3 × 4 =`.
    history: Option<String>,
    /// `true`, если в `input` сейчас находится результат вычисления.
    result_mode: bool,
    /// Ошибка, полученная при нажатии `=`.
    error: Option<CalcError>,
}

impl CalculatorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_theme(egui::ThemePreference::System);
        Self::default()
    }

    // -----------------------------------------------------------------------
    // Ввод с клавиатуры
    // -----------------------------------------------------------------------

    fn handle_keyboard(&mut self, ui: &egui::Ui) {
        let (events, modifiers) = ui.input(|i| (i.events.clone(), i.modifiers));
        if modifiers.command || modifiers.ctrl || modifiers.alt {
            return;
        }

        for event in events {
            match event {
                Event::Text(text) => {
                    for ch in text.chars() {
                        self.input_char(ch);
                    }
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    if modifiers.command || modifiers.ctrl || modifiers.alt {
                        continue;
                    }
                    match key {
                        Key::Enter => self.equals(),
                        Key::Backspace => self.backspace(),
                        Key::Escape | Key::Delete => self.clear(),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    fn input_char(&mut self, ch: char) {
        match ch {
            '0'..='9' => self.input_digit(ch as u8 - b'0'),
            '.' | ',' => self.input_decimal(),
            '+' => self.input_operator('+'),
            '-' | '−' => self.input_operator('−'),
            '*' | '×' => self.input_operator('×'),
            '/' | '÷' => self.input_operator('÷'),
            '(' => self.input_open_paren(),
            ')' => self.input_close_paren(),
            '%' => self.input_postfix('%'),
            '=' => self.equals(),
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    // Действия
    // -----------------------------------------------------------------------

    fn apply(&mut self, action: Action) {
        match action {
            Action::Digit(d) => self.input_digit(d),
            Action::Decimal => self.input_decimal(),
            Action::Add => self.input_operator('+'),
            Action::Subtract => self.input_operator('−'),
            Action::Multiply => self.input_operator('×'),
            Action::Divide => self.input_operator('÷'),
            Action::OpenParen => self.input_open_paren(),
            Action::CloseParen => self.input_close_paren(),
            Action::Percent => self.input_postfix('%'),
            Action::Square => self.input_postfix('²'),
            Action::Negate => self.toggle_sign(),
            Action::Clear => self.clear(),
            Action::Backspace => self.backspace(),
            Action::Equals => self.equals(),
        }
    }

    fn clear(&mut self) {
        self.input.clear();
        self.history = None;
        self.result_mode = false;
        self.error = None;
    }

    fn last_char(&self) -> Option<char> {
        self.input.chars().last()
    }

    fn char_count(&self) -> usize {
        self.input.chars().count()
    }

    fn can_push(&self, count: usize) -> bool {
        self.char_count() + count <= MAX_INPUT_LEN
    }

    fn push_char(&mut self, ch: char) -> bool {
        if self.can_push(1) {
            self.input.push(ch);
            true
        } else {
            false
        }
    }

    fn push_str(&mut self, text: &str) -> bool {
        if self.can_push(text.chars().count()) {
            self.input.push_str(text);
            true
        } else {
            false
        }
    }

    // -----------------------------------------------------------------------
    // Цифры и десятичная точка
    // -----------------------------------------------------------------------

    fn input_digit(&mut self, digit: u8) {
        if self.result_mode {
            self.clear();
        }
        self.error = None;

        // После `)`, `%` или `²` число не может идти без знака операции.
        if matches!(self.last_char(), Some(')' | '%' | '²')) {
            return;
        }

        let chars: Vec<char> = self.input.chars().collect();
        if let Some((start, end)) = trailing_number_bounds(&chars) {
            let token: String = chars[start..end].iter().collect();
            if token == "0" {
                if digit == 0 {
                    return;
                }
                let mut new_input: String = chars[..start].iter().collect();
                new_input.push((b'0' + digit) as char);
                self.input = new_input;
                return;
            }
        }

        self.push_char((b'0' + digit) as char);
    }

    fn input_decimal(&mut self) {
        if self.result_mode {
            self.clear();
            self.push_str("0.");
            return;
        }
        self.error = None;

        let chars: Vec<char> = self.input.chars().collect();
        match chars.last().copied() {
            None => {
                self.push_str("0.");
            }
            Some(c) if c.is_ascii_digit() => {
                if let Some((start, end)) = trailing_number_bounds(&chars) {
                    let token = &chars[start..end];
                    if token.contains(&'.') || token.contains(&'e') || token.contains(&'E') {
                        return;
                    }
                }
                self.push_char('.');
            }
            Some(')' | '%' | '²') => {}
            Some(c) if binary_op(c) || c == '(' => {
                self.push_str("0.");
            }
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    // Операции
    // -----------------------------------------------------------------------

    fn input_operator(&mut self, op: char) {
        if self.result_mode {
            self.history = None;
            self.result_mode = false;
            self.error = None;
        } else {
            self.error = None;
        }

        if self.input.is_empty() {
            if op == '−' {
                self.push_char('−');
            }
            return;
        }

        // Если число заканчивается точкой (`2.`), перед операцией дописываем ноль.
        let extra_for_dot = usize::from(self.last_char() == Some('.'));
        if !self.can_push(1 + extra_for_dot) {
            return;
        }
        if extra_for_dot == 1 {
            self.input.push('0');
        }

        let mut chars: Vec<char> = self.input.chars().collect();

        // Знак в конце — это ещё не набранный унарный минус: `12×−`.
        if ends_with_pending_unary_minus(&chars) {
            if op == '−' {
                return;
            }
            chars.pop();
            if let Some(last) = chars.last_mut()
                && binary_op(*last)
            {
                *last = op;
            }
            self.input = chars.into_iter().collect();
            return;
        }

        let Some(&last) = chars.last() else {
            return;
        };

        if last == '(' {
            if op == '−' {
                self.push_char('−');
            }
            return;
        }

        if binary_op(last) {
            if op == '−' && matches!(last, '×' | '÷') {
                // Разрешаем унарный минус после умножения и деления: `12×−3`.
                self.push_char('−');
            } else if let Some(slot) = chars.last_mut() {
                *slot = op;
                self.input = chars.into_iter().collect();
            }
            return;
        }

        self.push_char(op);
    }

    fn input_open_paren(&mut self) {
        if self.result_mode {
            self.clear();
        }
        self.error = None;

        let allowed = match self.last_char() {
            None => true,
            Some(c) => binary_op(c) || c == '(',
        };
        if allowed {
            self.push_char('(');
        }
    }

    fn input_close_paren(&mut self) {
        if self.result_mode {
            return;
        }
        self.error = None;

        let chars: Vec<char> = self.input.chars().collect();
        let open = chars.iter().filter(|&&c| c == '(').count();
        let close = chars.iter().filter(|&&c| c == ')').count();
        if open <= close {
            return;
        }

        let Some(&last) = chars.last() else {
            return;
        };
        let valid_end = last.is_ascii_digit() || matches!(last, ')' | '%' | '²' | '.');
        if !valid_end {
            return;
        }

        let extra_for_dot = usize::from(last == '.');
        if !self.can_push(1 + extra_for_dot) {
            return;
        }
        if extra_for_dot == 1 {
            self.input.push('0');
        }
        self.input.push(')');
    }

    fn input_postfix(&mut self, sym: char) {
        debug_assert!(matches!(sym, '%' | '²'));

        if self.result_mode {
            self.apply_postfix_to_result(sym);
            return;
        }
        self.error = None;

        let Some(last) = self.last_char() else {
            return;
        };
        let valid_end = last.is_ascii_digit() || matches!(last, ')' | '%' | '²' | '.');
        if !valid_end {
            return;
        }

        let extra_for_dot = usize::from(last == '.');
        if !self.can_push(1 + extra_for_dot) {
            return;
        }
        if extra_for_dot == 1 {
            self.input.push('0');
        }
        self.input.push(sym);
    }

    fn apply_postfix_to_result(&mut self, sym: char) {
        let value = match calc::evaluate(&self.input) {
            Ok(value) => value,
            Err(err) => {
                self.error = Some(err);
                return;
            }
        };

        match calc::apply_postfix(value, sym) {
            Ok(result) => {
                let shown = calc::format_expression(&self.input);
                let operand = if shown.starts_with('−') {
                    format!("({shown})")
                } else {
                    shown
                };
                self.history = Some(format!("{operand}{sym} ="));
                self.input = calc::format_result(result);
                self.result_mode = true;
                self.error = None;
            }
            Err(err) => {
                self.error = Some(err);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Смена знака, удаление, вычисление
    // -----------------------------------------------------------------------

    fn toggle_sign(&mut self) {
        if self.result_mode {
            let value = match calc::evaluate(&self.input) {
                Ok(value) => value,
                Err(err) => {
                    self.error = Some(err);
                    return;
                }
            };
            if value == 0.0 {
                return;
            }

            let shown = calc::format_expression(&self.input);
            self.history = Some(format!("−({shown}) ="));
            if let Some(rest) = self.input.strip_prefix('−') {
                self.input = rest.to_owned();
            } else {
                self.input.insert(0, '−');
            }
            self.error = None;
            return;
        }

        self.error = None;
        let mut chars: Vec<char> = self.input.chars().collect();

        let Some(&last) = chars.last() else {
            if self.can_push(1) {
                self.input.push('−');
            }
            return;
        };

        if last.is_ascii_digit() || last == '.' {
            let Some((start, _end)) = trailing_number_bounds(&chars) else {
                return;
            };
            let before = start.checked_sub(1).map(|idx| chars[idx]);

            match before {
                Some('+') => {
                    chars[start - 1] = '−';
                    self.input = chars.into_iter().collect();
                }
                Some('−') => {
                    let sign_idx = start - 1;
                    if sign_is_unary(&chars, sign_idx) {
                        chars.remove(sign_idx);
                    } else {
                        chars[sign_idx] = '+';
                    }
                    self.input = chars.into_iter().collect();
                }
                _ => {
                    if self.can_push(1) {
                        if start == 0 {
                            self.input.insert(0, '−');
                        } else {
                            chars.insert(start, '−');
                            self.input = chars.into_iter().collect();
                        }
                    }
                }
            }
            return;
        }

        if binary_op(last) {
            if last == '−' {
                if ends_with_pending_unary_minus(&chars) {
                    chars.pop();
                    self.input = chars.into_iter().collect();
                }
            } else {
                self.push_char('−');
            }
        } else if last == '(' {
            self.push_char('−');
        }
    }

    fn backspace(&mut self) {
        if self.result_mode {
            self.history = None;
            self.result_mode = false;
        }
        self.error = None;
        self.input.pop();
    }

    fn equals(&mut self) {
        if self.result_mode {
            return;
        }
        self.error = None;

        if self.input.is_empty() {
            self.history = None;
            self.error = Some(CalcError::Empty);
            return;
        }

        if self.last_char() == Some('.') && self.can_push(1) {
            self.input.push('0');
        }

        match calc::evaluate(&self.input) {
            Ok(value) => {
                let shown = calc::format_expression(&self.input);
                self.history = Some(format!("{shown} ="));
                self.input = calc::format_result(value);
                self.result_mode = true;
            }
            Err(err) => {
                self.history = None;
                self.result_mode = false;
                self.error = Some(err);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Тексты для дисплея
    // -----------------------------------------------------------------------

    fn main_text(&self) -> String {
        if self.input.is_empty() {
            "0".to_owned()
        } else if self.result_mode {
            self.input.replace('-', "−")
        } else {
            calc::format_expression(&self.input)
        }
    }

    /// Подсказка в нижней строке дисплея: `(текст, это_ошибка)`.
    fn hint(&self) -> Option<(String, bool)> {
        if let Some(err) = &self.error {
            return Some((err.message(), true));
        }
        if self.result_mode || self.input.is_empty() {
            return None;
        }

        let needs_evaluation = self
            .input
            .chars()
            .any(|c| matches!(c, '+' | '−' | '×' | '÷' | '(' | ')' | '%' | '²'));
        if !needs_evaluation {
            return None;
        }

        match calc::evaluate(&self.input) {
            Ok(value) => Some((format!("= {}", calc::format_result(value)), false)),
            Err(err) if err.is_live_visible() => Some((err.message(), true)),
            Err(_) => None,
        }
    }

    // -----------------------------------------------------------------------
    // Отрисовка
    // -----------------------------------------------------------------------

    fn draw_ui(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let area = ui.available_rect_before_wrap();
        let _ = ui.allocate_rect(area, Sense::hover());

        let content_width = area.width().min(MAX_CONTENT_WIDTH);
        let content = Rect::from_min_size(
            pos2(area.center().x - content_width * 0.5, area.top()),
            vec2(content_width, area.height()),
        );

        // Заголовок и подсказка по клавиатуре.
        let header = Rect::from_min_size(content.min, vec2(content_width, HEADER_HEIGHT));
        let painter = ui.painter();
        let header_center_y = header.center().y;
        painter.circle_filled(pos2(header.left() + 4.5, header_center_y), 4.5, pal.accent);
        painter.text(
            pos2(header.left() + 16.0, header_center_y),
            Align2::LEFT_CENTER,
            "Калькулятор",
            FontId::proportional(16.0),
            pal.text,
        );
        painter.text(
            pos2(header.right(), header_center_y),
            Align2::RIGHT_CENTER,
            "Enter — равно · Esc — сброс",
            FontId::proportional(12.0),
            pal.muted,
        );

        // Дисплей.
        let display = Rect::from_min_size(
            pos2(content.left(), header.bottom() + 10.0),
            vec2(content_width, DISPLAY_HEIGHT),
        );
        self.draw_display(ui, display, pal);

        // Клавиатура.
        let keypad_top = display.bottom() + 14.0;
        self.draw_keypad(ui, pal, content, keypad_top);
    }

    fn draw_display(&self, ui: &egui::Ui, rect: Rect, pal: &Palette) {
        let painter = ui.painter();
        let radius = CornerRadius::same(22);

        painter.rect_filled(rect, radius, pal.display_bg);
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, pal.display_border),
            StrokeKind::Inside,
        );

        let inner = rect.shrink2(vec2(18.0, 14.0));
        let history_rect = Rect::from_min_size(inner.min, vec2(inner.width(), 20.0));
        let hint_rect = Rect::from_min_size(
            pos2(inner.left(), inner.max.y - 24.0),
            vec2(inner.width(), 24.0),
        );
        let main_rect = Rect::from_min_max(
            pos2(inner.left(), history_rect.bottom()),
            pos2(inner.right(), hint_rect.top()),
        );

        if let Some(history) = &self.history {
            draw_fitted_text(painter, history_rect, history, 15.0, 11.0, pal.muted);
        }

        let main_text = self.main_text();
        let main_color = if self.input.is_empty() {
            pal.muted
        } else {
            pal.text
        };
        draw_fitted_text(painter, main_rect, &main_text, 42.0, 15.0, main_color);

        if let Some((text, is_error)) = self.hint() {
            let (color, max_size) = if is_error {
                (pal.error, 15.0)
            } else {
                (pal.preview, 18.0)
            };
            draw_fitted_text(painter, hint_rect, &text, max_size, 11.0, color);
        }
    }

    fn draw_keypad(&mut self, ui: &mut egui::Ui, pal: &Palette, content: Rect, top: f32) {
        let width = content.width();
        let button_width = (width - 3.0 * GRID_GAP) / 4.0;
        let available_height = (content.bottom() - top).max(0.0);
        let button_height = ((available_height - 5.0 * GRID_GAP) / 6.0).clamp(44.0, 72.0);
        let font_scale = (button_height / 58.0).clamp(0.85, 1.15);

        for spec in &KEYS {
            let x = content.left() + f32::from(spec.col) * (button_width + GRID_GAP);
            let y = top + f32::from(spec.row) * (button_height + GRID_GAP);
            let w = button_width * f32::from(spec.span)
                + GRID_GAP * f32::from(spec.span.saturating_sub(1));
            let rect = Rect::from_min_size(pos2(x, y), vec2(w, button_height));

            let id = ui.scope_id().with(("calc_key", spec.label));
            let response = ui.interact(rect, id, Sense::click());
            let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
            let response = if let Some(tip) = spec.tooltip {
                response.on_hover_text(tip)
            } else {
                response
            };
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Button,
                    true,
                    spec.tooltip.unwrap_or(spec.label),
                )
            });

            let hovered = response.hovered();
            let pressed = response.is_pointer_button_down_on();
            let click = response.clicked();
            let hover_t = ui.ctx().animate_bool_with_time(
                response.id.with("hover"),
                hovered && !pressed,
                0.06,
            );

            let colors = pal.for_kind(spec.kind);
            let bg = if pressed {
                colors.active
            } else {
                mix_color(colors.bg, colors.hover, hover_t)
            };
            let radius = CornerRadius::same((button_height * 0.28).round().clamp(12.0, 20.0) as u8);

            let painter = ui.painter();
            painter.rect_filled(rect, radius, bg);
            if !pal.dark && spec.kind == ButtonKind::Digit {
                painter.rect_stroke(
                    rect,
                    radius,
                    Stroke::new(1.0, pal.digit_border),
                    StrokeKind::Inside,
                );
            }

            let font_size = button_font_size(spec.label) * font_scale;
            let text_offset = if pressed { 1.0 } else { 0.0 };
            if spec.action == Action::Backspace {
                draw_backspace_icon(
                    painter,
                    rect.center() + vec2(0.0, text_offset),
                    font_scale,
                    colors.text,
                );
            } else {
                painter.text(
                    rect.center() + vec2(0.0, text_offset),
                    Align2::CENTER_CENTER,
                    spec.label,
                    FontId::proportional(font_size),
                    colors.text,
                );
            }

            if click {
                self.apply(spec.action);
            }
        }
    }
}

impl eframe::App for CalculatorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.handle_keyboard(ui);

        let palette = Palette::for_dark(ui.visuals().dark_mode);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(palette.bg)
                    .inner_margin(egui::Margin::same(PADDING)),
            )
            .show(ui, |ui| {
                self.draw_ui(ui, &palette);
            });
    }
}

// ---------------------------------------------------------------------------
// Вспомогательные функции
// ---------------------------------------------------------------------------

fn binary_op(c: char) -> bool {
    matches!(c, '+' | '−' | '-' | '×' | '*' | '÷' | '/')
}

/// Индекс последнего числового литерала (включая экспоненциальную запись).
fn trailing_number_bounds(chars: &[char]) -> Option<(usize, usize)> {
    let end = chars.len();
    let mut i = end;

    while i > 0 && (chars[i - 1].is_ascii_digit() || chars[i - 1] == '.') {
        i -= 1;
    }
    if i == end {
        return None;
    }

    // Экспоненциальная запись: мантисса, `e`/`E`, необязательный знак, цифры.
    let mut exp_prefix_start = i;
    if exp_prefix_start > 0 && matches!(chars[exp_prefix_start - 1], '+' | '-' | '−') {
        exp_prefix_start -= 1;
    }
    if exp_prefix_start > 0 && matches!(chars[exp_prefix_start - 1], 'e' | 'E') {
        let e_pos = exp_prefix_start - 1;
        let mut k = e_pos;
        while k > 0 && (chars[k - 1].is_ascii_digit() || chars[k - 1] == '.') {
            k -= 1;
        }
        if k < e_pos {
            i = k;
        }
    }

    Some((i, end))
}

/// Заканчивается ли выражение унарным минусом, после которого ещё нет числа.
fn ends_with_pending_unary_minus(chars: &[char]) -> bool {
    let Some(&last) = chars.last() else {
        return false;
    };
    if !matches!(last, '−' | '-') {
        return false;
    }
    match chars.len().checked_sub(2).and_then(|idx| chars.get(idx)) {
        None => true,
        Some(&prev) => binary_op(prev) || prev == '(',
    }
}

/// Является ли знак `−` в позиции `idx` унарным (а не вычитанием).
fn sign_is_unary(chars: &[char], idx: usize) -> bool {
    match idx.checked_sub(1).and_then(|i| chars.get(i)) {
        None => true,
        Some(&prev) => binary_op(prev) || prev == '(',
    }
}

fn button_font_size(label: &str) -> f32 {
    match label {
        "." => 29.0,
        "C" | "(" | ")" | "±" | "%" | "x²" => 21.0,
        "÷" | "×" | "−" | "+" => 27.0,
        "=" => 28.0,
        _ => 25.0,
    }
}

/// Рисует значок «стереть» (стрелка влево с крестиком) векторно,
/// чтобы он не зависел от того, есть ли подходящий символ в шрифте.
fn draw_backspace_icon(painter: &Painter, center: egui::Pos2, scale: f32, color: Color32) {
    let s = scale;
    let stroke = Stroke::new((1.9 * s).max(1.5), color);

    let outline = vec![
        pos2(center.x - 10.5 * s, center.y),
        pos2(center.x - 4.8 * s, center.y - 6.5 * s),
        pos2(center.x + 10.2 * s, center.y - 6.5 * s),
        pos2(center.x + 10.2 * s, center.y + 6.5 * s),
        pos2(center.x - 4.8 * s, center.y + 6.5 * s),
        pos2(center.x - 10.5 * s, center.y),
    ];
    painter.line(outline, stroke);

    let cross_center_x = center.x + 2.6 * s;
    let d = 2.7 * s;
    painter.line_segment(
        [
            pos2(cross_center_x - d, center.y - d),
            pos2(cross_center_x + d, center.y + d),
        ],
        stroke,
    );
    painter.line_segment(
        [
            pos2(cross_center_x - d, center.y + d),
            pos2(cross_center_x + d, center.y - d),
        ],
        stroke,
    );
}

/// Рисует одну строку текста, выровненную по правому краю и уменьшенную,
/// если она не помещается в `rect`.
fn draw_fitted_text(
    painter: &Painter,
    rect: Rect,
    text: &str,
    max_size: f32,
    min_size: f32,
    color: Color32,
) {
    if text.is_empty() || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }

    let mut size = max_size;
    loop {
        let galley = painter.layout_no_wrap(text.to_owned(), FontId::proportional(size), color);
        let fits = galley.size().x <= rect.width();
        if fits || size <= min_size {
            let clipped = painter.with_clip_rect(rect);
            let pos = pos2(
                rect.right() - galley.size().x,
                rect.center().y - galley.size().y * 0.5,
            );
            clipped.galley(pos, galley, color);
            return;
        }
        size = (size - 1.0).max(min_size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_text(app: &mut CalculatorApp, text: &str) {
        for ch in text.chars() {
            app.input_char(ch);
        }
    }

    fn press(app: &mut CalculatorApp, action: Action) {
        app.apply(action);
    }

    #[test]
    fn basic_calculation() {
        let mut app = CalculatorApp::default();
        type_text(&mut app, "12+3*4");
        assert_eq!(app.input, "12+3×4");
        assert_eq!(app.hint(), Some(("= 24".to_owned(), false)));

        press(&mut app, Action::Equals);
        assert_eq!(app.input, "24");
        assert_eq!(app.history.as_deref(), Some("12 + 3 × 4 ="));
        assert!(app.result_mode);
        assert_eq!(app.error, None);
        assert_eq!(app.hint(), None);
    }

    #[test]
    fn result_continues_with_operator_and_resets_on_digit() {
        let mut app = CalculatorApp::default();
        type_text(&mut app, "2+3=");
        assert_eq!(app.input, "5");

        press(&mut app, Action::Add);
        assert_eq!(app.input, "5+");
        assert!(!app.result_mode);
        assert_eq!(app.history, None);

        type_text(&mut app, "4=");
        assert_eq!(app.input, "9");

        press(&mut app, Action::Digit(7));
        assert_eq!(app.input, "7");
        assert_eq!(app.history, None);
    }

    #[test]
    fn decimal_point_and_leading_zero_rules() {
        let mut app = CalculatorApp::default();
        type_text(&mut app, "00.5..+0");
        assert_eq!(app.input, "0.5+0");

        type_text(&mut app, "0");
        assert_eq!(app.input, "0.5+0");

        type_text(&mut app, "7=");
        assert_eq!(app.input, "7.5");

        press(&mut app, Action::Decimal);
        assert_eq!(app.input, "0.");
        type_text(&mut app, ",");
        assert_eq!(app.input, "0.");
        type_text(&mut app, "25");
        assert_eq!(app.input, "0.25");
    }

    #[test]
    fn operators_replace_each_other_and_support_unary_minus() {
        let mut app = CalculatorApp::default();
        type_text(&mut app, "5+×");
        assert_eq!(app.input, "5×");

        type_text(&mut app, "−");
        assert_eq!(app.input, "5×−");
        type_text(&mut app, "2=");
        assert_eq!(app.input, "−10");

        app.clear();
        type_text(&mut app, "5×−+");
        assert_eq!(app.input, "5+");
        type_text(&mut app, "3=");
        assert_eq!(app.input, "8");

        app.clear();
        type_text(&mut app, "−×");
        assert_eq!(app.input, "");
    }

    #[test]
    fn parentheses_are_validated_while_typing() {
        let mut app = CalculatorApp::default();
        type_text(&mut app, "12)");
        assert_eq!(app.input, "12");

        app.clear();
        type_text(&mut app, "(");
        type_text(&mut app, "2+3)");
        assert_eq!(app.input, "(2+3)");
        type_text(&mut app, ")");
        assert_eq!(app.input, "(2+3)");
        type_text(&mut app, "=");
        assert_eq!(app.input, "5");

        app.clear();
        type_text(&mut app, "2×(");
        assert_eq!(app.input, "2×(");
        type_text(&mut app, "−3)=");
        assert_eq!(app.input, "−6");
    }

    #[test]
    fn percent_and_square() {
        let mut app = CalculatorApp::default();
        type_text(&mut app, "200*10%");
        assert_eq!(app.input, "200×10%");
        press(&mut app, Action::Equals);
        assert_eq!(app.input, "20");

        app.clear();
        type_text(&mut app, "(2+3)");
        press(&mut app, Action::Square);
        assert_eq!(app.input, "(2+3)²");
        press(&mut app, Action::Equals);
        assert_eq!(app.input, "25");
        assert_eq!(app.history.as_deref(), Some("(2 + 3)² ="));

        press(&mut app, Action::Square);
        assert_eq!(app.input, "625");
        assert_eq!(app.history.as_deref(), Some("25² ="));

        app.clear();
        type_text(&mut app, "2−5=");
        assert_eq!(app.input, "−3");
        press(&mut app, Action::Square);
        assert_eq!(app.input, "9");
        assert_eq!(app.history.as_deref(), Some("(−3)² ="));

        press(&mut app, Action::Percent);
        assert_eq!(app.input, "0.09");
    }

    #[test]
    fn toggle_sign_edits_numbers_and_results() {
        let mut app = CalculatorApp::default();
        type_text(&mut app, "12+3");
        press(&mut app, Action::Negate);
        assert_eq!(app.input, "12−3");
        press(&mut app, Action::Negate);
        assert_eq!(app.input, "12+3");

        app.clear();
        type_text(&mut app, "12*3");
        press(&mut app, Action::Negate);
        assert_eq!(app.input, "12×−3");
        press(&mut app, Action::Negate);
        assert_eq!(app.input, "12×3");

        app.clear();
        type_text(&mut app, "−5×");
        press(&mut app, Action::Negate);
        assert_eq!(app.input, "−5×−");
        press(&mut app, Action::Negate);
        assert_eq!(app.input, "−5×");

        app.clear();
        type_text(&mut app, "5=");
        press(&mut app, Action::Negate);
        assert_eq!(app.input, "−5");
        assert!(app.result_mode);
        assert_eq!(app.history.as_deref(), Some("−(5) ="));
        press(&mut app, Action::Negate);
        assert_eq!(app.input, "5");

        // Повторное `=` после результата ничего не меняет.
        type_text(&mut app, "=");
        assert_eq!(app.input, "5");
        press(&mut app, Action::Negate);
        assert_eq!(app.input, "−5");

        // Ноль при смене знака остаётся нулём.
        app.clear();
        type_text(&mut app, "0=");
        press(&mut app, Action::Negate);
        assert_eq!(app.input, "0");
    }

    #[test]
    fn backspace_and_clear() {
        let mut app = CalculatorApp::default();
        type_text(&mut app, "12+3");
        press(&mut app, Action::Backspace);
        assert_eq!(app.input, "12+");

        press(&mut app, Action::Equals);
        assert_eq!(app.error, Some(CalcError::Incomplete));

        type_text(&mut app, "4");
        assert_eq!(app.input, "12+4");
        assert_eq!(app.error, None);
        press(&mut app, Action::Equals);
        assert_eq!(app.input, "16");

        press(&mut app, Action::Backspace);
        assert_eq!(app.input, "1");
        assert!(!app.result_mode);
        assert_eq!(app.history, None);

        press(&mut app, Action::Clear);
        assert_eq!(app.input, "");
        assert_eq!(app.hint(), None);
    }

    #[test]
    fn division_by_zero_is_shown_live_and_on_equals() {
        let mut app = CalculatorApp::default();
        type_text(&mut app, "8/0");
        assert_eq!(app.hint(), Some(("Деление на ноль".to_owned(), true)));

        press(&mut app, Action::Equals);
        assert_eq!(app.error, Some(CalcError::DivisionByZero));
        assert_eq!(app.input, "8÷0");
        assert!(!app.result_mode);

        type_text(&mut app, "2");
        assert_eq!(app.input, "8÷2");
        assert_eq!(app.error, None);
        assert_eq!(app.hint(), Some(("= 4".to_owned(), false)));

        press(&mut app, Action::Equals);
        assert_eq!(app.input, "4");
    }

    #[test]
    fn empty_equals_shows_error() {
        let mut app = CalculatorApp::default();
        press(&mut app, Action::Equals);
        assert_eq!(app.error, Some(CalcError::Empty));
        assert_eq!(app.hint(), Some(("Введите выражение".to_owned(), true)));

        type_text(&mut app, "7");
        assert_eq!(app.error, None);
        assert_eq!(app.input, "7");
    }

    #[test]
    fn input_length_is_limited() {
        let mut app = CalculatorApp::default();
        for _ in 0..100 {
            app.input_char('9');
        }
        assert_eq!(app.char_count(), MAX_INPUT_LEN);
    }

    #[test]
    fn scientific_result_can_be_edited() {
        let mut app = CalculatorApp::default();
        type_text(&mut app, "1/10000000000*2=");
        assert_eq!(app.input, "2e−10");
        assert_eq!(app.main_text(), "2e−10");

        // Удаляем последний разряд экспоненты: 2e−10 → 2e−1 → 0.2.
        press(&mut app, Action::Backspace);
        assert_eq!(app.input, "2e−1");
        press(&mut app, Action::Equals);
        assert_eq!(app.input, "0.2");
    }
}
