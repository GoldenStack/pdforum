#import "common.typ": *
#import "data.typ": data

#show: common.with(data.state)

#set text(14pt)

#{
  let post = data.post
  
  let post = {
    v(1em)
    link(data.state.url + "/user/" + post.author, strong(post.author))
    h(0.5em)
    sym.dot
    h(0.5em)
    smallcaps(text(fill: luma(100), post.created_at))
    
    v(0em)
    post.content

    let like-link = data.state.url + if post.liked {
      "/unlike/"
    } else {
      "/like/"
    } + str(post.id) + "?post/" + str(post.id)
    
    align(horizon, grid(
      columns: (auto, 2em, auto, 5fr),
      rows: (20pt),
      column-gutter: 3pt,
      link(like-link, image(if post.liked {"svg/filled-heart.svg"} else {"svg/heart.svg"})),
      link(like-link, str(post.likes)),
      image("svg/comment.svg"),
      str(post.comments),
    ))
  }
  
  align(center, box(width: 23em, align(left, post)))
}