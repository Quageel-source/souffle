<h1 align="center">Souffle Browser</h1>

<p align="center"><i>Souffle is French for a breath of air, a breeze: something light, to sail the waves of the internet.</i></p>

<p align="center">A light web browser for Windows with an interface inspired by the wind,<br>a built-in firewall and an encrypted password vault.</p>

<p align="center"><a href="https://github.com/Quageel-source/souffle/releases/latest/download/Installer-Souffle.exe"><b>Download for Windows</b></a> &nbsp;|&nbsp; <a href="https://github.com/Quageel-source/souffle/releases">All versions</a> &nbsp;|&nbsp; <a href="#what-it-does">Features</a> &nbsp;|&nbsp; <a href="#limits">Limits</a></p>

<p align="center"><img src="docs/demo.gif" width="900" alt="The interface folds into thin edges and comes back at a touch, then takes five layouts in turn: Modern, Dock, Unusual, Wave and Rosette; everything fits again when the window shrinks"><br><sub>Map © <a href="https://www.openstreetmap.org/copyright">OpenStreetMap contributors</a></sub></p>

Souffle is not a new engine. Web pages are shown by WebView2, the Chromium engine already present in Windows; everything around them (tabs, menus, settings, firewall, vault) is drawn and run by a single Rust program of under 3 MB. With no web page open, the engine is stopped and only the interface remains in memory.

Souffle is co-developed with AI: its author decides what it does, tests it and steers the design, and much of the code is written with Claude, Anthropic's AI assistant.

## Why Souffle

Edge has good features. To my taste, it also carries too much telemetry and too many side services, and they add to the memory it uses. I wanted a browser with a structure of its own, as light as possible, without giving up performance or design.

So Souffle keeps the engine, which is fast and compatible, and replaces everything around it. It has no account, no news feed, no shopping assistant and no statistics. Pages you leave are frozen, then unloaded. On my PC, with 163 pages in the list and 162 of them unloaded, it uses 17 MB.

The engine itself is still Microsoft's: what it sends follows your Windows privacy settings, not Souffle's.

## Install

Download `Installer-Souffle.exe` from the [releases](../../releases) and run it. No administrator rights are needed.

It works on Windows 10 and 11. The same installer holds the x64 and ARM64 versions and picks the one made for your PC, for updates too. The ARM64 version is new and has not been tested on a real ARM PC yet: if it does not start, the x64 version is installed in its place.

The file is not signed, so Windows may show a warning the first time you start it.

## What it does

