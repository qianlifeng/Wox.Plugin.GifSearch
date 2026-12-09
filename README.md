# Wox.Plugin.GifSearch

Search animated GIFs from GIPHY (GIFs and Clips) and The Finer Gifs Club. Rust/WASM Wox plugin.

## Usage

- `gif cat` – search the default source (grid layout with preview)
- `gif` / `gif fav [keyword]` – browse favorites
- Enter: copy the GIF image to the clipboard
- Ctrl+Enter (Cmd+Enter on macOS): copy the GIF link
- Action panel: add/remove favorite (up to 80, stored in the `favorites` plugin setting)

## Settings

- `default_source`: `giphy` (default), `clips` or `finer` (Finer Gifs Club needs a keyword)

Search results are cached for 90 seconds.

## Build

```
make test      # unit tests
make package   # builds wox.plugin.gifsearch.wox
```

Requires the `wasm32-wasip1` Rust target.
