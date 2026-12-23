#!/usr/bin/env python3
"""Write the licences of the crates compiled into bodypaint.wasm to one text file.

    python3 tools/licenses.py THIRD-PARTY-LICENSES.txt
"""
import json, os, subprocess, sys

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
crate = os.path.join(root, 'bodypaint-src')
target = 'wasm32-unknown-unknown'


def cargo(*args):
    return subprocess.run(['cargo', *args], cwd=crate, check=True, capture_output=True, text=True).stdout


# only what is linked in: no build tools or macros
tree = cargo('tree', '--locked', '--target', target, '-e', 'normal,no-proc-macro', '--prefix', 'none', '--format', '{p}')
linked = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
packages = json.loads(cargo('metadata', '--locked', '--format-version', '1', '--filter-platform', target))['packages']

out = ['Third-party software compiled into bodypaint.wasm, with the licence each part is used under.\n']
for p in sorted(packages, key=lambda p: p['name']):
    if (p['name'], 'v' + p['version']) not in linked or p['source'] is None:
        continue
    folder = os.path.dirname(p['manifest_path'])
    # every crate so far offers MIT; one that doesn't needs a look before it ships
    path = os.path.join(folder, 'LICENSE-MIT')
    if 'MIT' not in (p['license'] or '') or not os.path.exists(path):
        sys.exit(f"{p['name']} {p['version']} ({p['license']}) has no LICENSE-MIT: add its licence to tools/licenses.py")
    with open(path, encoding='utf-8') as f:
        text = f.read().strip()
    out.append(f"{'=' * 78}\n{p['name']} {p['version']}\n{p['repository'] or ''}\n"
               f"Authors: {', '.join(p['authors']) or 'see the repository'}\n"
               f"Offered under: {p['license']}\n\n{text}\n")
out.append(f"{'=' * 78}\nThe Rust standard library\nhttps://github.com/rust-lang/rust\n"
           "Copyright (c) The Rust Project Contributors\n"
           "Offered under: MIT OR Apache-2.0 (used under Apache-2.0: see LICENSE-APACHE)\n")
with open(sys.argv[1], 'w', encoding='utf-8') as f:
    f.write('\n'.join(out))
