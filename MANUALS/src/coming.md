# If you know another language

You can skip most of this manual if you already program. Here is what's different, and what your favorite word is called.

## Your word in Pwny

{ix:C}{ix:Python}{ix:Rust, the language}If you use one of these words by accident, `pwnyc` tells you the Pwny one.

<div class="wide" markdown="1">

| You know | Pwny |
|---|---|
| `if` | `check` |
| `elif` `elsif` `elseif` | `else check` |
| `while` `for` `loop` | `perpetual` |
| `break` | `draw` |
| `continue` | `tempo` |
| `return` | `checkmate` |
| `fn` `func` `function` `def` | `play` |
| `main` | `opening` |
| `struct` `class` | `piece` |
| `const` `constexpr` `final` | `book` |
| `null` `NULL` `nullptr` `nil` `None` | `vacant` |
| `bool` `boolean` | `king` |
| `char` `byte` `u8` | `black pawn` |
| `int` `i32` | `white bishop` |
| `long` `i64` | `white rook` |
| `u64` | `black rook` |
| `swap` | `castle` |
| `panic` `abort` | `resign` |
| `println` `printf` `puts` | `print` |

</div>

## If you know C

```code
long sum(long *values, long n) {                 // C
    long total = 0;
    for (long i = 0; i < n; i++) total += values[i];
    return total;
}
```

```pwny part id=sum
play sum(queen<white rook> values, white rook n) -> white rook {     // Pwny
    white rook total = 0;
    white rook i = 0;
    perpetual (i < n) { total = total + values[i]; i = i + 1; }
    checkmate total;
}
```

```pwny pre=sum hide quiet want="6"
opening { white rook[3] v = [1, 2, 3]; print_int(sum(&v[0], 3)); }
```

- There is no `++`, `+=` or `?:`, no `for`, `switch` or `goto`.
- Nothing converts by itself. Mixed types are an error.
- `&`, `^` and <code>&#124;</code> are worked out *before* comparisons.
- Going past the largest number wraps around for signed numbers too. It's never undefined.
- Arrays don't turn into pointers. Write `&list[0]`.
- `p.field` works for a pointer, so there is no `->` for fields.
- `&p[1]` moves a pointer. `p + 1` is an error.
- Declarations read from left to right: `queen<white rook>[4]` is an array of 4 pointers.
- Functions can be in any order, and there are no headers and no preprocessor.

## If you know Rust

- Braces and types look familiar, but there is no borrow checker. A `queen` is like a raw pointer, and keeping it valid is up to you.
- All variables can be changed. `book` is like `const`.
- Whole arrays and pieces are copied when you assign them, as if everything was `Copy`.
- There are no enums, generics, traits, closures or modules.
- `checkmate` is needed for every result. The last expression isn't returned by itself.
- Numbers always wrap, as with `wrapping_add`.
- Indexes of arrays are checked. Indexes through a queen aren't.

## If you know Python

- You choose a type for every variable, and it never changes.
- Blocks use `{ }`, and each statement ends with `;`. Indentation is only for people.
- Whole numbers have limits. Going past them wraps around ({ref:numbers}).
- `/` gives a whole number, like `//` in Python, but it rounds toward zero: `-7 / 2` is -3.
- Arrays have a fixed length, and there are no lists, dictionaries or objects.
- `print` doesn't add a new line, and it takes one string.
- A program is compiled once and then runs on its own. It's usually many times faster.
