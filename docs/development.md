# Development

```
python3 -m unittest discover -s tests
```

The tests start a fake game: a child Python process that lays out the whole route (fake PE header, class
objects, pointers and the two floats) in its own memory, and DeHulud reads it with `process_vm_readv`
through an injected `/proc` source that only lists that child. They cover build matching, on foot, vehicle,
owner selection (a pawn that fails its check is `-`), the same process exec'ing into another image,
`LocalPlayers` empty, every type check, invalid values, permission errors for each `ptrace_scope` value
(simulated), `--launch` for each value with and without the game descending from DeHulud, the game exiting
during a poll, the local-display check, quoting of printed commands, config handling and text mode. The
GUI test builds the real window only on a private headless compositor (`kwin_wayland --virtual --xwayland` under its own
D-Bus session and runtime directory) and is skipped when that or tkinter is missing; it never uses your
desktop's display. Checked live once, on one PC: KDE Plasma (Wayland), native Steam, the game in
fullscreen. Not tested: `--launch` under the real Steam Linux Runtime, Flatpak Steam, other desktops and
other distributions.

The Rust version has its own tests: see [Rust version](rust.md).

## Game updates

DeHulud supports the current game version only: an update replaces values and never adds a second version. Edit these
files, with every value taken from the new game image and not copied from one file to the next:

1. The application tables: `BUILDS` in `dehulud.py` and `rust/src/meter.rs`, `DAMAGE_BUILDS` in
   `dehulud_combat.py` and `rust/src/damage.rs`. Python and Rust carry the same values.
2. What the tests expect: `tests/current_game.py` and `rust/src/current_game.rs`. Every test that needs the
   current build id, image identity or a slot takes it from there. The Rust file is compiled into test builds only.
3. The two halves of the fake game. `tests/fake_game.py`: `IMAGES` (image identity, GWorld, the worm route's class
   slots), the default `--build` and the docstring. `tests/damage_build.py`: `LAYOUT` (GWorld and the damage slots)
   and the default `build`.
4. The retired version, with its real TimeDateStamp and SizeOfImage: `tests/test_versions.py` and
   `rust/tests/parity.rs`.
5. The supported-version tables in `README.md` and `docs/usage.md`.

This covers an update that only moves addresses. Structure offsets are spelled out in each test that uses them, so
a changed offset has to be followed through the tests as well.

The two fake-game files stay typed separately: they import neither `current_game` nor each other's slots. They write
the slots into the fake image, and the byte walks in `tests/test_damage_build.py` read them back at the addresses
from `current_game.py`. With one shared copy a wrong slot would be written and read at the same wrong address, and
the walks would pass. The application tables are typed separately for the same reason.

Keep the route, damage, image-replacement and parity scenarios on the new layout, and verify that other image
identities are rejected before any route read.