- **Tab groups**: pages opened from the same page stay together. A folded group becomes a tile with its first icons and a counter; one click unfolds it. Give it a name and a color, or put all its pages to sleep at once. Drop a page on a group to add it, or group everything by site.
- **Spaces**: personal, work, games… each with its own pages, groups, colors and background. Switch with one click or Ctrl+Alt+→. Spaces share the same cookies and history: they tidy, they do not isolate.
- **One line of tabs, where you want it**: left, right, top or bottom. It glides under the wheel, fades at both ends, keeps pinned pages in place and always brings the visible page back into view. At the top or bottom, several lines remain possible.
- **Tabs as small as you like**: comfortable, compact or tiny; every title, only the page on screen, or icons alone; narrow or wide titles. It works on all four sides, and the bar gets thinner with them.
- **Ribbon and Column**: bare icons shoulder to shoulder on one soft band, along the top or down the side. Titles stay as long as they can be read, groups become labels, and the column widens by itself so that more than a hundred pages stay in sight.
- **Made for hundreds of tabs** (each part optional, off by default): an overview of every page to sort, tick, close, group or move; one click to close duplicates; and pages not seen for 7, 30 or 90 days set aside in a list, never lost.
- **Your tabs survive**: safety copies at each start and every two hours, encrypted with your Windows account; a damaged session is rebuilt from the latest one.
- **An address bar you can trust**: it always names the document on screen, never the one a page pretends to open. Invalid certificates are refused, with no way through.
- **Signed updates**: each version carries a signature made with a key that never leaves its author's PC. Souffle refuses any update without it, even one published from a stolen GitHub account. The public key is in `src/signing-keys.txt`; a fork needs its own, made with `tools/signer`.
- **Floating video**: Ctrl+Shift+Y takes a video out of its page, in a small window above the others. It can also happen by itself when you change page.
- **Lighter video**, if you turn it on: YouTube at 720p at most, lower in a small window. A quality you pick yourself is kept.
- **Quiet in the background**: while another program is in front, endless animations and GIFs stop; when the window is hidden, the page is no longer drawn. Pages playing sound keep being drawn. It can be turned off.
- **Inspector** (F12): page elements with styles you can edit live, console, and network requests, including what Souffle blocked and why, plus what the site stores on your PC (cookies, storage, databases), which you can erase item by item. A mobile view shows the page as on a phone or a tablet. It sits beside or below the page and listens to nothing while closed. Ctrl+Shift+C picks an element with the mouse. Edge's full tools stay one click away.
- **Firewall**: ads, trackers, local network access and unusual ports are refused, site by site or in strict mode.
- **Public blocking lists**: EasyList, EasyPrivacy and Liste FR, refreshed every four days. Ad networks, ad addresses and the frames they leave behind are all handled.
- **Several windows**: Ctrl+N opens another one. They share one engine, so each costs little, and a setting changed in one follows in the others.
- **Sites as apps**: `Souffle.exe --app=https://example.com`, or "Open as an app" in the menu, gives a site its own window, without tabs or address, and its own taskbar button. Away from its site, the address shows again.
- **AI mode** (off by default): your assistant drives a separate window that you can see and pause. [More below](#ai-mode).
- **Side by side**: two pages in the same window, with a handle to share the space.
- **Permissions**: camera, microphone, location, notifications and others are asked for in Souffle's own panel, once or for good, and can be reviewed at any time.
- **Passwords**: a single vault encrypted by Windows. It offers to keep new logins, creates strong passwords, points out weak or reused ones, and can be filled from a CSV export.
- **Backup**: settings, favorites and passwords in one file, encrypted with a passphrase (AES-256-GCM, PBKDF2 with 600,000 rounds).
- **Translation**: pages are translated on your PC, by the engine and models Firefox uses. The text of pages is sent to no one.
- **Favorites**: folders, sorting, and import and export in the format every browser reads.
- **Extensions**: added from the Chrome Web Store or Edge Add-ons with one button in the address bar, or from a file. The store's signature is checked, permissions are explained before anything is installed, and an update that wants more of them waits for your approval. Off by default.
- **Right click**: translate the page, open a link beside it, search for the selected text, reading mode, screenshot and more. Translate a second time to get the original text back at once.
- **Default browser**: Souffle can open the links and web documents of Windows.
- **Memory**: pages you leave are frozen, then unloaded beyond the limit you choose. A page gets all the memory it wants while it loads; once it is there and you are just reading, Souffle tidies up in two steps. The visible page is also asked to give memory back when you switch to another program or minimize the window, unless it plays sound.
- **Import**: favorites with their folders, history and tabs from Chrome, Edge, Brave, Vivaldi, Opera and Firefox.
- **Printing**: real preview, page selection, two-sided printing, PDF.
- **Out of the way**: on websites the whole interface folds into two thin edges, and comes back when the mouse touches them. You can also fold only the tabs, or nothing at all.
- **Fits any size**: move and stretch the elements as you like; when the window shrinks, groups of buttons lay themselves out again and nothing overlaps.
- **Classic, if you prefer**: tabs joined to a toolbar, the address between its buttons, the page right under them, and a bar that is always visible and never covers the page. Tabs can also stand in a column on the left. A magnifier searches your open tabs.
- **Seven more layouts**: Ribbon, Column, Modern, Dock, Unusual, Wave and Rosette, where the buttons circle the dial. Each one is worked out again for the size of the window.
- **Yours to arrange**: unlock the interface with the padlock, then drag its elements anywhere over the page and stretch them by their corner; choose the panel's buttons and dial, compose the home page, pick one of ten landscapes for its background, one of twelve ready-made moods (or let the colors follow the seasons), or any color of your own with the built-in picker; the layout adapts to the window.
- **Updates**: offered from the versions published here, checked by SHA-256 fingerprint, installed only if you accept.
- **Languages**: English, French, Spanish, German, Italian and Portuguese.

![Six moods and backgrounds of the home page](docs/moods.png)

![Home page, dark theme](docs/home-dark.png)

![First-run tour](docs/tour.png)

## AI mode

Any assistant that speaks [MCP](https://modelcontextprotocol.io) can use Souffle to read and use the web. Turn on *AI mode* in the settings, click *Copy the configuration*, and paste it into your assistant. By hand:

```json
{ "mcpServers": { "souffle": { "command": "C:\\path\\to\\Souffle.exe", "args": ["--mcp"] } } }
```

Pages come back as short text where `[12]` marks what can be clicked or filled, so the assistant needs neither pictures nor code. Eleven tools: `open`, `read`, `click`, `type`, `choose`, `press`, `scroll`, `back`, `wait`, `screenshot`, `ask_user`.

What keeps you in charge:

- The window starts blank and forgets everything when it closes. It has no access to your pages, passwords, history or sessions.
- It always says that an AI is driving, and *Pause* stops it at once.
- Password and card fields, file choices and downloads are refused to the AI. It has to ask you, and you do it in the window.
- Your local network, `localhost` included, needs your yes.
- Sites are told that the browser is automated, through the standard `navigator.webdriver` signal. Souffle does not get around robot checks: those are for you.
- Nothing listens on the network: only the program that started this Souffle can talk to it.

A page can still try to mislead an assistant with its text. Souffle leaves out what is invisible to you and marks the rest as data, but keep an eye on what your assistant does.

## Command line

| Command | What it does |
|---|---|
| `Souffle.exe https://example.com` | opens a page |
| `Souffle.exe --new-window [address]` | opens a new window |
| `Souffle.exe --app=address` | opens a site as an app |
| `Souffle.exe --mcp` | serves an AI assistant, if AI mode is on |

## Limits

- No browser is unbreakable. Pages run inside Chromium's sandbox, kept up to date by Windows; a program already running under your Windows account can read what you can read.
- Rules that inject scripts into pages or read their text are ignored, so ads served by the site itself, such as those inside YouTube videos, can remain.
- Passwords are checked on your PC only: Souffle does not look them up in lists of leaked passwords.
- Extensions share one button, or get their own once pinned, and open in a small window above it. Those that rely on side panels, on a click without a window, or on browser features WebView2 lacks may not work fully. Their own requests may not go through Souffle's firewall.
- The inspector covers everyday needs. Step-by-step debugging and performance recording are left to Edge's tools, which open in their own window.
- Translating uses a few hundred megabytes of memory while it runs, then gives them back.

## What leaves your PC

Your data stays on the PC, in `%APPDATA%\Souffle` and `%LOCALAPPDATA%\Souffle`. Souffle sends no statistics. Besides the pages you open, it only contacts:

| Server | Why | When |
|---|---|---|
| GitHub | look for a newer version | at startup, then every five minutes while Souffle is open; can be turned off |
| Chrome Web Store, Edge Add-ons | extensions you added from there, and their updates | when you add one, then once a day if extensions are on; can be turned off |
| easylist.to, easylist-downloads.adblockplus.org | blocking lists | every four days, can be turned off |
| npm registry, Mozilla's model storage | translation engine and models | the first time you translate a language, after asking you |

The WebView2 engine follows the Windows settings.

## Build

From Linux, with Rust and its `x86_64-pc-windows-gnu` and `aarch64-pc-windows-gnullvm` targets, mingw-w64, LLVM, NSIS, Python 3, and `pip install ziglang cargo-zigbuild` for ARM64:

```sh
tools/build.sh
```

The installer is written to `target/livraison`.

## Contributing

Strings in the source code are in French, the language Souffle was first written in; so are most identifiers. Everything shown on screen goes through `src/language.rs`.

To add a language, copy `languages/en.txt`, translate the part after the tab, then add the language to the `LANGUES` list in `src/language.rs`. `cargo test` reports any missing line.

## Credits

Blocking lists by the [EasyList authors](https://easylist.to/) and [Liste FR](https://github.com/easylist/listefr). Translation by [Bergamot](https://github.com/browsermt/bergamot-translator) and the [Firefox translation models](https://github.com/mozilla/translations). These are downloaded from their publishers and are not part of this repository.

## License

Copyright (C) 2026 Quageel-source.

Souffle is free software under the [GNU General Public License](LICENSE), version 3 or later: you may use, study, modify and redistribute it. If you redistribute a modified version, its code must be provided under the same license. Souffle comes without any warranty.
