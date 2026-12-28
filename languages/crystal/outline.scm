(comment) @annotation

(class_def
    "class" @context
    name: (_) @name) @item

(struct_def
    "struct" @context
    name: (_) @name) @item

; A visibility modifier wraps the definition. Capture it alongside the method.
; Use extra context for parameters so breadcrumbs stay short.
(_
    visibility: (_)? @context
    .
    (_
        "abstract"? @context
        "def" @context
        ((_) @context
        "." @context)?
        name: (_) @name
        ("(" @context.extra
         params: (param_list
            [
                (comment)
                (param !type) @context.extra
                (splat_param !type) @context.extra
                (double_splat_param !type) @context.extra
                (block_param) @context.extra
                ; Zed truncates each capture at a newline. Capture generic
                ; arguments separately to preserve multiline signatures.
                (_
                    ["*" "**"]? @context.extra
                    extern_name: (_)? @context.extra
                    name: (_) @context.extra
                    ":" @context.extra
                    type: [
                        (_ !params) @context.extra
                        (generic_instance_type
                            (constant) @context.extra
                            "(" @context.extra
                            params: (param_list _+ @context.extra)
                            ")" @context.extra)
                    ]
                    ("=" @context.extra default: (_) @context.extra)?)
                "," @context.extra
            ]+)
         ")" @context.extra)?) @item)

(fun_def
	"fun" @context
	name: (_) @name
    .
    ("=" @context
    .
    (_) @context)?) @item

(macro_def
    "macro" @context
    name: (_) @name) @item

(module_def
    "module" @context
    name: (_) @name) @item

(enum_def
    "enum" @context
    name: (_) @name) @item

(annotation_def
    "annotation" @context
    name: (_) @name) @item

(lib_def
	"lib" @context
    name: (_) @name) @item

(type_def
	"type" @context
	name: (constant) @name) @item

(c_struct_def
	"struct" @context
    name: (_) @name) @item

(c_struct_fields
    (identifier) @name
    ":" @context
    type: (_) @context) @item

(union_def
	"union" @context
    name: (_) @name) @item

(union_fields
  (identifier) @name
  ":" @context
  type: (_) @context) @item

(alias
    "alias" @context
    name: (_) @name) @item

(const_assign
    lhs: (_) @name) @item

(enum_def
	body: (expressions
    	(constant) @name @item))

(call
    method: (_) @context
    arguments: (_) @name
    (#match? @context "^(class_)?(getter|setter|property)[?!]?$")) @item

(call
    method: (_) @context
    arguments: (argument_list
        (constant) @name)
    (#match? @context "record")) @item
