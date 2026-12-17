(function_definition
  declarator: (function_declarator
    declarator: (identifier) @name)) @item

(struct_specifier
  "struct" @context
  name: (type_identifier) @name) @item

(preproc_function_def
  "#define" @context
  name: (identifier) @name) @item

(namespace_definition
  "namespace" @context
  name: (identifier) @name) @item
