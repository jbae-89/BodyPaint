#!/usr/bin/env python3
"""Run BodyPaint on the real (headless) SolidCraft engine and check every body's look.

    python3 tools/hosttest.py              checks bodypaint.zip (build it first)
    python3 tools/hosttest.py --pictures   also renders the README's pictures into docs/img

Plugins go in a scratch folder, not your own SolidCraft data. SOLIDCRAFT_CLI picks the
solidcraft-cli (default: on PATH, else ~/.local/bin/solidcraft-cli, where the AppImage puts it).
"""
import json, os, shutil, subprocess, sys, tempfile

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
package = os.path.join(root, 'bodypaint.zip')
cli = os.environ.get('SOLIDCRAFT_CLI') or shutil.which('solidcraft-cli') or os.path.expanduser('~/.local/bin/solidcraft-cli')
scratch = tempfile.mkdtemp()
plugins = os.path.join(scratch, 'plugins')


def run(steps, src=None, save=None):
    """Run the steps in one session; their results, in order."""
    script, out = os.path.join(scratch, 'steps.json'), os.path.join(scratch, 'out.json')
    with open(script, 'w') as f:
        json.dump(steps, f)
    if os.path.exists(out):
        os.remove(out)
    cmd = [cli, '--plugins-dir', plugins, 'run', script, '--results', '--quiet', '--json-out', out]
    cmd += ['--in', src] if src else []
    cmd += ['--save', save] if save else []
    done = subprocess.run(cmd, capture_output=True, text=True)
    if not os.path.exists(out):
        sys.exit('solidcraft-cli gave no results:\n' + done.stderr)
    with open(out) as f:
        reply = json.load(f)
    if isinstance(reply, dict) and reply.get('error'):
        sys.exit('a step failed: ' + json.dumps(reply['error'], indent=2))
    return reply['results'] if isinstance(reply, dict) else reply


def step(command, **params):
    return {'command': command, 'params': params}


dry = run([step('plugin.install', path=package, dry_run=True)])[0]
install = step('plugin.install', path=package, approval=dry['approval'], archive=dry['archive'], replace=True, approve={})
LOOKS = step('appearance.list')


def paint(entry):
    return step('plugin.run', path=os.path.join(plugins, 'bodypaint'), approval=dry['approval'], entry=entry, params={})


def select(*names):
    return step('select.set', items=[{'type': 'body', 'name': n} for n in names])


def box(name, x):
    return step('solid.box', body_name=name, corner=[x, 0, 0], length=10, width=10, height=10)


def flow(steps, **files):
    """The bodies' looks at each LOOKS step."""
    results = run([install] + steps, **files)[1:]
    assert len(results) == len(steps), (len(results), len(steps))
    return [r['bodies'] for s, r in zip(steps, results) if s is LOOKS]


def check(name, ok):
    print(('ok    ' if ok else 'FAILED ') + name)
    if not ok:
        sys.exit(1)


def tests():
    saved = os.path.join(scratch, 'painted.sc')
    first, painted, again, undone, one = flow([
        box('A', 0), box('B', 20), box('C', 40), box('D', 60),
        step('appearance.assign', bodies=['B'], appearance='Glass - Clear'),
        step('appearance.assign', bodies=['C'], color='#123456', name='My copper', pbr={'metallic': 1, 'roughness': .32, 'dielectric_ior': 1.5}),
        step('appearance.assign', bodies=['D'], color='#00ff00', opacity=.37), LOOKS,
        select('A', 'B', 'C'), paint('randomize'), LOOKS,
        paint('randomize'), LOOKS,
        step('edit.undo'), LOOKS,
        step('body.rename', body='C', name='C2'), select('C2'), paint('remove'), LOOKS,
    ], save=saved)
    colour = lambda looks, body: looks[body]['color']
    check('each selected body gets its own colour', len({colour(painted, b) for b in 'ABC'}) == 3)
    check('a body that is not selected keeps its look', painted['D'] == first['D'])
    check('Randomize again gives new colours', colour(again, 'A') != colour(painted, 'A'))
    check('one undo step', undone == painted)
    check('Remove restores a renamed body', one['C2'] == first['C'])
    check('Remove leaves the others painted', one['A'] == painted['A'] and one['B'] == painted['B'])

    reopened, = flow([select('A', 'B', 'C2'), paint('remove'), LOOKS], src=saved)
    check('Remove works after saving and reopening', reopened == {'B': first['B'], 'C2': first['C'], 'D': first['D']})

    mirrored, both, cleared = flow([
        box('M', 5), step('solid.mirror', bodies=['M'], plane='YZ'),
        select('M'), paint('randomize'), LOOKS,
        step('select.all'), paint('randomize'), LOOKS, paint('remove'), LOOKS,
    ])
    check('a mirror copy that is not selected stays as it was', list(mirrored) == ['M'])
    check('a selected mirror copy gets its own colour', len({v['color'] for v in both.values()}) == 2)
    check('Remove clears both', cleared == {})

    before, many, after = flow([box('N%d' % i, i * 12) for i in range(260)] + [
        step('appearance.assign', bodies=['N3', 'N7'], color='#abcdef'), LOOKS,
        step('select.all'), paint('randomize'), LOOKS, paint('remove'), LOOKS,
    ])
    check('260 bodies at once', len(many) == 260 and after == before)


def pictures():
    """A small gearbox-like stack of parts, before and after Randomize."""
    def solid(kind, name, **p):
        return step('solid.' + kind, body_name=name, **p)
    parts = [
        solid('box', 'Base', corner=[-60, -40, 0], length=120, width=80, height=8),
        solid('box', 'Wall left', corner=[-60, -40, 8], length=8, width=80, height=46),
        solid('box', 'Wall right', corner=[52, -40, 8], length=8, width=80, height=46),
    ]
    for i, (x, y) in enumerate([(-28, -20), (0, -20), (28, -20), (-28, 16), (0, 16), (28, 16)]):
        parts += [solid('cylinder', 'Spacer %d' % (i + 1), radius=11, height=[14, 24, 34, 30, 20, 12][i], base=[x, y, 8]),
                  solid('cylinder', 'Pin %d' % (i + 1), radius=5, height=12, base=[x, y, 8 + [14, 24, 34, 30, 20, 12][i]])]
    names = [p['params']['body_name'] for p in parts]
    os.makedirs(os.path.join(root, 'docs', 'img'), exist_ok=True)
    for name, extra in (('before', []), ('after', [select(*names), paint('randomize'), step('select.clear')])):
        design = os.path.join(scratch, name + '.sc')
        run([install] + parts + extra, save=design)
        out = os.path.join(root, 'docs', 'img', name + '.png')
        subprocess.run([cli, 'snapshot', design, '--out', out, '--view', 'iso', '--no-grid', '--no-axes', '--width', '900', '--height', '640'], check=True)
        print('wrote', out)


try:
    tests()
    if '--pictures' in sys.argv[1:]:
        pictures()
finally:
    shutil.rmtree(scratch, ignore_errors=True)
