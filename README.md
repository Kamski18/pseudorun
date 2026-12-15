# PseudoRun

A small, fast desktop app for writing and running Flowgorithm-style pseudocode — no flowcharts, just code.

Built in Rust with an immediate-mode UI, so it starts instantly and stays responsive.

## Features

- **Runs pseudocode directly** — START/END, DECLARE, SET, PROMPT/READ, DISPLAY, IF/ELSE IF/ELSE/ENDIF, WHILE/ENDWHILE, FOR/ENDFOR (including C-style `FOR (i = 1; i <= n; i++)` and `FOR i = 1 TO n, Step 1`), and assignment.
- **Step or run** — execute one line at a time (F10) or straight through (F5), with the active line highlighted. After a run, a progress bar under the editor lets you drag back through every step you have taken.
- **Export** — save the program as pseudocode or as a PDF that keeps the editor's font and syntax colours.
- **Console with input** — prompts pause the program and accept typed values; the console can be shrunk to a single line.
- **Editor that helps** — Tab indentation, autocomplete for every keyword and variable, type hints, and automatic closing lines (End, EndIf, EndWhile, Next).
- **Clear errors** — the failing line gets a wavy underline, its message beside it, and a plain-language fix hint in the inspector.
- **Readable by design** — Paper and Graphite themes, four accents, adjustable font size, and an importable code font.

## Install

Download `PseudoRun-Setup.exe` from the [latest release](https://github.com/Kamski18/pseudorun/releases/latest) and run it. No administrator rights are needed.

It installs per user to `%LOCALAPPDATA%\Programs\PseudoRun`, adds a Start Menu shortcut, and appears in *Apps & features* for removal.

Requirements: 64-bit Windows 10 or 11. The installer is not code-signed, so SmartScreen may ask you to confirm the first run.

## Quick start

1. Open the app and pick an example from **Examples**, or type a program.
2. Press **F5** to run, or **F10** to step one line.
3. When the console asks for input, type a value and press Enter.

```text
START
DECLARE price, quantity, total
SET price = 59.00
PROMPT "How many? "
READ quantity
total = price * quantity
DISPLAY "Total: RM", total
END
```

## Language reference

The syntax follows the CSC121 pseudocode format. Keywords ignore case, so `FOR`, `For` and `for` are the same.

| Purpose | Syntax |
| --- | --- |
| Block | `START ... END`, `IF ... ELSE IF ... ELSE ... ENDIF`, `WHILE ... ENDWHILE`, `FOR ... ENDFOR` |
| Declare | `DECLARE name, total` or `Integer count = 0` |
| Assign | `SET total = price * quantity`, `total = price * quantity`, or `count++` |
| Display | `DISPLAY "Total: RM", total`, `DISPLAY "Done", newline` |
| Input | `PROMPT "Your name? "`, then `READ name` |
| Counted loop | `FOR i = 1 TO 10, Step 1` ... `ENDFOR` |
| Counted loop (C style) | `FOR (i = 1; i <= 10; i++)` ... `ENDFOR` |
| Condition | `IF (total >= 100) AND ok`, `WHILE (attempts < 3) && (password != "admin123")` |

Text can use `"double"` or `'single'` quotes. `+` (or `&`) joins text, so `"Day " + days` works. `newline` can be listed in a `DISPLAY` line. Use `AND`, `OR`, `NOT` or `&&`, `||`, `!`. `//` starts a comment. Variable names ignore case.

## Keyboard

| Key | Action |
| --- | --- |
| F5 / Ctrl+Enter | Run |
| F10 | Step one line |
| Ctrl+Space | Autocomplete |
| Ctrl+P | Export as PDF or pseudocode |
| Tab / Shift+Tab | Indent / outdent, or move through autocomplete when it is open |
| Ctrl+S / Ctrl+Shift+S | Save / Save as |
| Ctrl+O / Ctrl+N | Open / New |
| Ctrl+Z | Undo |

## Build from source

Requires Rust 1.85 or newer.

```sh
cargo run --release          # build and launch
cargo test                   # run the test suite
```

To produce the installer:

```powershell
powershell -ExecutionPolicy Bypass -File installer\build-setup.ps1
```

The result is `dist\PseudoRun-Setup.exe`. The script uses IExpress, which is part of Windows, so no extra tooling is required.

## Project layout

```
src/
  main.rs      window setup
  app.rs       state, layout, run controls, examples
  chrome.rs    toolbar icons and the shared controls
  editor.rs    editor, syntax colours, autocomplete, diagnostics, caret
  prog.rs      parser and error messages
  expr.rs      expressions and evaluation
  interp.rs    execution machine
  console.rs   console and input
  panel.rs     inspector
  theme.rs     colours and fonts
installer/     installer and build script
assets/icon-32.rgba  title bar and taskbar icon, rendered from dist/icon.ico
assets/fonts/  IBM Plex (SIL Open Font License, see assets/fonts/OFL-Plex.txt)
```
