//! Mermaid in, SVG out: `cargo run --example svg < flow.mmd > flow.svg`. It is also the shortest way to see how the shapes are
//! drawn: copy it and change the colours. The page is dark, since the crate turns an author's colours for a dark page.
use micro_mermaid::{Face, Look, Rgb, Role, Shape, Step, Stroke, draw};
use std::io::Read;

const PAGE: Rgb = (14, 11, 22);

/// About how wide the letters of a common font are at 14 pixels. A program with a font asks that. The words are stretched to
/// this width below, so they fit their boxes in any font.
fn wide(text: &str) -> f64 {
    let letter = |c: char| match c {
        'i' | 'j' | 'l' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' => 3.6,
        'f' | 't' | 'r' | 'I' | ' ' | '(' | ')' | '[' | ']' | '-' | '/' => 4.7,
        'm' | 'w' | 'M' | 'W' | '@' => 12.0,
        'A'..='Z' => 9.6,
        c if c.is_ascii() => 7.8,
        _ => 14.0,
    };
    text.chars().map(letter).sum()
}

/// Of a shape with this role: inside, line and words. What the author asked for goes first.
fn colours(role: Role, look: Look) -> (Option<Rgb>, Rgb, Rgb) {
    let (fill, line, words) = match role {
        Role::Node => (Some((28, 21, 48)), (109, 91, 160), (232, 228, 244)),
        Role::Group => (Some((20, 16, 34)), (72, 60, 108), (190, 182, 214)),
        Role::Note => (Some((44, 36, 22)), (150, 122, 62), (240, 226, 190)),
        Role::Frame => (None, (72, 60, 108), (190, 182, 214)),
        Role::Edge | Role::Life => (None, (150, 142, 176), (190, 182, 214)),
    };
    (look.fill.or(fill), look.line.unwrap_or(line), look.words.unwrap_or(words))
}

fn main() {
    let mut source = String::new();
    std::io::stdin().read_to_string(&mut source).expect("the diagram as text");
    let drawing = draw(&source, 900.0, &|text, _| (wide(text), 17.0)).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1)
    });
    let hex = |c: Rgb| format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2);
    let (w, h) = (drawing.size.0 + 40.0, drawing.size.1 + 40.0);
    println!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.0}\" height=\"{h:.0}\" viewBox=\"-20 -20 {w:.0} {h:.0}\" font-family=\"Helvetica, Arial, sans-serif\" font-size=\"14\">");
    println!("<rect x=\"-20\" y=\"-20\" width=\"{w:.0}\" height=\"{h:.0}\" rx=\"10\" fill=\"{}\"/>", hex(PAGE));
    let mut look = Look::default();
    for shape in &drawing.shapes {
        let pen = |role: Role, stroke: Stroke, inside: bool| {
            let (fill, line, _) = colours(role, look);
            let width = if stroke == Stroke::Thick { 2.5 } else if look.wide { 2.0 } else { 1.2 };
            let dash = if stroke == Stroke::Dashed || look.dashed { " stroke-dasharray=\"4 3\"" } else { "" };
            format!("fill=\"{}\" stroke=\"{}\" stroke-width=\"{width}\"{dash}", fill.filter(|_| inside).map_or("none".into(), hex), hex(line))
        };
        match shape {
            Shape::Look(l) => look = *l,
            Shape::Rect { at, size, radius, role, stroke } => {
                println!("<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" {}/>", at.0, at.1, size.0, size.1, pen(*role, *stroke, true));
            }
            Shape::Polygon { points, role } => {
                let points: Vec<String> = points.iter().map(|p| format!("{:.1},{:.1}", p.0, p.1)).collect();
                // The head of an arrow is filled with the colour of its line.
                let pen = if *role == Role::Edge { format!("fill=\"{}\"", hex(colours(*role, look).1)) } else { pen(*role, Stroke::Solid, true) };
                println!("<polygon points=\"{}\" {pen}/>", points.join(" "));
            }
            Shape::Path { from, steps, role, stroke } => {
                let steps: Vec<String> = steps.iter().map(|s| match s {
                    Step::Line(p) => format!("L{:.1} {:.1}", p.0, p.1),
                    Step::Curve(a, b, e) => format!("C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}", a.0, a.1, b.0, b.1, e.0, e.1),
                }).collect();
                println!("<path d=\"M{:.1} {:.1}{}\" {}/>", from.0, from.1, steps.concat(), pen(*role, *stroke, false));
            }
            Shape::Text { middle, text, face, role } => {
                let style = match face { Face::Plain => "", Face::Bold => " font-weight=\"bold\"", Face::Italic => " font-style=\"italic\"" };
                let words = text.replace('&', "&amp;").replace('<', "&lt;");
                println!("<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" textLength=\"{:.1}\" fill=\"{}\"{style}>{words}</text>", middle.0, middle.1 + 5.0, wide(text), hex(colours(*role, look).2));
            }
        }
    }
    println!("</svg>");
    drawing.left_out.iter().for_each(|e| eprintln!("{e}"));
}
