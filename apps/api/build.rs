fn main() {
    // SQLx embeds migrations at build time; notice added and removed files too.
    println!("cargo:rerun-if-changed=migrations");
    println!("cargo:rerun-if-changed=core_migrations");
    println!("cargo:rerun-if-changed=tests/fixtures/migrations");
}
