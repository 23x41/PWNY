# Every message explained

Every message `pwnyc` and your programs can show is here, with its cause and its fix. The code under each one really causes that message: the build of this manual checks it.

Words in `backquotes` depend on your program. Use the search of your PDF reader, and leave those words out.

!!! good "Fix the first message first"
    Grammar mistakes are reported before everything else. Once they're fixed, `pwnyc` can look at names and types, so you may see new messages. That's progress.

## Reading the text

```message
code: print("1. e4);
says: this string is never closed
hint: add `"` on the same line
why: A string has to end on the line where it starts.
fix: Add the closing quote. For a line break inside the text, write `\n`.
```

```message
code: print("50\%");
says: unknown escape in string
hint: the escapes are \n \t \\ \" \' \0
why: A backslash starts a special letter, and this one doesn't exist.
fix: Remove the backslash. If you want to print one, write `\\`.
```

```message
code: black pawn c = 'ab';
says: this is not a letter
why: Single quotes hold exactly one plain character. Letters like `é` or `♞` don't fit in one byte.
fix: Use double quotes for longer text or other symbols.
```

```message
code: white rook n = 12abc;
says: `12abc` is not a valid number
why: It starts like a number, but has letters in it. Names can't start with a digit.
fix: Correct the number, or start the name with a letter.
```

```message
code: black rook n = 99999999999999999999;
says: `99999999999999999999` does not fit in 64 bits
why: The largest number there is has 20 digits: 18,446,744,073,709,551,615.
fix: Use a smaller number.
```

```message
code: white rook n = 5 @ 3;
says: `@` is not part of Pwny
why: This sign has no meaning outside of strings and comments.
fix: Remove it. If you pasted the code from a web page, look for curly quotes or odd dashes.
```

```message whole
code: import "score.pwny";\n opening { }
says: can't import `score.pwny`: No such file or directory (os error 2)
hint: the path starts at the folder of this file
why: There is no such file, or it's in another folder.
fix: Check the name. For a file in a folder next to this one, write `"lib/score.pwny"`.
```

```message whole
code: import "notes.txt";\n opening { }
says: `notes.txt` is not a .pwny file
why: Only Pwny source files can be imported.
fix: Import a file whose name ends in `.pwny`.
```

```message whole
code: import "game.pwny" to GAME;\n opening { print(GAME); }
says: a program for PwnSlopSy can't carry others
hint: to use what is in the file, leave out `to` and the name
why: `import ... to` puts a program for PwnSlopSy into this one, and that can't have another one inside.
fix: Usually you want `import "game.pwny";`, which joins the files.
```

```message whole
code: opening { }\n import "score.pwny";
says: this `import` is in the wrong place
hint: write `import "file.pwny";` before everything else in the file
why: Something comes before this `import`, or it isn't written as in the hint.
fix: Move it to the top of the file.
```

## Grammar

```message
code: print("1. e4")
says: expected `;`, found `}`
why: The most common message of all. The grammar needs one thing here and found another.
fix: Look at the marked place and just before it. Usually a `;`, `)` or `}` is missing.
```

```message
code: white rook n;
says: expected `=`, found `;`
hint: variables need a starting value
why: A variable without a value would hold leftovers from memory.
fix: Give it one: `white rook n = 0;`.
```

```message
code: white rook n = 1;\n check (n = 1) { print("one"); }
says: expected `)`, found `=`
hint: use `==` to compare
why: One `=` stores a value. A condition needs `==`.
fix: Write `n == 1`.
```

```message
code: black pawn e4 = 5;
says: expected a variable name, found `e4`
hint: `e4` is a square
why: The names `a1` to `h8` are taken by the squares.
fix: Choose a longer name.
```

```message
code: white rook check = 1;
says: expected a variable name, found `check`
hint: `check` is a Pwny keyword
why: Pwny's own words can't be names.
fix: Choose another name. {ref:words} lists all the words that are taken.
```

```message
code: while (true) { draw; }
says: `while` is not a Pwny word
hint: in Pwny this is `perpetual`
why: This is a word from another language, and `pwnyc` recognized it.
fix: Use the word from the hint. {ref:coming} has the whole list.
```

```message
code: bishop n = 3;
says: this piece needs a color
hint: write `white bishop` (signed) or `black bishop` (unsigned)
why: Numbers are white if they can be negative, and black if they can't.
fix: Write `white bishop` or `black bishop`.
```

```message
code: white rook n = 5;\n check (0 < n < 8) { print("yes"); }
says: comparisons can't be chained
hint: join two comparisons with `&&`
why: This would compare the answer of `0 < n`, a `king`, with 8.
fix: Write `0 < n && n < 8`.
```

```message
code: white rook[0] list = [1];
says: an array needs at least one value
why: An array of length 0 has nothing in it.
fix: Use a length of 1 or more.
```

```message whole
code: piece Empty { }\n opening { }
says: a piece needs at least one field
why: A piece without fields holds nothing.
fix: Add a field, or remove the piece.
```

```message whole
code: opening { }\n opening { }
says: a program can only have one `opening`
why: There is only one place where a program can start.
fix: Put everything in one `opening`, or turn one of them into a function with `play`.
```

```message whole
code: play hello() { print("hi\n"); }
says: expected `opening`, found the end of the file
hint: every program starts with `opening { ... }`
why: The program has functions but no place to start.
fix: Add an `opening`.
```

```message deep
code: white rook n = DEEP;
says: this is nested too deeply
why: There are more than 1,000 parentheses or blocks inside each other. People don't write this, but programs that write programs do.
fix: Split the expression into several variables.
```

## Names

```message
code: white rook total = 5;\n print_int(totl);
says: no variable named `totl`
hint: did you mean `total`?
why: No variable or book value of this name can be seen from here. It may be misspelled, defined in another function, or made inside a block that has ended.
fix: Correct the name, or make the variable in an outer block.
```

```message
code: prnt("hi");
says: no function named `prnt`
hint: did you mean `print`?
why: There is no `play` with this name.
fix: Correct the name, or write the function.
```

```message whole
code: opening { Mvoe m = Mvoe { from: e2 }; }
says: no piece named `Mvoe`
why: There is no `piece` with this name.
fix: Correct the name, or describe the piece.
```

```message
code: white rook n = 1;\n white rook n = 2;
says: `n` is already declared in this block
why: Two variables in one block can't have the same name.
fix: To change the first one, leave out the type: `n = 2;`. Otherwise, choose another name.
```

```message whole
code: play f() { }\n play f() { }\n opening { f(); }
says: `f` is already defined
why: Two functions, pieces or book values have the same name.
fix: Rename one of them.
```

```message whole
code: play print() { }\n opening { print(); }
says: `print` is built in
why: `print`, `print_int`, `count` and `first` already exist.
fix: Choose another name.
```

```message whole
code: piece Move { black pawn to; black pawn to; }\n opening { }
says: `to` is already a field
why: Two fields of a piece have the same name.
fix: Rename one of them.
```

```message whole
code: book white rook SIZE = 8;\n opening { SIZE = 9; }
says: `SIZE` is a book value
hint: book values never change
why: A `book` value is fixed when the program is compiled.
fix: Use a variable if it has to change.
```

## Types

```message
code: white rook total = 1;\n white bishop n = 2;\n total = total + n;
says: expected a `white rook`, found a `white bishop`
hint: write `promote ... to white rook`
why: Pwny never converts by itself, and here two types don't match.
fix: Convert one side. The hint says how.
```

```message
code: black pawn small = 300;
says: 300 does not fit in a `black pawn`
hint: it holds 0 to 255
why: The number is too big or too small for the type it has to have here.
fix: Use a bigger type, or a number that fits.
```

```message
code: white rook n = 1;\n black rook m = promote n to black rook;
says: a `white rook` can't be promoted to a `black rook`
hint: use `underpromote`, which may change the value
why: `promote` only does conversions that always keep the number. A negative white number has no black form.
fix: Use `underpromote` if you know that the number fits.
```

```message
code: black pawn n = 1;\n white rook m = underpromote n to white rook;
says: a `black pawn` can't be underpromoted to a `white rook`
hint: use `promote`
why: This goes to a bigger type, so nothing can get lost.
fix: Use `promote`.
```

```message
code: board b = {e4};\n b = b + b;
says: `+` doesn't work on a `board`
why: Not every operator works on every type. Boards have <code>&#124;</code>, `&`, `^` and `~`, but no math.
fix: To add squares, use <code>&#124;</code>. To remove them, use `& ~`.
```

```message
code: black rook n = underpromote vacant to black rook;
says: `vacant` needs a `queen` type here
why: Nothing here says which kind of queen this is.
fix: Store `vacant` in a variable with a type, or compare it with a queen. For the address 0, write 0.
```

```message
code: white rook n = vacant;
says: expected a `white rook`, found `vacant`
why: `vacant` is a queen that points nowhere. It isn't a number.
fix: For the number, write 0.
```

```message
code: white rook n = 5;\n print_int(*n);
says: expected a `queen`, found a `white rook`
why: `*` follows a queen, and this isn't one.
fix: Leave out the `*`.
```

```message
code: print(42);
says: `print` needs a string
hint: use `print_int` for numbers
why: `print` only takes text.
fix: Use `print_int`, and `promote` the number to `white rook` if it's smaller.
```

```message
code: white rook a = 1;\n white bishop b = 2;\n castle(a, b);
says: can't castle a `white rook` with a `white bishop`
why: Swapping needs two values of the same type.
fix: Convert one of them in a separate step.
```

## Values and places

```message
code: white rook n = [1, 2][0];
says: this value isn't stored anywhere
hint: use a variable, an array element, a field or `*pointer`
why: To change, swap, index or take the address of something, it needs a place in memory.
fix: Store the value in a variable first.
```

```message whole
code: book white rook SIZE = 8;\n opening { queen<white rook> p = &SIZE; print_int(*p); }
says: `SIZE` is a book value, so it isn't stored anywhere
why: Simple book values are put straight into the code, so they have no address. Book arrays and pieces do have one.
fix: Copy it into a variable and take the address of that.
```

```message
code: 1 + 2;
says: this value is never used
why: The statement works something out and throws it away.
fix: Store it, use it, or remove the line.
```

```message
code: board b = {e4, 64};
says: 64 is not a square
hint: squares are 0 to 63
why: A board has the squares 0 to 63.
fix: Use a number in that range.
```

```message whole
code: book black pawn N = count({e4});\n opening { }
says: this can't be worked out before the program runs
why: Book values are worked out while compiling, so they can't call functions or look at variables.
fix: Use a variable instead, or write the result as a number.
```

## Arrays and pieces

```message
code: white rook[3] list = [1, 2];
says: this array needs 3 values, not 2
why: The number of values must match the length.
fix: Add or remove values, or fill the array: `[0; 3]`.
```

```message
code: white rook[3] list = [0; 3];\n print_int(list[3]);
says: index 3 is outside the array
hint: its indexes are 0 to 2
why: Counting starts at 0, so the last place is one less than the length.
fix: Use a smaller index.
```

```message
code: white rook[3] list = [0; 3];\n king k = true;\n print_int(list[k]);
says: an index must be a number, not a `king`
why: Only whole numbers can pick a place in an array.
fix: Use a number.
```

```message
code: white rook n = 5;\n print_int(n[0]);
says: a `white rook` can't be indexed
why: `[ ]` works on arrays and queens only.
fix: Check the name. Is it the variable you meant?
```

```message
code: white rook n = [1, 2];
says: expected a `white rook`, found an array
why: One value is needed here, not a list.
fix: Use an array type, like `white rook[2]`.
```

```message
code: white rook n = underpromote [1, 2] to white rook;
says: an array can't be used here
why: An array in brackets can only fill something whose type is known: a variable, a field or a book value.
fix: Store it in a variable first.
```

```message
code: white rook[200000] list = [0; 200000];
says: `white rook[200000]` is too big
hint: the limit is 1048576 bytes
why: One array or piece can't be larger than 1 MiB.
fix: Use a shorter array, a smaller type, or several arrays.
```

```message whole
code: piece Link { white rook value; Link next; }\n opening { }
says: `Link` contains itself
hint: point to it with `queen<Link>`
why: A piece inside itself would be endlessly large.
fix: Make the field a queen: `queen<Link> next;`.
```

```message whole
code: piece Move { black pawn from; black pawn to; }\n opening { Move m = Move { from: e2 }; }
says: `to` has no value
hint: set every field of `Move`
why: A new piece needs a value for every field.
fix: Add the missing one.
```

```message whole
code: piece Move { black pawn from; black pawn to; }\n opening { Move m = Move { from: e2, from: e4 }; }
says: `from` is set twice
why: The same field, or the same register in `asm`, is in the list two times.
fix: Remove one of them.
```

```message whole
code: piece Move { black pawn from; black pawn to; }\n opening { Move m = Move { from: e2, too: e4 }; }
says: `Move` has no field named `too`
hint: did you mean `to`?
why: The piece doesn't have a field of this name.
fix: Correct the name, or add the field to the piece.
```

```message
code: white rook n = 5;\n n.size = 3;
says: a `white rook` has no fields
why: The dot works on pieces, and on queens that point to pieces.
fix: Check the name before the dot.
```

## Functions

```message whole
code: play add(white rook a, white rook b) -> white rook { checkmate a + b; }\n opening { print_int(add(1)); }
says: `add` takes 2 arguments, not 1
why: Every parameter needs a value, in order.
fix: Add or remove values.
```

```message whole
code: play sign(white rook n) -> white rook {\n     check (n > 0) { checkmate 1; }\n }\n opening { print_int(sign(5)); }
says: `sign` can end without a result
hint: every path needs a `checkmate value;`
why: There is a way through the function that gives no result. Here, that happens if `n` is 0 or less.
fix: Add a `checkmate` at the end.
```

```message whole
code: play f() -> white rook { checkmate; }\n opening { print_int(f()); }
says: `checkmate` needs a `white rook` here
why: The function promises a result.
fix: Add the value: `checkmate 0;`.
```

```message whole
code: play f() { checkmate 5; }\n opening { f(); }
says: this function has no result
hint: add `-> type` after its parameters
why: The function gives something back, but its first line doesn't say so.
fix: Add the type, like `play f() -> white rook`, or use a plain `checkmate;`.
```

```message whole
code: play f() { }\n opening { white rook n = f(); }
says: `f` has no result to use
why: The function doesn't give anything back, so there is nothing to store.
fix: Call it on a line of its own, or give it a result.
```

```message whole
code: play f(white rook[8] list) { }\n opening { }
says: functions can't take or return a whole `white rook[8]`
why: Arrays and pieces would have to be copied for each call.
fix: Take a queen instead, such as `queen<white rook> list`, and pass `&list[0]`.
```

```message
code: draw;
says: `draw` only works inside `perpetual`
why: `draw` and `tempo` are for loops, and there is no loop around this one.
fix: To leave a function, use `checkmate`.
```

## Assembly and bare metal

```message
code: asm("nop", rsp: 5);
says: `rsp` is not a register to set here
why: Either there is no register of this name, or it's `rsp` or `rbp`, which Pwny needs for itself.
fix: Use one of the registers from the hint.
```

```message
code: white rook[2] list = [1, 2];\n asm("nop", rax: list);
says: a `white rook[2]` doesn't fit in a register
hint: pass its address with `&`
why: A register holds 8 bytes.
fix: Pass the address: `rax: &list[0]`.
```

```message
code: white rook[2] list = asm("nop") to white rook[2];
says: a `white rook[2]` doesn't fit in `rax`
why: The result of `asm` comes from `rax`, which holds 8 bytes.
fix: Pass an address to the `asm` and store the results there.
```

```message
code: white rook n = asm("rdtsc");
says: this `asm` has no result to use
hint: write `asm(...) to type` to read `rax`
why: Without `to`, an `asm` doesn't give anything back.
fix: Add the type of the result: `asm("rdtsc") to white rook`.
```

```message
code: asm("nop\0");
says: assembly can't contain `\0`
why: A zero byte has no place in assembly text.
fix: Remove it.
```

```message whole bare
code: play console(white rook letter) { }\n opening { print("hi"); }
says: `console` has the wrong parameters or result
why: With `--bare`, `print` calls your `console` for each letter, so its shape is fixed. On Linux it can be any function.
fix: Start it with `play console(black pawn letter)`, or rename it if it's for something else.
```

```message whole bare
code: play resigned(white rook why) { }\n opening { resign "bye"; }
says: `resigned` has the wrong parameters or result
why: With `--bare`, `resign` calls your `resigned` after its message, without telling it anything.
fix: Start it with `play resigned()`, or rename it if it's for something else.
```

## Warnings

A warning doesn't stop the program from being built. Read it anyway: most of them point at a real mistake.

```message warn
code: white rook bonus = 5;
says: `bonus` is never read
hint: remove it, or start its name with `_` if that is on purpose
why: A value is stored here, but nothing uses it. Maybe another name is misspelled.
fix: Remove the variable, or call it `_bonus`.
```

```message warn
code: perpetual (true) {\n     draw;\n     print("hello?");\n }
says: this never runs: the code above always leaves
why: `draw`, `tempo`, `checkmate`, `resign` or an endless loop stands in front of it.
fix: Remove the code, or move it up.
```

```message warn
code: checkmate 256;
says: Linux keeps only 8 bits, so the exit status will be 0
why: An exit status goes from 0 to 255, and the rest is cut off.
fix: Use a number in that range.
```

```message warn whole
code: play f() -> queen<white rook> {\n     white rook n = 5;\n     checkmate &n;\n }\n opening { check (f() != vacant) { print("?"); } }
says: this variable is gone once the function ends
why: The address is still given back, but its memory will soon be used for something else.
fix: Let the caller make the variable and pass its address to the function.
```

## While your program runs

These come from your program, not from `pwnyc`. They start with `resigns at`, the file and the line. The program ends with exit status 1.

```message resign
code: white rook zero = 0;\n print_int(5 / zero);
says: division by zero
why: The right side of `/` or `%` was 0.
fix: `check` it first.
```

```message resign
code: white rook[3] list = [0; 3];\n white rook i = 3;\n print_int(list[i]);
says: index outside the array
why: The index was negative, or not smaller than the length.
fix: Check the condition of your loop. Should `<=` be `<`?
```

```message resign
code: queen<white rook> p = vacant;\n print_int(*p);
says: this queen is vacant
why: The program followed a queen that points nowhere.
fix: Compare it with `vacant` first.
```

```message resign
code: black pawn square = h8;\n board b = {square + 1};\n print_int(promote count(b) to white rook);
says: not a square
why: A number above 63 was used as a square, in braces or with `in`.
fix: Check that it's below 64 first.
```

```message resign
code: board b = {};\n print_int(promote first(b) to white rook);
says: no first square on an empty board
why: `first` was asked about a board with nothing in it.
fix: Compare the board with `{}` first.
```

Any other text after `resigns at` is the reason from a `resign` in the program itself.

`Segmentation fault` comes from Linux. {ref:debugging} lists its usual causes.

## From the tool itself

These are about files and options, not about your code.

<div class="wide" markdown="1">

| Message | Meaning and fix |
|---|---|
| `game.txt is not a .pwny file` | The name of the source file has to end in `.pwny`. |
| `only one source file is supported` | Give only the main file. It brings in the others with `import`. |
| `unknown option --fast` | See {ref:command} for the options there are. |
| `-o needs a file name` | Write the name after it: `-o game`. |
| `the output would overwrite the source file` | Choose another name after `-o`. |
| `game.pwny: No such file or directory` | The name is misspelled, or you're in another folder. |
| `could not run nasm` | It isn't installed ({ref:setup}). The same goes for `ld`. |
| `nasm failed` | The assembly in an `asm` has a mistake. The lines below it name the line where the `asm` starts, and what `nasm` didn't like. |
| `the program is too big to boot` | Programs for `--bare` can have almost 32 MiB. |
| `pwnyc crashed: this is a bug` | It really is. Please report it ({ref:debugging}). |

</div>
