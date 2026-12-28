// Dump the window layout of settings files as readable text.
// Usage: cargo run -p eve-wrench-core --example dump_windows -- <file.dat> [file.dat ...]
use eve_wrench_core::window_layout::read_window_layout;

fn main() {
    for path in std::env::args().skip(1) {
        println!("== {path}");
        let p = std::path::Path::new(&path);
        match read_window_layout(p) {
            Ok(layout) => {
                println!(
                    "neocom: {:?}, width {}",
                    layout.neocom.side, layout.neocom.width
                );
                println!(
                    "compact default: {}",
                    layout.compact_default
                );
                for w in &layout.windows {
                    let rect = w
                        .rect
                        .map(|r| {
                            format!(
                                "{}x{} @ {},{} (screen {}x{})",
                                r.width, r.height, r.x, r.y, r.screen_width, r.screen_height
                            )
                        })
                        .unwrap_or_else(|| "-".into());
                    println!(
                        "{:38} | {:40} | open {:5} | locked {:5} | min {:5} | stack {}",
                        w.id(),
                        rect,
                        w.open,
                        w.locked,
                        w.minimized,
                        w.stack.as_deref().unwrap_or("-"),
                    );
                }
                println!("windows: {}", layout.windows.len());
            }
            Err(e) => println!("ERROR: {e}"),
        }
    }
}
