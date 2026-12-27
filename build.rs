fn main() {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        embed_resource::compile("icon.rc", embed_resource::NONE);
    }
}
