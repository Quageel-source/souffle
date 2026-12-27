<h1 align="center">Souffle</h1>

<p align="center">A light web browser for Windows with a neumorphic interface,<br>a built-in firewall and an encrypted password vault.</p>

<p align="center"><a href="https://github.com/Quageel-source/souffle/releases/latest/download/Installer-Souffle.exe"><b>Download for Windows</b></a> &nbsp;|&nbsp; <a href="https://github.com/Quageel-source/souffle/releases">All versions</a> &nbsp;|&nbsp; <a href="#what-it-does">Features</a> &nbsp;|&nbsp; <a href="#limits">Limits</a></p>

<p align="center"><img src="docs/demo.gif" width="900" alt="Switching to a page, two pages side by side, tooltips and menu gathering like mist, then the dark theme"></p>

Souffle is not a new engine. Web pages are shown by WebView2, the Chromium engine already present in Windows; everything around them (tabs, menus, settings, firewall, vault) is drawn and run by a single Rust program of under 3 MB. With no web page open, the engine is stopped and only the interface remains in memory.

Souffle is co-developed with AI: its author decides what it does, tests it and steers the design, and much of the code is written with Claude, Anthropic's AI assistant.

## Install

Download `Installer-Souffle.exe` from the [releases](../../releases) and run it. No administrator rights are needed.

The file is not signed, so Windows may show a warning the first time you start it.

## What it does

- **Threads**: pages opened from the same page stay together and can be folded.
- **Firewall**: ads, trackers, local network access and unusual ports are refused, site by site or in strict mode.
- **Public blocking lists**: EasyList, EasyPrivacy and Liste FR, refreshed every four days. Ad networks, ad addresses and the frames they leave behind are all handled.
- **Side by side**: two pages in the same window, with a handle to share the space.
- **Permissions**: camera, microphone, location, notifications and others are asked for in Souffle's own panel, once or for good, and can be reviewed at any time.
- **Passwords**: a single vault encrypted by Windows. It offers to keep new logins, creates strong passwords, points out weak or reused ones, and can be filled from a CSV export.
- **Backup**: settings, favorites and passwords in one file, encrypted with a passphrase (AES-256-GCM, PBKDF2 with 600,000 rounds).
- **Translation**: pages are translated on your PC, by the engine and models Firefox uses. The text of pages is sent to no one.
- **Favorites**: folders, sorting, and import and export in the format every browser reads.
- **Extensions**: off by default; unpacked, zip or crx extensions can be added.
- **Default browser**: Souffle can open the links and web documents of Windows.
- **Memory**: pages you leave are frozen, then unloaded beyond the limit you choose.
- **Import**: favorites with their folders, history and tabs from Chrome, Edge, Brave, Vivaldi, Opera and Firefox.
- **Printing**: real preview, page selection, two-sided printing, PDF.
- **Yours to arrange**: choose the panel's buttons and dial, compose the home page, pick one of sixteen accents and nine interface tints or any color of your own; the layout adapts to the window.
- **Updates**: offered from the versions published here, checked by SHA-256 fingerprint, installed only if you accept.
- **Languages**: English, French, Spanish, German, Italian and Portuguese.

![Home page, dark theme](docs/home-dark.png)

![First-run tour](docs/tour.png)

## Limits

- Rules that inject scripts into pages or read their text are ignored, so ads served by the site itself, such as those inside YouTube videos, can remain.
- Passwords are checked on your PC only: Souffle does not look them up in lists of leaked passwords.
- Extensions cannot be installed from the Chrome Web Store and have no toolbar icon. Their own requests may not go through Souffle's firewall.
- Translating uses a few hundred megabytes of memory while it runs, then gives them back.

## What leaves your PC

Your data stays on the PC, in `%APPDATA%\Souffle` and `%LOCALAPPDATA%\Souffle`. Souffle sends no statistics. Besides the pages you open, it only contacts:

| Server | Why | When |
|---|---|---|
| GitHub | look for a newer version | once a day, can be turned off |
| easylist.to, easylist-downloads.adblockplus.org | blocking lists | every four days, can be turned off |
| npm registry, Mozilla's model storage | translation engine and models | the first time you translate a language, after asking you |

The WebView2 engine follows the Windows settings.

## Build

From Linux, with Rust, the `x86_64-pc-windows-gnu` target, mingw-w64, NSIS and Python 3:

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
