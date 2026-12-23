<div align="center">

<img src="src/bodypaint/bodypaint/icons/bodypaint.svg" width="96" alt="BodyPaint icon">

# BodyPaint

**Tell your parts apart in SolidCraft: a random colour for every selected body, and back.**

[![Latest release](https://img.shields.io/github/v/release/jbae-89/BodyPaint?label=release&color=e8785a)](https://github.com/jbae-89/BodyPaint/releases/latest)
[![SolidCraft 0.69+](https://img.shields.io/badge/SolidCraft-0.69%2B-2f3e5c)](https://github.com/tangency-labs/solidcraft)
[![Licence: MIT or Apache-2.0](https://img.shields.io/badge/licence-MIT_or_Apache--2.0-7e5bb5)](#license)

</div>

| Before | After Randomize |
|:-:|:-:|
| ![Parts all in one colour](src/bodypaint/docs/img/before.png) | ![The same parts, each in its own colour](src/bodypaint/docs/img/after.png) |

![](src/bodypaint/docs/img/random_keyboard.png)

BodyPaint is a plugin for the CAD app [SolidCraft](https://github.com/tangency-labs/solidcraft)
(0.69.0 or newer).

## Get started

Install the [latest zip](https://github.com/jbae-89/BodyPaint/releases/latest) from
**Preferences › Plugins › Install plugin…**, then select some bodies and choose
**BodyPaint › Randomize** in the Model tab. **Remove** puts the original looks back.

- Each click is one undo step, and only the selected bodies change.
- Remove still works after several Randomizes, a rename, or saving and reopening.
- If you recolour a painted body yourself, Remove leaves it alone.

See the [full guide](src/bodypaint/README.md) for details, limits and tests, and the
[changelog](src/bodypaint/CHANGELOG.md) for releases.
[Report bugs here](https://github.com/jbae-89/BodyPaint/issues).

## Build from source

```sh
cd src/bodypaint
nix develop -c ./build.sh --test   # builds bodypaint.zip and runs the tests
```

## License

Code: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Contributions are
dual-licensed the same way, without further terms. The BodyPaint name and icon are under the
[Brand Licence](LICENSE-BRAND): forks you distribute need their own. Third-party material is
listed in [NOTICE](NOTICE). BodyPaint isn't affiliated with SolidCraft.
