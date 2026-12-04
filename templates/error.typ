#import "data.typ": data

#set document(title: "Error " + str(data.code) + " | PDForum")

#align(center + horizon)[
  #text(size: 10em)[
    #data.code
  ]

  #v(-10em)
  
  #text(size: 4em)[
    #data.message
  ]
]