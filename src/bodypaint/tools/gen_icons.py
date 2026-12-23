#!/usr/bin/env python3
"""BodyPaint's icons, in SolidCraft's icon subset: 64 x 64, absolute M L Z paths, palette colours."""
import os, sys
INK = '#34465b'
# each cube's top, left and right face
BLUE = ('#b9ddf8', '#328bd3', '#236ead')
ORANGE = ('#f1d2af', '#c06f00', '#a45000')
YELLOW = ('#e5d99b', '#a28200', '#826700')
GREY = ('#e2e8ef', '#b8c3cf', '#8e9faf')
out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), '..', 'bodypaint', 'icons')


def cube(x, y, s, colours):
    """An isometric cube of edge `s` with its near corner at (x, y)."""
    w, h = s * .87, s / 2
    back, right, near, left = (x, y - s), (x + w, y - h), (x, y), (x - w, y - h)
    low_left, bottom, low_right = (x - w, y + h), (x, y + s), (x + w, y + h)
    faces = [(back, right, near, left), (left, near, bottom, low_left), (right, low_right, bottom, near)]
    paths = ['M' + 'L'.join('%g %g' % p for p in face) + 'Z' for face in faces]
    return (['<path d="%s" fill="%s"/>' % p for p in zip(paths, colours)]
            + ['<path d="%s" fill="none" stroke="%s" stroke-width="2.55" stroke-linejoin="round" stroke-linecap="round"/>' % (p, INK) for p in paths])


def icon(name, title, top, left, right):
    body = cube(32, 19, 13, top) + cube(18.5, 43, 13, left) + cube(45.5, 43, 13, right)
    with open(os.path.join(out, name + '.svg'), 'w') as f:
        f.write('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">\n  <title>%s</title>\n  %s\n</svg>\n' % (title, '\n  '.join(body)))


icon('bodypaint', 'BodyPaint', BLUE, ORANGE, YELLOW)
icon('randomize', 'Randomize', ORANGE, YELLOW, BLUE)
icon('remove', 'Remove', GREY, GREY, GREY)
