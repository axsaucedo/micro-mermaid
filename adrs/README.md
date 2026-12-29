# Architecture

The architecture as it is now, and the single source of truth. A change that alters a decision edits this file in the same change. Where it and the code disagree, the code wins and the file is fixed.

micro-mermaid is one library without dependencies. The source of a diagram goes in, and a list of shapes with their places comes out.

```mermaid
flowchart LR
    source[Source] --> read["Reader<br/>flow, sequence or state"]
    read --> place["Layout"]
    font(["How large is this text?<br/>asked of the caller"]) --> place
    place --> shapes["Shapes in order<br/>and what was left out"]
```

| File | What is in it |
|---|---|
| `src/lib.rs` | `draw`, the types, the rule of what is passed over and what is refused, and the words of labels |
| `src/flow.rs` | reads flowcharts |
| `src/state.rs` | reads state diagrams, as a chart like the others |
| `src/layout.rs` | places the boxes and arrows of a chart |
| `src/sequence.rs` | reads and places sequence diagrams |
| `src/look.rs` | the colours that an author asks for |
| `examples/svg.rs` | draws the shapes as SVG |

## Decisions

1. **Shapes, not pictures.** The caller has a canvas and a font already, and draws sharp letters that can be selected. The cost: a stranger has to write the drawing, and `examples/svg.rs` is there to start from.
2. **No font inside.** The caller says how large a line of text is, so the boxes fit the font that is used.
3. **No dependencies.** That is the point of the crate.
4. **Nothing is guessed.** What cannot change the meaning is passed over and said. Whatever could change it is an error with its line. Control characters are read as blanks, so none is in the words or in an error.
5. **Three kinds of diagram.** The others are left out on purpose, to stay small.
6. **Colours are turned for a dark page.** It was made for a reader on a dark terminal. On a white page they are wrong, and that is the first thing to change if others ask for it.
7. **A source has limits.** More than 50 groups inside each other are an error with its line, since the layout calls itself for each. An arrow is no more than 10 layers longer than the shortest one, however many dashes it has, since a length only places its boxes. All arrows together pass no more than 20000 points, two for each layer, counted before they are placed, since each takes its time in every try. These three numbers are our own. More than 500 arrows in a flowchart and more than 50000 letters are an error, as with Mermaid's own `maxEdges` and `maxTextSize`.

## Tests

`tests/rules.rs` holds the rules of the layout, such as "no arrow goes through a title", on written and random diagrams. `tests/examples.rs` checks the examples and that a broken source is never a crash. No test compares pictures: `make pictures` draws those of the README, and a person looks at the change.
