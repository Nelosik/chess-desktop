fn main() {
    println!("cargo:rerun-if-changed=assets/pawn.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/pawn.ico");
        res.set("ProductName", "Chess");
        res.set("FileDescription", "Chess.com Desktop Client");
        res.compile().expect("failed to compile windows resource");
    }
}
