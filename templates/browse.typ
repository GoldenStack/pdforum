#import "common.typ": *

#let info = yaml("info.yml")

#set page(columns: 2)

#show: common.with(info)

#set text(12pt)

#let post(id, author, likes, comments, liked, publish_time, content) = {
  let liked = liked == "true"
  
  link(info.url + "/user/" + author, strong(author))
  h(1em)
  smallcaps(text(size: 0.8em, fill: luma(100), publish_time))

  linebreak()
  pad(y: 0em, link(info.url + "/post/" + id, content))
  
  let like-link = info.url + if liked {
    "/unlike/"
  } else {
    "/like/"
  } + id + "?"
  
  let like-image-url = if liked {
    "svg/filled-heart.svg"
  } else {
    "svg/heart.svg"
  }
  
  let comment-link = info.url + "/comment/" + id + "?"

  outset-link(like-link, grid(
    columns: (auto, auto),
    align: horizon,
    column-gutter: 2pt,
    box(image(height: 1em, like-image-url)), likes
  ))

  h(6pt)

  outset-link(comment-link, grid(
    columns: (auto, auto),
    align: horizon,
    column-gutter: 2pt,
    box(image(height: 1em, "svg/comment.svg")), comments
  ))

  line(length: 100%, stroke: luma(200))
  v(0.25em)

}

#{
  let data = read("data.txt").split("\u{0}")
  
  if data != ("", ) {
    for i in range(data.len(), step: 7) {
      post(data.at(i), data.at(i + 1), data.at(i + 2), data.at(i + 3), data.at(i + 4), data.at(i + 5), data.at(i + 6))
    }
  }
}