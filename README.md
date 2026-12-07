# dock-clock

A large clock for the [PowerToys Command Palette](https://learn.microsoft.com/windows/powertoys/command-palette/overview) Dock.

The Dock shows every item with a small fixed-size label. Dock Clock is a tiny separate program that
sits on top of the Dock and draws the time at the Dock's full height, with the date to its right.
You can add more clocks for other time zones.

- Click a clock to open Notification Center, the same as the stock Dock clock.
- Right-click a clock for **Open settings**, **Start with Windows** and **Exit**.
- It redraws once a minute and otherwise sleeps, so it uses almost no memory or CPU.

## Using it

1. Run `dock-clock.exe` while the Command Palette Dock is showing.
2. Keep the part of the Dock under the clock empty, or move the clock (see below). The clock
   covers whatever is beneath it.
3. Right-click the clock and choose **Start with Windows** if you want it every time.

The Dock must be along the top or bottom of the screen. The clock hides when the Dock is on the
left or right edge, when the Dock is hidden, and when Command Palette isn't running.

## Settings

Right-click a clock and choose **Open settings**. The file opens in Notepad; save it and the
clocks update straight away. It lives at `%USERPROFILE%\.dock-clock\config.toml` and explains each
setting. The main ones:

| Setting | What it does |
| --- | --- |
| `time_format` | `"h:mm tt"` for 3:42 PM, `"HH:mm"` for 15:42, or `""` to follow Windows |
| `date_format` | `"dddd, MMMM d"`, `"M/d/yyyy"`, `"d/M/yyyy"`, and so on, or `""` to hide the date |
| `time_size`, `date_size` | Digit height as a percentage of the Dock's height |
| `position` | `"left"`, `"center"` or `"right"` |
| `offset` | Pixels to nudge a clock right (negative moves it left) |
| `timezone` | A name such as `"Europe/London"` or `"Tokyo Standard Time"` |
| `label` | Text shown before the date, such as a city |
| `color` | `"auto"`, `"white"`, `"black"` or `"#RRGGBB"` |

Each `[[clock]]` section in the file is one clock. Clocks that share a position sit side by side.

```toml
[[clock]]
position = "right"

[[clock]]
timezone = "Europe/London"
label = "London"
date_format = "ddd"
```

If a setting can't be understood, the clock keeps working with the default and the right-click
menu shows what is wrong.

## Building

```powershell
cargo build --release
```

The program is `target\release\dock-clock.exe`. Run the tests with `cargo test`.
