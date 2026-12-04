#import "common.typ": *
#import "keyboard.typ": *
#import "data.typ": data

#show: common.with(data.state)

#let base-url = data.state.url + "/publish/"

#set document(title: "posting as " + data.state.auth.username)

#align(center, {
  v(2.5%) + h(5.5pt)

  text(size: 32pt, fill: luma(80), smallcaps("posting as " + data.state.auth.username))
  
})

#align(center, align(left, {
  v(3%)
  
  text(size: 18pt, fill: luma(80))[MESSAGE] + linebreak()
  
  text-box-next(data.content, base-url)

  v(3%)

  keyboard(base-url)
}))
