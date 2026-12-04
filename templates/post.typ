#import "common.typ": *
#import "data.typ": data

#show: common.with(data.state)

#set text(14pt)

#{
  v(2em)

  let post = render-post(data.state, data.post)

  align(center, box(width: 23em, align(left, post)))
}
