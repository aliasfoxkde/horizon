//! Generated mod API dispatch contract tests: the fixtures `horizon-mod-api-gen` writes into
//! `OUT_DIR` (the crate root, stubs and the dispatch root) are included here and compiled against
//! the generated `mod_api`, so a change to the dispatch contract fails the build.

#[cfg(test)]
include!(concat!(env!("OUT_DIR"), "/dispatch_fixtures_crate_root.rs"));

#[cfg(test)]
mod tests {
    #[allow(dead_code)]
    mod stubs {
        include!(concat!(env!("OUT_DIR"), "/dispatch_fixtures_stubs.rs"));
    }
    use generated as mod_api;
    include!(concat!(env!("OUT_DIR"), "/dispatch_fixtures_root.rs"));
}
