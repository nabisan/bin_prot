## Release v0.3.0

- `Shape::PolyVariant`, cases sorted by name. A new `Shape` case breaks
  exhaustive matches.
- `ReadError::Depth`: recursive readers bound their nesting instead of
  overflowing the stack.

## Release v0.2.0

- `BinShape`, `digest::<T>()` and `#[bin_prot(annotate)]`. Digests equal the
  reference on every golden type.
- `#[derive(BinIo)]` also derives `BinShape`, so every field type needs
  `BinShape`. Hand-written `BinIo` types need a hand-written `BinShape`.

## Release v0.1.1

- Initial release: bin_prot wire format, `#[derive(BinIo)]`, frames.
