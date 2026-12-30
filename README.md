<h1 align="center"><img src="docs/banner.svg" alt="micro-mermaid, pure Rust"></h1>

A small Mermaid renderer in pure Rust: no browser, no Node, no dependencies. It reads flowcharts, sequence diagrams and state diagrams, and gives back boxes, lines and words with their places. You draw them, on any canvas that you have.

![A film: the source of three diagrams grows line by line on the left, and the picture grows with it on the right.](docs/film.svg)

It reads a part of Mermaid. [What it draws](#what-it-draws) and [what it refuses](#what-it-refuses) are below.

## Try it

You need [Rust](https://rustup.rs). It was tested with 1.95 on macOS.

```sh
git clone https://github.com/axsaucedo/micro-mermaid
cd micro-mermaid
cargo run --example svg < examples/flowchart.mmd > flow.svg
```

Open `flow.svg` in a browser. It is this picture:

![A flowchart from an order received to the hand-over to a courier](examples/flowchart.svg)

## Use it in your program

```toml
[dependencies]
micro-mermaid = "0.1"
```

Version 0.1.0 on crates.io does not know the boxes `a[[ ]]`, `a(( ))` and `a{{ }}` yet, and gives an error for them. This repository does: `micro-mermaid = { git = "https://github.com/axsaucedo/micro-mermaid" }`.

```rust
fn main() -> Result<(), micro_mermaid::Error> {
    let source = "flowchart LR\n a[Client] --> b[Server]";
    // How wide and high is one line of text? Your font knows. Here every letter is 8 wide.
    let measure = |text: &str, _face| (text.chars().count() as f64 * 8.0, 17.0);
    let drawing = micro_mermaid::draw(source, 760.0, &measure)?;
    for shape in &drawing.shapes {
        println!("{shape:?}"); // draw it on your canvas
    }
    Ok(())
}
```

- `760.0` is the width that you want. If the diagram is wider, its words are broken into shorter lines. It can still be wider, and then you shrink it.
- The shapes come in the order to draw them. A `Shape::Look` sets the colours for those after it.
- `drawing.left_out` lists what was asked for and is not in the picture. Show it to your reader.
- [examples/svg.rs](examples/svg.rs) draws all shapes in about 100 lines. Start from it.

**Two things to know first.** The colours that an author asks for are turned to read on a dark page, so on a white one they are wrong. And the sizes of arrow heads and margins are made for letters of about 14 pixels.

## What it draws

**Flowcharts** (`flowchart`, `graph`)

- Directions `TD`, `TB` and `LR`
- Boxes `a`, `a[ ]`, `a( )`, `a([ ])`, `a[( )]`, `a[[ ]]`, `a(( ))`, `a{{ }}` and `a{ }`
- Arrows `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `<-->` and `~~~`, with words on them, in chains and with `&`
- `subgraph`, also one in another
- `classDef`, `class`, `:::`, `style` and `linkStyle`, for fill, line, words, dashes and wide lines

**Sequence diagrams** (`sequenceDiagram`)

- `participant` and `actor`, the messages `->>`, `-->>`, `->`, `-->`, `-)` and `--)`, and notes
- `alt` with `else`, `opt` and `loop`

**State diagrams** (`stateDiagram-v2`, `stateDiagram`)

- `a --> b: words`, `[*]`, names for states, `direction` and notes

## What it refuses

Class, ER, Gantt, pie, git graph and all other kinds of diagram. Inside the three kinds: the directions `RL` and `BT`, boxes such as `((( )))` and `[/ /]`, an arrow from a box to itself, `par`, `rect`, `autonumber`, states inside states and forks. The top of [src/lib.rs](src/lib.rs) has the whole list.

You then get an error with its line, and no picture:

```
line 1: "erDiagram" is not a kind that is drawn: flowchart, sequence and state diagrams are
```

**Nothing is guessed.** What cannot change the meaning is passed over and listed in `left_out`, for example a link on a box. Whatever could change it is an error. So you never get a picture that silently lacks a part.

## How well does it work?

It was tried on 85 diagrams from the documentation of 12 large public projects. At the first try it drew **25 of 85**. After about 150 more lines it drew 71. The other 14 are of kinds that it does not draw, or have shapes that it does not know. The Rust library [merman](https://crates.io/crates/merman) 0.14.0 drew 60 of the same 85.

Read the first number for your own documents, since the mending was done with these diagrams in view. The pictures were judged by eye and not compared with Mermaid.js.

**Use [Mermaid.js](https://mermaid.js.org/) or merman instead** if you need every kind of diagram, or a picture like Mermaid's own. Use micro-mermaid if these three kinds are enough, you draw yourself, and you want about 2,000 lines without dependencies.

## Work on it

`make` lists the commands. `make test` and `make lint` run before a commit, and `make test-all` runs every test to the end and counts them. The architecture is in [adrs/](adrs/README.md).

## License

[Apache-2.0](LICENSE). micro-mermaid is not part of the Mermaid project and is not endorsed by it. It is one of the projects of the Phantom Factory, whose mascot is a friendly ghost.
