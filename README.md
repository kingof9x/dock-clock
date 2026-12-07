# Dock Clock

A large clock for the [PowerToys Command Palette](https://learn.microsoft.com/windows/powertoys/command-palette/overview) Dock.

The Dock shows every item with a small fixed-size label. Dock Clock draws the time at the Dock's
full height instead, with the date to its right, and can show up to three clocks in different
time zones.

- Each clock shows the time with its time zone name underneath.
- The date is shown once, to the right of the first clock.
- Click a clock to open Notification Center, the same as the stock Dock clock.
- Right-click a clock to copy the time or the date.
- It redraws once a minute and otherwise sleeps, so it uses about 2 MB of memory and no CPU.

## How it works

Dock Clock is a Command Palette extension. Command Palette starts it and stops it, and it appears
in Command Palette's list of installed extensions. Because the Dock doesn't let extensions choose
their text size, the clocks are drawn in small see-through windows that sit on top of the Dock.

Keep the part of the Dock under the clocks empty, or move the clocks in the settings. A clock
covers whatever is beneath it.

The Dock must be along the top or bottom of the screen. The clocks hide when the Dock is on the
left or right edge, when the Dock is hidden, and when Command Palette isn't running.

## Settings

Open Command Palette, type **Dock Clock settings** and press Enter. You can also get there from
Command Palette's Settings, under Extensions, Dock Clock. Press **Save** and the clocks update
straight away.

| Setting | What it does |
| --- | --- |
| Time format | 12-hour, 24-hour, follow Windows, or your own |
| Date format | Spelled out, month/day/year, day/month/year, year-month-day, none, or your own |
| Sizes | Height of the time, the name and the date, as a percentage of the Dock's height |
| Font, weight, color | How the text looks. The color follows the Windows theme unless you set one |
| Clock 2 and 3 | Turn on, then type a city or time zone such as `Hawaii`, `Eastern` or `Europe/London` |
| Name shown | The text under a clock. Leave empty to use the time zone you typed |
| Position and nudge | Left, center or right of the Dock, moved by a number of pixels |

Settings are kept in `%USERPROFILE%\.dock-clock\config.toml`. If something goes wrong, a log is
written next to it.

## Building

You need [Rust](https://rustup.rs) and the Windows SDK.

```powershell
./pack.ps1 -SelfSign -Install
```

This builds the extension, signs it with a test certificate and installs it. The first run asks
for administrator approval once, to trust the test certificate. Then restart Command Palette.

Run the tests with `cargo test`.

`src/cmdpal.rs` is generated from Command Palette's interface description. To regenerate it, run
`cargo run -- <path to Microsoft.CommandPalette.Extensions.winmd>` in `tools/bindgen`.
