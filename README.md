<h1 align="center">weflux</h1>

<p align="center">
  <a href="https://crates.io/crates/weflux"><img src="https://img.shields.io/crates/v/weflux.svg" /></a>
  <a href="https://github.com/andrewrgarcia/weflux"><img src="https://img.shields.io/github/stars/andrewrgarcia/weflux" /></a>
  <a href="#"><img src="https://img.shields.io/badge/platform-linux%20%7C%20macos%20%7C%20windows-blue" /></a>
</p>

<p align="center">
  <strong>Minimal DSL-driven flowchart renderer with SVG and PNG output.</strong><br/>
  Deterministic layout. Clean connectors. Small hackable core.
</p>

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

<p align="center"> <img alt="weflux example output" src="https://github.com/user-attachments/assets/4cab488e-6273-4982-bf7e-e03ba3355ff0" width="420" /> </p> 

---

## Notes

* `weflux` renders **structure**, it does not execute logic
* Layout is deterministic and vertical
* Background is rendered white (no transparency)
* Connectors are geometry-clipped (no hardcoded offsets)
* Decision branches render with clearer bifurcation-style edges
* Edge labels are parsed but not yet rendered

---

## License

MIT © Andrew R. Garcia

