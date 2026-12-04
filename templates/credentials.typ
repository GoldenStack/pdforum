#import "common.typ": *
#import "keyboard.typ": *
#import "data.typ": data

#show: common.with(data.state)

#let username = "" + data.creds.username;
#let password = "" + data.creds.password.clusters().map(c => $dot$).join(sym.zws);

#let action = if data.type == "register" {
  "create an account"
} else {
  "sign in"
}

#let base-url = data.state.url + "/" + data.type + "/";

#set document(title: action)

#align(center, {
  v(2.5%) + h(5.5pt)

  text(size: 32pt, fill: luma(80), smallcaps(action))
  
  v(1%) + h(5.5pt)
  text(size: 18pt)[to continue to PDForum]
  
})

#align(center, align(left, {
  v(3%)
  
  text(size: 18pt, fill: luma(80))[ALIAS] + linebreak()
  
  text-box-next(username, base-url, selected: data.creds.field == "username")

  v(3%)
  
  text(size: 18pt, fill: luma(80))[PASSCODE] + linebreak()
  
  text-box-next(password, base-url, selected: data.creds.field == "password")

  v(3%)

  keyboard(base-url)
}))
