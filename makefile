.PHONY: miri

miri:
	MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-disable-isolation" \
	cargo +nightly miri test --workspace
