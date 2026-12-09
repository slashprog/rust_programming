rustc +nightly -Z unpretty=expanded main.rs > 1_ast_expanded.rs
rustc +nightly -Z unpretty=hir,typed main.rs > 2_hir_typed.rs
rustc +nightly -Z unpretty=thir-tree main.rs > 3_thir.txt

# Note: -C debuginfo=0 keeps LLVM IR and Assembly clean and readable
rustc +nightly --emit=mir,llvm-ir,asm,obj -C debuginfo=0 main.rs

# Trace every MIR pass
RUSTC_LOG=rustc_query_system=debug rustc +nightly main.rs
# Or for a visual HTML flamegraph of compilation passes:
cargo +nightly rustc -- -Z self-profile

# More details: https://godbolt.org/

