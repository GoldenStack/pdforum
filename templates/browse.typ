#import "common.typ": *
#import "data.typ": data

#set page(columns: 2)

#show: common.with(data.state)

#set text(12pt)

#{
  for post in data.posts {
    render-post(data.state, post)
  }
}
