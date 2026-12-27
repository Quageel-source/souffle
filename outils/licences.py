#!/usr/bin/env python3
"""Rassemble les licences des bibliothèques livrées avec Souffle."""
import json, pathlib, subprocess, sys
d = json.loads(subprocess.run(['cargo', 'metadata', '--format-version', '1', '--locked', '--filter-platform', 'x86_64-pc-windows-gnu'], capture_output=True, text=True, check=True).stdout)
print("Souffle utilise ces bibliothèques. / Souffle uses these libraries.\n")
textes = {}
for p in sorted(d['packages'], key=lambda p: p['name']):
    if p['name'] == 'souffle': continue
    print(f"{p['name']} {p['version']} : {p['license'] or 'voir le dépôt'} {p['repository'] or ''}")
    for f in pathlib.Path(p['manifest_path']).parent.iterdir():
        if f.is_file() and f.name.lower().startswith(('license', 'licence', 'copying', 'unlicense')):
            textes.setdefault(f.read_text(errors='replace').strip(), []).append(p['name'])
print("WebView2Loader.dll : Microsoft Edge WebView2 SDK, https://aka.ms/webview2\n")
print('=' * 72 + """
WebView2Loader.dll

Copyright (C) Microsoft Corporation. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * The name of Microsoft Corporation, or the names of its contributors
may not be used to endorse or promote products derived from this
software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
""")
for t, n in textes.items(): print('=' * 72 + '\n' + ', '.join(sorted(set(n))) + '\n\n' + t + '\n')
