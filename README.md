# Souffle

Un navigateur web léger pour Windows, en neumorphisme. [English below](#english)

![Le parcours du premier lancement](docs/parcours.png)

![L'accueil en thème sombre](docs/accueil-sombre.png)

Souffle dessine lui-même son interface et confie les pages à WebView2, le moteur Chromium déjà présent dans Windows. Sans page web ouverte, le moteur est arrêté : l'interface seule occupe quelques mégaoctets.

## Installer

Télécharge `Installer-Souffle.exe` dans les [versions publiées](../../releases) et lance-le. Aucun droit d'administrateur n'est nécessaire.

Le fichier n'est pas signé : Windows peut afficher un avertissement au premier lancement.

## Ce qu'il fait

- **Fils** : les pages ouvertes depuis une même page restent groupées et se replient.
- **Pare-feu** : publicités, traceurs, accès au réseau local et ports inhabituels sont refusés, site par site ou en mode strict.
- **Mémoire** : les pages quittées sont gelées, puis déchargées au-delà de la limite choisie.
- **Reprise** : favoris, historique et onglets de Chrome, Edge, Brave, Vivaldi, Opera et Firefox.
- **Mots de passe** : coffre chiffré par Windows, rempli depuis un export CSV.
- **Impression** : aperçu réel, choix des pages, recto verso, PDF.
- **À ta main** : boutons et cadran du volet au choix, page d'accueil modulable, disposition qui s'adapte à la fenêtre.
- **Mises à jour** : proposées depuis les versions publiées ici, vérifiées par empreinte SHA-256, installées seulement si tu acceptes.
- **Langues** : français, anglais, espagnol, allemand, italien, portugais.

Les données restent sur le PC, dans `%APPDATA%\Souffle` et `%LOCALAPPDATA%\Souffle`. Souffle n'envoie aucune statistique ; une fois par jour, il demande à GitHub si une version plus récente existe, ce qui se désactive dans les réglages ; le moteur WebView2 suit les réglages de Windows.

## Construire

Depuis Linux, avec Rust, la cible `x86_64-pc-windows-gnu`, mingw-w64, NSIS et Python 3 :

```sh
outils/construire.sh
```

L'installateur arrive dans `target/livraison`.

## Ajouter une langue

Copie `langues/en.txt`, traduis la partie après la tabulation, puis ajoute la langue à la liste `LANGUES` de `src/langue.rs`. `cargo test` signale les lignes oubliées.

## Licence

Copyright (C) 2026 Quageel-source.

Souffle est un logiciel libre sous [licence publique générale GNU](LICENSE), version 3 ou ultérieure : tu peux l'utiliser, l'étudier, le modifier et le redistribuer. Si tu redistribues une version modifiée, son code doit être fourni sous la même licence. Souffle est livré sans aucune garantie.

---

## English

A light web browser for Windows with a neumorphic interface.

![Home page](docs/home-en.png)

Souffle draws its own interface and leaves web pages to WebView2, the Chromium engine already present in Windows. With no web page open, the engine is stopped and the interface alone takes a few megabytes.

### Install

Download `Installer-Souffle.exe` from the [releases](../../releases) and run it. No administrator rights are needed.

The file is not signed, so Windows may show a warning the first time you start it.

### What it does

- **Threads**: pages opened from the same page stay together and can be folded.
- **Firewall**: ads, trackers, local network access and unusual ports are refused, site by site or in strict mode.
- **Memory**: pages you leave are frozen, then unloaded beyond the limit you choose.
- **Import**: favorites, history and tabs from Chrome, Edge, Brave, Vivaldi, Opera and Firefox.
- **Passwords**: a vault encrypted by Windows, filled from a CSV export.
- **Printing**: real preview, page selection, two-sided printing, PDF.
- **Yours to arrange**: choose the panel's buttons and dial, compose the home page; the layout adapts to the window.
- **Updates**: offered from the versions published here, checked by SHA-256 fingerprint, installed only if you accept.
- **Languages**: French, English, Spanish, German, Italian and Portuguese.

Your data stays on the PC, in `%APPDATA%\Souffle` and `%LOCALAPPDATA%\Souffle`. Souffle sends no statistics; once a day it asks GitHub whether a newer version exists, which can be turned off in settings; the WebView2 engine follows the Windows settings.

### Build

From Linux, with Rust, the `x86_64-pc-windows-gnu` target, mingw-w64, NSIS and Python 3:

```sh
outils/construire.sh
```

The installer is written to `target/livraison`.

### Add a language

Copy `langues/en.txt`, translate the part after the tab, then add the language to the `LANGUES` list in `src/langue.rs`. `cargo test` reports any missing line.

### License

Copyright (C) 2026 Quageel-source.

Souffle is free software under the [GNU General Public License](LICENSE), version 3 or later: you may use, study, modify and redistribute it. If you redistribute a modified version, its code must be provided under the same license. Souffle comes without any warranty.
