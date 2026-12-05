#let navbar(url, signed-in) = box(width: 100%, inset: 0.2em, stroke: black)[
  #box(width: 100%, inset: 0.35em, stroke: black)[
    #align(center)[
      #show link: underline

      #smallcaps(lower(
        link(url + "/")[BROWSE]
          + h(5%)
          + link(url + "/publish")[PUBLISH]
          + h(5%)
          + link(url + "/announcements")[ANNOUNCEMENTS]
          + h(5%)
          + {
            if signed-in {
              link(url + "/logout")[LOGOUT] + h(5%) + link(url + "/settings")[SETTINGS]
            } else {
              link(url + "/login")[LOGIN] + h(5%) + link(url + "/register")[REGISTER]
            }
          },
      ))
    ]
    #v(0.15em)
  ]
]

#let outset-link(url, content, amount: 3pt) = {
  box(
    inset: -amount,
    link(url, box(
      inset: amount,
      content,
    )),
  )
}

#let brand = grid(
  columns: (25%, 1fr, 25%),
  align(center)[
    #text(size: 2.3em)[
      #par(leading: 0.2em)[
        HTML-Free!
      ]
    ]
  ],
  align(center)[
    #text(size: 5em)[
      PDForum
    ]
  ],
  align(center + horizon)[
    #box(stroke: black, inset: 0.4em, width: 50%, outset: -5%)[
      #par(leading: 0.2em)[
        #show link: underline

        #smallcaps(link("https://github.com/goldenstack/pdforum/")[source])

        #v(-0.8em)

        #smallcaps[made by #link("https://goldenstack.net/")[golden]]

        #v(0.1em)
      ]
    ]
  ],
)

#let info = box(width: 100%, inset: 0.25em, stroke: (top: black, bottom: black))[
  #box(width: 100%, inset: 0.5em, stroke: (top: black, bottom: black))[
    #box(width: 1fr)[
      #align(left)[
        #h(2em)
        #smallcaps("web a-1a")
      ]
    ]
    #box(width: 1fr)[
      #align(center)[
        #smallcaps(datetime.today().display("[weekday], [month repr:long] [day padding:none], [year]"))
      ]
    ]
    #box(width: 1fr)[
      #align(right)[
        #smallcaps("pdf edition")
        #h(2em)
      ]
    ]
  ]
]

#let header(url, signed-in) = navbar(url, signed-in) + brand + info

#let footer = context [
  #set text(size: 8pt)
  #line(length: 100%, stroke: 0.2pt + gray)
  PDForum - #smallcaps(datetime.today().display("[year]-[month]-[day]"))
  #h(1fr)
  #counter(page).display(
    "1/1",
    both: true,
  )
]

#let common(info, doc) = {
  set text(size: 10pt, weight: "regular", style: "normal")

  set page("a4", margin: (top: 2cm, bottom: 2cm, left: 2.5cm, right: 2cm))

  set page(footer: footer)

  place(top, float: true, scope: "parent")[
    #show: header(info.url, info.auth != none)
  ]

  doc
}

#let render-post(state, post) = {
  link(state.url + "/user/" + post.author, strong(post.author))
  h(1em)

  smallcaps(text(size: 0.8em, fill: luma(100), post.created_at))

  block(outset-link(
    state.url + "/post/" + str(post.id),
    box(text(hyphenate: true, post.content)),
  ))

  let like-link = (
    state.url
      + if post.liked {
        "/unlike/"
      } else {
        "/like/"
      }
      + str(post.id)
      + "?"
  )

  let like-image-url = if post.liked {
    "svg/filled-heart.svg"
  } else {
    "svg/heart.svg"
  }

  let comment-link = state.url + "/comment/" + str(post.id) + "?"

  let pair-grid = grid.with(
    columns: (auto, auto),
    align: horizon,
    column-gutter: 2pt,
  )

  outset-link(like-link, pair-grid(
    box(image(height: 1em, like-image-url)),
    str(post.likes),
  ))

  h(6pt)

  outset-link(comment-link, pair-grid(
    box(image(height: 1em, "svg/comment.svg")),
    str(post.comments),
  ))

  line(length: 100%, stroke: luma(200))
  v(0.25em)
}
