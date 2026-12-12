fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=assets/pawn.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/pawn.ico");
        res.set("ProductName", "Chess");
        res.set("FileDescription", "Chess.com Desktop Client");
        res.compile().expect("failed to compile windows resource");
    }
}
