# Functions

A function is a piece of program with a name. Write it once, then use it wherever you need it.

## Writing one

```pwny want="25"
play square_of(white rook n) -> white rook {
    checkmate n * n;
}

opening {
    print_int(square_of(5));
}
```

- {ix:`play`}`play` starts a {ix:function}function, and its name comes next.
- In the parentheses are its {ix:parameter}**parameters**: the values it needs, each with a type.
- {ix:`->` (result type)}`-> white rook` is the type of its **result**.
- {ix:`checkmate`}`checkmate` ends the function and gives back the result.

Functions go outside `opening` and outside each other, in any order. You can use one above the place where it's written.

## Functions without a result

If there is nothing to give back, leave out the arrow. The function ends after its last line, or sooner with a plain `checkmate;`:

```pwny want="0-1\n1/2-1/2"
play print_result(white rook points) {
    check (points == 1) { print("1-0\n"); checkmate; }
    check (points == -1) { print("0-1\n"); checkmate; }
    print("1/2-1/2\n");
}

opening {
    print_result(-1);
    print_result(0);
}
```

## Every path needs a result

If a function promises a result, each way through it has to end in a `checkmate` with a value. The compiler checks that for you:

```pwny paths.pwny fail
play sign(white rook n) -> white rook {
    check (n > 0) { checkmate 1; }
    check (n < 0) { checkmate -1; }
}

opening { print_int(sign(5)); }
```

What if `n` is 0? The function has no answer. Adding `checkmate 0;` as its last line fixes it.

## Parameters are copies

A function gets its own {ix:parameter, as a copy}copy of each value. It can change the copy without touching the original:

```pwny want="3 10"
play countdown(white rook n) {
    n = n - 7;
    print_int(n);
}

opening {
    white rook n = 10;
    countdown(n);
    print(" ");
    print_int(n);
}
```

When a function *should* change your variable, give it the variable's address instead. {ref:queens} shows how.

## What you can pass

Numbers, kings, boards and queens can all be parameters and results. {ix:array, passing to a function}Whole arrays and whole pieces can't. Pass a queen that points to them:

```pwny want="9"
play total(queen<white rook> values, white rook length) -> white rook {
    white rook sum = 0;
    white rook i = 0;
    perpetual (i < length) {
        sum = sum + values[i];
        i = i + 1;
    }
    checkmate sum;
}

opening {
    white rook[3] points = [1, 3, 5];
    print_int(total(&points[0], 3));
}
```

## Functions that call themselves

A function may call itself. That's {ix:recursion}**recursion**, and it fits problems that contain a smaller version of themselves. The factorial of 10 is 10 times the factorial of 9:

```pwny want="3628800"
play factorial(white rook n) -> white rook {
    check (n <= 1) { checkmate 1; }    // the smallest problem: we know the answer
    checkmate n * factorial(n - 1);    // otherwise, make the problem smaller
}

opening {
    print_int(factorial(10));
}
```

Each call needs some memory until it finishes, on the {ix:stack}stack. Linux normally gives a program 8 MiB of it, which is enough for tens of thousands of calls inside each other. A recursion that never reaches its smallest problem uses it all up and crashes:

```sh norun
Segmentation fault (core dumped)
```

!!! good "Small functions win"
    A function that does one thing is easier to name, to test and to reuse. If you can't find a good name for it, it may be doing two things.

```exercises
fn-max | Write `max(a, b)`, which gives back the larger of two numbers, and use it to find the largest of three.
fn-power | Write `power(base, exponent)` with a loop. Then write it again with recursion.
fn-digits | Write a function that adds up the digits of a number. For 1337 the answer is 14.
```
