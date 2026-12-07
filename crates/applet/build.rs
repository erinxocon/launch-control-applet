use std::{env, fs, path::PathBuf};
use xdgen::{App, Context, FluentString};

fn main() {
    let ctx = Context::new("i18n", env::var("CARGO_PKG_NAME").unwrap()).unwrap();
    let app = App::new(FluentString("app-title"))
        .comment(FluentString("app-comment"))
        .keywords(FluentString("app-keywords"));

    let desktop_entry = app.expand_desktop("resources/app.desktop", &ctx).unwrap();
    let metainfo = app
        .expand_metainfo("resources/app.metainfo.xml", &ctx)
        .unwrap();

    // Build scripts run with the crate directory as their working directory, so
    // `target/xdgen` would land inside `crates/applet/` in this workspace. Derive
    // the real target directory from OUT_DIR instead. Cargo uses either
    // `<target>/<profile>/build/<pkg>-<hash>/out` or
    // `<target>/<profile>/build/<pkg>/<hash>/out`, so locate the `build`
    // directory and walk up to the target directory.
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let build_dir = out_dir
        .ancestors()
        .find(|path| path.file_name().is_some_and(|name| name == "build"))
        .expect("OUT_DIR has no `build` ancestor");
    let target_dir = build_dir
        .parent()
        .and_then(|profile_dir| profile_dir.parent())
        .expect("`build` directory has no grandparent")
        .to_path_buf();
    let output = target_dir.join("xdgen");
    fs::create_dir_all(&output).unwrap();
    fs::write(output.join("app.desktop"), desktop_entry).unwrap();
    fs::write(output.join("app.metainfo.xml"), metainfo).unwrap();
}
