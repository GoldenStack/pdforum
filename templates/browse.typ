#import "common.typ": *
#import "data.typ": data

#set page(columns: 2)

#show: common.with(data.state)

#set text(12pt)

#let render-post(post) = {
  link(data.state.url + "/user/" + post.author, strong(post.author))
  h(1em)
  
  smallcaps(text(size: 0.8em, fill: luma(100), post.created_at))

  block(outset-link(
    data.state.url + "/post/" + str(post.id),
    box(text(hyphenate: true, post.content))
  ))
  
  let like-link = data.state.url + if post.liked {
    "/unlike/"
  } else {
    "/like/"
  } + str(post.id) + "?"
  
  let like-image-url = if post.liked {
    "svg/filled-heart.svg"
  } else {
    "svg/heart.svg"
  }
  
  let comment-link = data.state.url + "/comment/" + str(post.id) + "?"

  let pair-grid = grid.with(
    columns: (auto, auto),
    align: horizon,
    column-gutter: 2pt
  )

  outset-link(like-link, pair-grid(
    box(image(height: 1em, like-image-url)), str(post.likes)
  ))

  h(6pt)

  outset-link(comment-link, pair-grid(
    box(image(height: 1em, "svg/comment.svg")), str(post.comments)
  ))

  line(length: 100%, stroke: luma(200))
  v(0.25em)
}

#{
  for post in data.posts {
    render-post(post)
  }
}