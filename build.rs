fn main() {
    println!("cargo:rerun-if-changed=.env");
    println!("cargo:rerun-if-env-changed=ONEDRIVE_CLIENT_ID");
    let local = dotenvy::from_path_iter(".env")
        .ok()
        .and_then(|mut entries| {
            entries.find_map(|entry| match entry {
                Ok((key, value)) if key == "ONEDRIVE_CLIENT_ID" => Some(value),
                _ => None,
            })
        });
    if let Some(id) = std::env::var("ONEDRIVE_CLIENT_ID").ok().or(local) {
        let id = id.trim();
        if !id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
            println!("cargo:rustc-env=ORBITA_BUILD_ONEDRIVE_CLIENT_ID={id}");
        }
    }
}
