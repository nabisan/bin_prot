check:
	cargo fmt --check
	cargo clippy --workspace --all-targets -- -D warnings
	cargo test --workspace
	RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

bench:
	cargo bench -p bin_prot --bench bin_prot

golden:
	cd bin_prot/tests/ocaml && opam exec -- dune exec --root . ./golden.exe > ../golden.txt

.PHONY: check bench golden
