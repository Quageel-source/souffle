#!/usr/bin/env python3
"""Lists the strings of the Rust sources (without tests and comments)."""
import re, sys
def chaines(src):
    i, n, out = 0, len(src), []
    while i < n:
        c = src[i]
        if src.startswith('//', i): i = src.find('\n', i); i = n if i < 0 else i; continue
        if c == "'" :
            m = re.match(r"'(\\u\{[0-9a-f]+\}|\\x..|\\.|[^\\'])'", src[i:])
            i += m.end() if m else 1; continue
        if c == '"':
            j = i + 1; b = []
            while src[j] != '"':
                if src[j] == '\\':
                    e = src[j+1]
                    if e == 'n': b.append('\n')
                    elif e == 't': b.append('\t')
                    elif e == '\n':
                        j += 2
                        while src[j].isspace(): j += 1
                        continue
                    elif e in 'ux0r': b.append('\\' + e)
                    else: b.append(e)
                    j += 2; continue
                b.append(src[j]); j += 1
            out.append(''.join(b)); i = j + 1; continue
        i += 1
    return out
if __name__ == '__main__':
    vus = {}
    for f in sys.argv[1:]:
        for s in chaines(re.split(r'#\[cfg\(test\)\]', open(f, encoding='utf8').read())[0]):
            if re.search(r'[À-ÿ’]|[A-Za-z]{2,} [a-z{]|^[A-Z][a-z]+$|\} [a-zA-Z]', s) and not re.search(r'=>|SELECT|Segoe|^\(|^M\d|User Data|function', s): vus.setdefault(s, f)
    for s in vus: print(s.replace('\n', '\\n'))
