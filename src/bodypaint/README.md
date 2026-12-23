# BodyPaint

<img src="bodypaint/icons/bodypaint.svg" width="64" alt="BodyPaint icon">

A SolidCraft plugin that gives every selected body its own random colour, so you can tell the parts
apart, and puts the original looks back. It has two commands and no options.

| Before | After Randomize |
|:-:|:-:|
| ![Parts all in one colour](docs/img/before.png) | ![The same parts, each in its own colour](docs/img/after.png) |

## Using it

Select one or more bodies, then open **BodyPaint** in the Model tab's Plugins group.

- **Randomize** colours each selected body. Run it again for new colours.
- **Remove** gives each selected body back the look it had before BodyPaint.

Each click is one undo step.

## Good to know

- **Only selected bodies change.** Selected components, faces and edges are ignored, and so are
  pattern and mirror copies that aren't selected themselves.
- **Your own colours are safe.** If you recolour a painted body yourself, Remove leaves it alone.
- **Faces with a colour of their own keep it.**
- **Placed copies of one part are one body**, so they share a colour.
- **More than 200 bodies at once** share some colours, as each colour takes a command call and
  SolidCraft gives a run 256.
- **In an assembly**, select at most 500 things at a time.
- **Original looks are kept in the design file.** If a painted body had a look of its own, SolidCraft
  says the design contains BodyPaint data when you open it without the plugin.

## How it works

Randomize names each look it gives `BodyPaint`, or `BodyPaint <key>` when the body already had a
look, which it keeps under that key in the plugin's data in the design. The name stays with the
body when you rename it and goes when you set another look, so Remove knows what to restore and
what to leave alone.

The colours are picked from a random pool of vivid ones, each the farthest in
[OKLab](https://bottosson.github.io/posts/oklab/) from those before it and from bodies painted
earlier. Dark yellows are left out, as they look olive or brown.

## Development

```sh
nix develop -c ./build.sh          # tests, then builds bodypaint.zip
nix develop -c ./build.sh --test   # also runs SolidCraft's checks and the tests on the real engine
```

Without Nix you need Rust with the `wasm32-unknown-unknown` target, `wasm-tools`, `zip` and
`python3`. `--test` also needs `solidcraft-cli`, which the SolidCraft AppImage puts in
`~/.local/bin`.

```sh
python3 tools/hosttest.py --pictures   # the real-engine tests, then this README's pictures
tools/release.sh                       # build --test, then file bodypaint-X.Y.Z.zip and -src.zip in ../../releases
```

For a new version, change it in both `bodypaint-src/Cargo.toml` and `bodypaint/plugin.json`, and
add it to the [CHANGELOG](CHANGELOG.md).

| Path | What it is |
|---|---|
| `bodypaint/` | The package: `plugin.json`, the icons and SolidCraft's test cases |
| `bodypaint-src/src/paint.rs` | Randomize and Remove |
| `bodypaint-src/src/color.rs` | Picking the colours |
| `bodypaint-src/src/wasm.rs` | The `command-plugin` component glue |
| `bodypaint-src/tests/paint.rs` | Both commands against a stand-in SolidCraft |
| `tools/hosttest.py` | Both commands on the real engine, and the pictures |
| `tools/gen_icons.py` | Draws the icons |

## License

BodyPaint's code is dual-licensed under either of

- the MIT License ([LICENSE-MIT](LICENSE-MIT)), or
- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)),

at your option. Unless you say otherwise, any contribution you submit for inclusion in BodyPaint
is dual-licensed as above, without any further terms or conditions.

The **BodyPaint name and icon** are not under those licences: they're under the
[BodyPaint Brand Licence](LICENSE-BRAND). Use them freely as part of BodyPaint and to refer to it
(reviews, tutorials); a fork you distribute needs its own name and icon, and using them for
anything else needs written permission.

[NOTICE](NOTICE) lists all third-party material, and that BodyPaint isn't affiliated with
SolidCraft.
