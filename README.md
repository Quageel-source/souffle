# Souffle

Un navigateur web léger pour Windows, en neumorphisme. [English below](#english)

![Le parcours du premier lancement](docs/parcours.png)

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
- **Langues** : français, anglais, espagnol, allemand, italien, portugais.

Les données restent sur le PC, dans `%APPDATA%\Souffle` et `%LOCALAPPDATA%\Souffle`. Souffle n'envoie aucune statistique ; le moteur WebView2 suit les réglages de Windows.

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

Souffle draws its own interface and leaves web pages to WebView2, the Chromium engine that ships with Windows. With no web page open, the engine is stopped and the interface alone takes a few megabytes.

**Install:** download `Installer-Souffle.exe` from the [releases](../../releases) and run it. No administrator rights needed. The file is not signed, so Windows may show a warning.

**Features:** threads that keep related pages together, a built-in firewall and ad blocker, a memory limit that unloads idle pages, import from other browsers, a password vault encrypted by Windows, a print module with real preview, and six languages.

**Build:** from Linux with Rust, the `x86_64-pc-windows-gnu` target, mingw-w64, NSIS and Python 3, run `outils/construire.sh`.

**License:** Copyright (C) 2026 Quageel-source. Free software under the [GNU General Public License](LICENSE), version 3 or later, without any warranty.
