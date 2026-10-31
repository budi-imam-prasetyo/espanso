> Current fork: Linux Wayland only. The developer book below is historical
> upstream material; use the [root README](../README.md) and
> [current change report](WAYLAND_ONLY.md) for supported behavior.

# Espanso Developer docs

This fork targets **Linux only**. Use the current [Linux build/test guide](../README.md#linux-fork-support-and-development)
and [audit/benchmark reports](audit/AUDIT.md). The book retains upstream history,
including Windows, macOS, Nix, and Snap instructions that are not supported by
this fork.

This sub folder corresponds to the developer documentation. If you are looking
to the user documentation it's [on the webpage](https://espanso.org/).

![espanso docs picture](./assets/espanso-docs.png)

## Description

- `./docs` is the source directory of the book
- `./docs/src/SUMMARY.md` configures the order of the menu on the left hand side
  of the book ([more info here](https://rust-lang.github.io/mdBook/format/summary.html)).
"Without this file, there is no book."
- `./docs/assets` stores all the non-markdown content (screenshots, gifs) to be
  used.

## Building instructions (Install mdBook)

- from source

```
cargo install mdbook
```

- if you have `cargo-binstall`

```
cargo binstall mdbook
```

## run the book locally

To see the website update in real-time while you edit the content, you can use
`mdbook serve --open` instead of the build argument

```
mdbook serve --open
```

If you want to build it just once, run mdbook build in this directory.

```
mdbook build --open
```

And it's generated at `build/index.html`

## `Couldn't open SUMMARY.md`

If you see this error:

```console
2025-01-17 07:30:25 [ERROR] (mdbook::utils): Error: Couldn't open SUMMARY.md in "/home/acoyan/repos/espanso-upgrade-contributing/src" directory
2025-01-17 07:30:25 [ERROR] (mdbook::utils): 	Caused By: No such file or directory (os error 2)
```

Make sure you are in the repo folder, inside `docs/` subfolder.

```
$ pwd
/your/repo/location/espanso/docs
```
