# Your first program

Write it, compile it, run it. Then break it on purpose, because you'll read many error messages and they're easier once you know how.

## Write it

Make a file called `hello.pwny` with this in it:

```pwny hello.pwny save quiet
opening {
    print("1. e4\n");
}
```

## Compile it and run it

```sh ok
$ pwnyc hello.pwny
$ ./hello
```

`pwnyc` printed nothing, which means it had nothing to complain about. It made a program called {ix:compiling}`hello`, next to your file. `./hello` runs it.

That's the whole routine: **edit, compile, run**. Once it feels familiar, do the last two in one go. The `&&` means "only if that worked":

```sh ok
$ pwnyc hello.pwny && ./hello
```

## What each part means

{ix:`opening`}`opening { ... }`
:   Where every program starts. A program has exactly one. Everything between `{` and `}` runs from top to bottom.

{ix:`print`}`print("...");`
:   Puts text on the screen. The text goes between quotes.

{ix:`\n` (new line)}`\n`
:   Ends the line. Without it, whatever is printed next continues on the same line.

`;`
:   Ends a statement, like the period at the end of a sentence.

Anything after {ix:comments}`//` on a line is a comment. The compiler skips it, so use it for notes to yourself:

```pwny body
    print("1. e4 e5\n");
    print("2. Nf3"); // no \n here, so the next print continues this line
    print(" Nc6\n");
```

## How a program ends

When the last line has run, the program stops. You can also stop it sooner with {ix:`checkmate`}`checkmate` and a number:

```pwny mate.pwny save exit=42
opening {
    checkmate 42;
}
```

The number is the program's {ix:exit status}**exit status**. Other programs can read it to find out how things went. Your shell keeps the last one in `$?`:

```sh
$ pwnyc mate.pwny
$ ./mate
$ echo $?
```

By tradition, 0 means that all went well, and anything else means that something didn't. A program that reaches the end of its `opening` gives 0.

## Break it on purpose

Remove the semicolon after `print(...)` and compile again:

```pwny oops.pwny fail
opening {
    print("1. e4\n")
}
```

{ix:error messages}Every message has the same five parts:

```drawing anatomy
```

Two things are worth remembering:

- **Fix the first message first.** One mistake can cause others, and they go with it.
- **A blunder means nothing is built.** An older program stays as it was.

```exercises
first-three | Print the first three moves of a game, each on its own line, using a single `print`.
first-status | Write a program that prints nothing and has the exit status 7. Check it with `echo $?`.
first-break | What does `pwnyc` say if you write `prnt` instead of `print`?
```
