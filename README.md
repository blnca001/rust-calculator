# Калькулятор на Rust

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.95%2B-orange.svg?logo=rust)](https://www.rust-lang.org)
[![egui](https://img.shields.io/badge/egui-0.38-1f6feb.svg)](https://github.com/emilk/egui)

Настольный графический калькулятор на Rust и [`egui`](https://github.com/emilk/egui) (`eframe`):
выражения со скобками, приоритет операций, проценты, возведение в квадрат, предпросмотр
результата и аккуратный интерфейс, который следует системной теме.

| Тёмная тема: ввод и предпросмотр | Светлая тема: результат |
| :---: | :---: |
| ![Тёмная тема](docs/screenshot-dark.png) | ![Светлая тема](docs/screenshot-light.png) |

## Возможности

- **Выражения, а не просто два числа:** `+`, `−`, `×`, `÷`, скобки любой вложенности и унарный минус.
- **Приоритет операций:** `2 + 3 × 4 = 14`, а не `20`.
- **Постфиксные операции:** `%` делит число на 100 (`50% = 0.5`), `x²` возводит его в квадрат.
- **Предпросмотр результата:** ответ обновляется прямо во время ввода, а `=` закрепляет его.
- **Цепочки вычислений:** после `=` можно продолжить считать от результата (`× 2`, `+ 10`),
  а ввод новой цифры начинает новое выражение.
- **Удобные числа:** десятичная точка, смена знака `±`, экспоненциальная запись для очень
  больших и очень маленьких результатов.
- **Понятные ошибки на русском:** деление на ноль, незавершённое выражение, лишние или
  недостающие скобки, переполнение.
- **Мышь и клавиатура:** кнопки с плавной анимацией наведения, подсказки и горячие клавиши.
- **Тёмная и светлая темы:** интерфейс подстраивается под системную тему.
- **Адаптивное окно:** сетка кнопок и текст масштабируются под размер окна.

## Установка и запуск

### Готовый бинарник (Linux x86_64)

Скачайте архив `calculator-linux-x86_64.tar.gz` со [страницы релизов](https://github.com/blnca001/rust-calculator/releases/latest),
распакуйте и запустите:

```bash
tar -xzf calculator-linux-x86_64.tar.gz
./calculator
```

### Из исходников

Понадобятся стабильный Rust **1.95+** (edition 2024) и библиотеки X11/Wayland и OpenGL.
На Debian/Ubuntu:

```bash
sudo apt install build-essential libx11-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev
```

Затем:

```bash
git clone https://github.com/blnca001/rust-calculator.git
cd rust-calculator
cargo run --release
```

Можно установить как обычную команду:

```bash
cargo install --path .
calculator
```

## Управление

| Действие | Мышь | Клавиатура |
| --- | --- | --- |
| Ввод цифр | кнопки `0`–`9` | `0`–`9` |
| Десятичная точка | `.` | `.` или `,` |
| Операции | `+` `−` `×` `÷` | `+` `-` `*` `/` |
| Скобки | `(` и `)` | `(` и `)` |
| Процент / квадрат | `%` / `x²` | `%` |
| Сменить знак | `±` | — |
| Вычислить | `=` | `Enter` или `=` |
| Удалить символ | кнопка со стрелкой и крестиком | `Backspace` |
| Очистить | `C` | `Esc` или `Delete` |

## Как это устроено

- `src/calc.rs` — парсер выражений (рекурсивный спуск), вычисление, форматирование чисел
  и модульные тесты. Не зависит от GUI.
- `src/app.rs` — состояние калькулятора, правила ввода, обработка мыши и клавиатуры,
  палитры тем и отрисовка интерфейса.
- `src/main.rs` — параметры окна и запуск приложения через `eframe`.
- `docs/` — скриншоты для README.

Грамматика выражений:

```text
expr    := term (('+' | '−') term)*
term    := unary (('×' | '÷') unary)*
unary   := ('+' | '−') unary | postfix
postfix := primary ('%' | '²')*
primary := NUMBER | '(' expr ')'
```

## Проверка

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

В проекте 21 модульный тест: вычисления и форматирование (`src/calc.rs`), а также логика
ввода, скобок, ошибок и цепочек вычислений (`src/app.rs`).

## English

A desktop calculator built with Rust and [`egui`](https://github.com/emilk/egui)/`eframe`.
It supports arithmetic expressions with parentheses and operator precedence, percent and
squaring, live result preview, chained calculations, Russian-language error messages and
light/dark themes. Build and run with `cargo run --release` (Rust 1.95+).

## Лицензия

[MIT](LICENSE) © 2026 blnca001
