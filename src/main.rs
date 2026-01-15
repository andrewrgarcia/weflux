use anyhow::Result;
use clap::Parser;
use std::fs;

mod ast;
mod parser;
mod layout;
mod render_svg;
mod render_png;

#[derive(Parser)]
struct Args {
    input: String,

    #[arg(long)]
    svg: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let source = fs::read_to_string(&args.input)?;

    let flow = parser::parse(&source)?;
    let (positioned, pos) = layout::layout(&flow);
    let svg = render_svg::render(&positioned, &pos, &flow.edges).to_string();

    let stem = args.input.trim_end_matches(".we");

    if args.svg {
        fs::write(format!("{stem}.svg"), svg)?;
    } else {
        render_png::svg_to_png(&svg, &format!("{stem}.png"))?;
    }

    Ok(())
}
