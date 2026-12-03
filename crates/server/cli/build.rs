fn main() {
    // Pico's CUDA prover turns on `tcmalloc`, whose thread caches leak unless every
    // `pthread_create` goes through Pico's `__wrap_pthread_create` (see the `pico-prover` docs).
    if std::env::var_os("CARGO_FEATURE_PICO").is_some()
        && std::env::var_os("CARGO_FEATURE_CUDA").is_some()
        && std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux")
    {
        println!("cargo:rustc-link-arg-bins=-Wl,--wrap=pthread_create");
    }
}
