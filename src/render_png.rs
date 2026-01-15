use anyhow::Result;
use resvg::render;
use tiny_skia::Pixmap;
use usvg::{Options, Tree};
use usvg::fontdb::Database;
use std::sync::Arc;

pub fn svg_to_png(svg: &str, path: &str) -> Result<()> {
    let mut fontdb = Database::new();
    fontdb.load_system_fonts();

    let opt = Options {
        fontdb: Arc::new(fontdb),
        ..Options::default()
    };

    let tree = Tree::from_str(svg, &opt)?;

    let size = tree.size().to_int_size();
    let mut pixmap = Pixmap::new(size.width(), size.height())
        .ok_or_else(|| anyhow::anyhow!("Failed to create pixmap"))?;

    let mut pixmap_mut = pixmap.as_mut();

    render(
        &tree,
        usvg::Transform::default(),
        &mut pixmap_mut,
    );

    pixmap.save_png(path)?;
    Ok(())
}
