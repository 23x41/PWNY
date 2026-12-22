# The grammar

This is the exact shape of every Pwny program, for people who write tools or want to settle an argument.

{ix:grammar}How to read it: text in quotes stands for itself. `A | B` is one or the other, `[ A ]` is optional, and `{ A }` is any number of times, also none.

```code
program     = { import } { piece | book | global | function | opening } ;
                                                     one opening in all files together
import      = "import" STRING [ "to" NAME ] ";" ;
opening     = "opening" block ;
function    = "play" NAME "(" [ params ] ")" [ "->" type ] block ;
params      = type NAME { "," type NAME } [ "," ] ;
piece       = "piece" NAME "{" type NAME ";" { type NAME ";" } "}" ;
book        = "book" type NAME "=" expr ";" ;
global      = type NAME "=" expr ";" ;

type        = element { "[" INT "]" } ;
element     = ( "white" | "black" ) ( "pawn" | "knight" | "bishop" | "rook" )
            | "king" | "board" | "queen" "<" type ">" | NAME ;

block       = "{" { statement } "}" ;
statement   = type NAME "=" expr ";"
            | expr "=" expr ";"
            | expr ";"                                         a call or an asm
            | "check" "(" expr ")" block [ "else" ( block | check statement ) ]
            | "perpetual" "(" expr ")" block
            | "castle" "(" expr "," expr ")" ";"
            | "draw" ";" | "tempo" ";"
            | "checkmate" [ expr ] ";"
            | "resign" STRING ";" ;

expr        = expr binary expr | unary ;                       see the order below
unary       = ( "-" | "!" | "~" | "*" | "&" ) unary | postfix ;
postfix     = primary { "[" expr "]" | "." NAME } ;
primary     = INT | LETTER | STRING | SQUARE | "true" | "false" | "vacant"
            | NAME | NAME "(" [ list ] ")"
            | "(" expr ")"
            | "{" [ list ] "}"                                 a board
            | "[" list "]" | "[" expr ";" INT "]"              an array
            | NAME "{" NAME ":" expr { "," NAME ":" expr } [ "," ] "}"
            | ( "promote" | "underpromote" ) expr "to" type
            | asm ;
list        = expr { "," expr } [ "," ] ;
asm         = "asm" "(" STRING { STRING } { "," NAME ":" expr } [ "," ] ")"
              [ "to" type ] ;
```

## The small parts

```code
NAME        a letter or _, then letters, digits and _; not a reserved word or square
SQUARE      a to h, then 1 to 8
INT         digits, or 0x and hexadecimal digits; _ may stand between them
LETTER      'x' with one ASCII character or an escape
STRING      "..." on one line, in UTF-8, with escapes
escapes     \n  \t  \0  \\  \'  \"
comment     // to the end of the line
```

## The order of binary operators

From the loosest to the tightest. All of them group from left to right, and comparisons can't be chained.

```code
||    &&    == != < <= > >= in    |    ^    &    << >>    + -    * / %
```

The specification, `docs/spec.md` in the project, says precisely what each part means.
