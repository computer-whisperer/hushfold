//! Steam's builds (`--features steam`): the app id from `steam/ids.env` for
//! `src/steam.rs`, and on Linux a binary that finds `libsteam_api.so` beside itself.

fn main() {
    println!("cargo:rerun-if-changed=steam/ids.env");
    let ids = std::fs::read_to_string("steam/ids.env").expect("read steam/ids.env");
    let app_id = (ids.lines())
        .find_map(|l| l.trim().strip_prefix("APP_ID="))
        .expect("steam/ids.env: no APP_ID= line");
    println!("cargo:rustc-env=HUSHFOLD_STEAM_APP_ID={}", app_id.trim());

    // Steam doesn't put the game's directory on the library path; the library ships
    // next to the binary (steam/build.sh), so the binary looks there first.
    let steam = std::env::var_os("CARGO_FEATURE_STEAM").is_some();
    if steam && std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        println!("cargo:rustc-link-arg-bins=-Wl,-rpath,$ORIGIN");
    }
}
