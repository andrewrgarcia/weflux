# weflux

Minimal DSL-driven flowchart renderer with SVG and PNG output.

`weflux` turns simple text scripts into clean, deterministic flowcharts.  
It focuses on correctness (fonts, sizing, background) and a small, hackable core.

**Status:** v0.1.0 (technical preview)

---

## Install

```bash
cargo install weflux
```

---

## Usage

```bash
weflux diagram.we        # outputs diagram.png
weflux diagram.we --svg  # outputs diagram.svg
```

---

## Script format (`.we`)

### Header

```text
weflux <FlowName>
```

### Nodes

```text
<type> <ID> "<label>"
```

Types:

* `start`
* `end`
* `process`
* `decision`
* `io`

Example:

```text
start S "Start"
process A "Init counters"
decision C "Inside circle?"
end F "Compute π"
```

### Edges

```text
FROM -> TO
FROM <label> -> TO
```

Example:

```text
S -> A
C yes -> D
C no -> E
```

---

## Example

```text
weflux CalculatePi

start S "Start"
process A "Init counters"
process B "Sample (x,y)"
decision C "Inside circle?"
process D "Increment inside"
process E "Increment total"
end F "Compute π"

S -> A
A -> B
B -> C
C yes -> D
C no -> E
D -> E
E -> F
```

Run:

```bash
weflux pi.we --svg
```

---

## Notes

* `weflux` renders **structure**, it does not execute logic
* Layout is deterministic and vertical
* Background is rendered white (no transparency)
* Edge labels are parsed but not yet rendered

---

## License

MIT © Andrew R. Garcia
