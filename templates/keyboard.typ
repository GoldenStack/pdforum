// thank you keyle :)
#let text-box(content, width: 100%, stroke-color: rgb("#555"), bg-color: rgb("#fff")) = {
  let shadow = box.with(
    fill: none,
    stroke: stroke-color + 1.2pt,
    inset: 0pt,
    outset: 2.2pt,
  )

  let inner = box.with(
    fill: bg-color,
    stroke: stroke-color + 1pt,
    inset: (
      top: 9pt,
      bottom: 9pt,
      left: 6pt,
      right: 6pt,
    ),
    width: width,
  )

  shadow(inner(content))
}

#let key(content, url, bg-color: rgb("#2b2b2b"), stroke-color: rgb("#333")) = {
  let shadow = rect.with(
    fill: none,
    stroke: stroke-color + 1.2pt,
    inset: 0pt,
    outset: 2.2pt,
    radius: 50%,
  )

  let inner = rect.with(
    width: 36pt,
    height: 36pt,
    stroke: stroke-color,
    fill: bg-color,
    radius: 50%,
  )

  let content = align(center + horizon, content)

  shadow(link(url, inner(content)))
}

#let keyboard(url) = {
  let row(url, chars: (), left-pad: 0fr, right-pad: 0fr) = {
    let keys = grid(
      columns: (auto,) * chars.len(),
      inset: 5pt,
      ..chars.map(c => key(
        text(size: 28pt, fill: white, upper(c)),
        url + c,
      ))
    )

    box(h(left-pad) + box(keys) + h(right-pad))
  }

  let rows = (
    (chars: "qwertyuiop", left-pad: 1fr, right-pad: 1fr),
    (chars: "asdfghjkl", left-pad: 1fr, right-pad: 1fr),
    (chars: "zxcvbnm", left-pad: 1fr, right-pad: 1.5fr),
  )

  rows
    .map(r => row(
      url,
      chars: r.chars.codepoints(),
      left-pad: r.left-pad,
      right-pad: r.right-pad,
    ))
    .join()
}

#let text-box-next(content, base-url, selected: true) = {
  if selected {
    content += box(strong($bracket.b$))
  }

  let content = text(
    font: "New Computer Modern",
    size: 24pt,
    hyphenate: true,
    content,
  )

  let content-box = if selected {
    text-box(content)
  } else {
    text-box(stroke-color: luma(160), text(fill: luma(180), content))
  }

  let next-box = if selected {
    align(horizon, box(key(align(center, text(size: 24pt, fill: white, $arrow.l.hook$)), base-url + "next")))
  } else {
    v(36pt)
  }

  grid(
    column-gutter: 10pt,
    columns: (1fr, 52pt),
    content-box, next-box,
  )
}
