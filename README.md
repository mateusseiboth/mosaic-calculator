# mosaic-calculator

The Calculator app of **Mosaic**, a Linux phone shell with the look of Windows Phone 8.1 / 10 Mobile: the standard calculator in portrait, with the big right-aligned display and the square-cornered keypad.

Screenshots: `cargo run -- --screenshots=docs/screenshots` types a sum, shows the result and the divide-by-zero message (none are committed yet).

| Resultado | Digitando | Erro |
|---|---|---|
| ![Resultado](docs/screenshots/result.png) | ![Digitando](docs/screenshots/typing.png) | ![Erro](docs/screenshots/error.png) |

(Screenshots use demo data: `MOSAIC_CALCULATOR_DEMO=1 cargo run -- --screenshots=docs/screenshots`.)

## What works

- Display at the top, right-aligned, in the light font; it shrinks when the number gets long. Above it, in small type, the operation in progress ("12 + 3 ×") and an "M" while the memory holds a value.
- Keypad: MC MR M+ M− on a lower first row (MC and MR dimmed while the memory is empty), then C ⌫ % ÷, the digits with × − +, and ± 0 , =. Digits in dark grey, operators and functions in a slightly different grey, "=" in the accent colour; a key lightens while pressed.
- Numbers in pt-BR: "." between thousands, "," before decimals ("1.234.567,891").
- A hardware keyboard works too: digits, `+ - * / % , .`, Enter, Backspace and Delete (C).

## How it calculates

The engine is in Rust (`src/engine.rs`, with unit tests) and follows the Windows Phone standard calculator:

- **Immediate execution, no precedence**: `2 + 3 × 4 =` gives 20.
- Pressing another operator right after one replaces it (`5 + − 3 =` gives 2).
- `=` again repeats the last operation (`2 + 3 = =` gives 8); `5 + =` gives 10.
- `%` as in Windows: after `+` or `−` it is a percentage of the first number (`200 + 10 % =` gives 220), otherwise the number divided by 100 (`50 × 10 % =` gives 5).
- `±` changes the sign of what is on the display; `⌫` erases the last digit typed (not a result); `C` clears everything except the memory.
- Up to 15 digits can be typed. Results are rounded to 15 significant digits (so 0,1 + 0,2 shows 0,3) and switch to scientific notation from 10^15 up or below 10^-10 ("9,99999999999999e+17").
- Errors: "Não é possível dividir por zero", "Resultado indefinido" (0 ÷ 0) and "Estouro". While one is shown only C, a digit or the comma do anything.

QML talks to it through the `Calculator` element: `display`, `expression`, `hasMemory`, and `press(key)` with `"0"`…`"9"`, `","`, `"+"`, `"−"`, `"×"`, `"÷"`, `"="`, `"C"`, `"back"`, `"neg"`, `"%"`, `"MC"`, `"MR"`, `"M+"`, `"M−"` (ASCII `- * / M-` also work).

## Scientific mode (not done yet)

On Windows Phone, turning the phone to landscape added a scientific panel to the left of the standard keypad. In Mosaic that would be:

- A second key grid shown in landscape (`Window.width > Window.height`): sin, cos, tan and their inverses, ln, log, eˣ, 10ˣ, x², xʸ, √, ʸ√x, 1/x, n!, π, e, ( ), and a deg / rad switch.
- One-number functions (sin, √, x², 1/x, n!…) apply at once to the display value, like `±` and `%` do now, so they fit the current engine as new `Key` variants.
- The scientific calculator respects precedence and parentheses, unlike the standard one, so it needs a second engine: keep a token list and evaluate with the shunting-yard algorithm when `=` is pressed, showing partial results the way Windows does when a higher-precedence operator closes.
- New errors for domain problems ("Entrada inválida" for √ of a negative number or ln 0).

Part of Mosaic — see [mosaic-shell](https://github.com/mateusseiboth/mosaic-shell), [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls), [mosaic-settings](https://github.com/mateusseiboth/mosaic-settings) and [mosaic-greeter](https://github.com/mateusseiboth/mosaic-greeter).

## Building

Needs Rust, Qt 6 (Base, Declarative) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls) next to this repository:

```sh
git clone https://github.com/mateusseiboth/mosaic-controls
git clone https://github.com/mateusseiboth/mosaic-calculator
cd mosaic-calculator
cargo test    # the engine and the number formatting
cargo run
```

Install `target/release/mosaic-calculator` in `PATH` and `dist/org.mosaic.Calculator.desktop` in `/usr/share/applications`.

## Not affiliated with Microsoft

Independent project inspired by the Windows Phone design; not affiliated with or endorsed by Microsoft. Windows Phone is a trademark of Microsoft Corporation.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
