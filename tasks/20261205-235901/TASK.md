# ReadError::Depth

- STATUS: CLOSED
- PRIORITY: 80
- TAGS: release

Recursive readers (async_rpc's Sexp) bound their nesting and report it as
ReadError::Depth instead of overflowing the stack on hostile input.
