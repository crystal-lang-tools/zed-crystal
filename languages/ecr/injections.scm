((code) @content
 (#set! "language" "crystal")
 (#set! "combined"))

; Keep standalone plain text in ECR scope for Toggle Comments.
((template . (content) @content .)
 (#match? @content "[<>]|&(#|[A-Za-z])[A-Za-z0-9]*;")
 (#set! "language" "html")
 (#set! "combined"))

; In mixed templates keep every fragment, including text between
; directives inside a single HTML tag. Match the first fragment once.
([
 (template . (content) @content . (_))
 (template (_) . (content) @content)
 ]
 (#set! "language" "html")
 (#set! "combined"))
