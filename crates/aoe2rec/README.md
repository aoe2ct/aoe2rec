# aoe2rec

A Rust library for reading and writing Age of Empires 2 recorded game files.

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
aoe2rec = "0.1"
```

## Example

```rust
<TODO>
```

Replays are parsed strictly by default. When you need a partial replay, pass
`ParseOptions { keep_unknown_actions: true }` to `Savegame::from_bytes_with_options`
or `Savegame::from_file_with_options`. An action whose payload cannot be decoded is
returned as `ActionData::Unknown` with its ID and raw bytes. Its declared length
keeps the parser aligned with the following operation.

The same option is available as `parse_rec(data, keep_unknown_actions=True)` in
Python and `parse_rec(buffer, true)` in JavaScript.

## License

This project is licensed under the [MIT](./LICENSE) license.

## Credits

This project is largely an adaptation of [aoc-mgz](https://github.com/happyleavesaoc/aoc-mgz). Another source of inspiration is the [genie-rs](https://github.com/SiegeEngineers/genie-rs/) project.
Many thanks to [happyleaves](https://github.com/happyleavesaoc) and [simonsan](https://github.com/simonsan), without whom this project would not exist.
