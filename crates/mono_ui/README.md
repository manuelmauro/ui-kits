# mono_ui

A mobile-first UI kit for [Bevy] 0.20 games in black and white, for a game
whose own art is the only colour on screen.

It is the sibling of [neon_ui](../neon_ui) and [pastel_ui](../pastel_ui),
over the same headless core, [`headless_ui`](../headless_ui): only the look
differs.

## The design language

- **No colour.** The palettes are greys, and a test holds them to it.
- **Inversion says it.** What is pressed or chosen is turned inside out,
  black on white for white on black. The way forward is a solid slab.
- **Even hairlines.** Square corners and a frame of 1 dp all round; under
  the pointer it lights. No stripes, glows, gradients or shadows.
- **A plain grotesque.** Barlow Semi Condensed, medium and bold.

## Use

```toml
mono_ui = { git = "https://github.com/nuts-and-bolts-dev/ui-kits", rev = "..." }
```

```rust,ignore
app.add_plugins(MonoUiPlugins);

commands.spawn_scene(bsn! {
    @MonoTextButton { @label: "PLAY", @skin: skin::BUTTON_FORWARD }
    on(|_: On<Activate>| info!("play"))
});
```

`Palette::BLACK` (white on black) is the default. For black on white,
insert `Palette::WHITE` before the first screen, and its `void` as the
`ClearColor`.

## Modules

- `theme`: the `Palette` of roles and its `Tint`s, the faces (`display`,
  `text`, `caption`), `panel`, and the shared tokens re-exported.
- `skin`: `BUTTON`, `BUTTON_FORWARD`, `KEY`, `QUIET`, `CHIP_ON`,
  `CHIP_OFF`, `TOGGLE_ON`, `TOGGLE_OFF`, and how they ease.
- `controls`: buttons, checkboxes, choices, steppers and pagers.
- `containers`: `screen_root`, `rule`, `MonoModal`, `MonoCallout`,
  `MonoHeader`, `MonoSetting`.
- `scroll`: `MonoScroll`.

The charts, displays and dropdown are neon_ui's alone.

## License

As the workspace: MIT or Apache-2.0. The embedded Barlow Semi Condensed is
under the SIL Open Font License (`src/fonts/BarlowSemiCondensed-OFL.txt`).

[Bevy]: https://bevy.org
