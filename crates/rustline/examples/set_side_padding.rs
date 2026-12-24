//! Makes one change from the command line. Used by `evals/ten_nudges.py`.
//! Usage: set_side_padding PROJECT FILE LINE COLUMN PIXELS

#[cfg(not(debug_assertions))]
fn main() {}

#[cfg(debug_assertions)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [project, file, line, column, pixels] = args.as_slice() else {
        return Err("expected PROJECT FILE LINE COLUMN PIXELS".into());
    };
    let place = rustline::Place { file: file.into(), line: line.parse()?, column: column.parse()? };
    let mut editor = rustline::Editor::new(project, std::time::SystemTime::now(), 0..=u16::MAX)?;
    Ok(editor.set_side_padding(&place, pixels.parse()?)?)
}
