# Talking to the processor

Assembly is the language right above the processor's own numbers. With `asm` you can put a few lines of it inside a Pwny program, for the things Pwny can't say itself.

You need it less than you might think. Good reasons are calling Linux, talking to hardware, and special instructions. "It might be faster" usually isn't one.

## The shape

{ix:`asm`}This asks the processor for its brand, with an instruction called `cpuid`:

```pwny quiet
opening {
    white rook first = asm("cpuid" "mov eax, ebx", rax: 0) to white rook;
    black pawn[9] text = [0; 9];
    queen<white rook> start = underpromote &text[0] to queen<white rook>;
    *start = first;
    print(&text[0]);         // "Genu" for Intel, "Auth" for AMD
}
```

An `asm` has three parts:

1. **The code**: one string for each line, in the style of the assembler `nasm`.
2. **The inputs**: {ix:registers}registers to fill before the code runs, like `rax: 0`.
3. **The result**, if you want one: `to` and a type. Pwny takes it from the register `rax`.

A {ix:register}**register** is a place inside the processor that holds 64 bits. There are only a few, and nearly every instruction works on them. You can use these as inputs:

`rax` `rbx` `rcx` `rdx` `rsi` `rdi` `r8` `r9` `r10` `r11` `r12` `r13` `r14` `r15`

Without `to`, an `asm` is a statement of its own. With it, it's a value and can go anywhere a value can.

## A first useful one

`rdtsc` reads a counter that goes up at a steady rate, billions of times a second. It's the quickest clock there is:

```pwny quiet
play ticks() -> black rook {
    // The answer comes in two halves: the high one in rdx, the low one in rax.
    checkmate asm("rdtsc" "shl rdx, 32" "or rax, rdx") to black rook;
}

opening {
    black rook before = ticks();
    print("How long does this take?\n");
    black rook after = ticks();
    check (after > before) {
        print_int(underpromote after - before to white rook);
        print(" ticks\n");
    }
}
```

## Asking Linux

{ix:system calls}A program on Linux can't touch the keyboard, the screen or files by itself. It asks Linux with a **system call**. You put the number of the call in `rax` and its inputs in `rdi`, `rsi`, `rdx`, `r10`, `r8` and `r9`, in this order. Then you run `syscall`:

```pwny want="Hi!"
opening {
    asm("syscall", rax: 1, rdi: 1, rsi: "Hi!", rdx: 3);
}
```

This is call 1, `write`: to file number 1 (the normal output), from this address, 3 bytes. In the end, `print` does the same thing.

<div class="wide" markdown="1">

| `rax` | Call | `rdi` | `rsi` | `rdx` | Result |
|---|---|---|---|---|---|
| 0 | read | file number | where to put it | how many bytes at most | how many bytes came |
| 1 | write | file number | where it is | how many bytes | how many bytes went |
| 2 | open | name | 0 to read | 0 | a file number |
| 3 | close | file number | | | 0 |
| 35 | nanosleep | address of the time | 0 | | 0 |
| 39 | getpid | | | | this program's number |
| 60 | exit | exit status | | | never comes back |
| 228 | clock_gettime | 1 for a steady clock | where to put it | | 0 |

</div>

File 0 is the normal input, 1 the normal output, and 2 the error output. A negative result means that the call failed. The complete list is in the Linux manual: `man 2 syscalls`.

## The rules

The compiler doesn't look inside your assembly. It trusts you to keep these rules:

- You may change any register except **`rbp`** and **`rsp`**. Pwny uses those two to find your variables.
- If you use `std`, use `cld` before the end. The direction flag must be clear.
- Labels start with a dot, like `.again`. Don't start one with `.L`, `.D` or `.E`, because the compiler uses those.

This one has a label. It adds up the numbers from `rcx` down to 1:

```pwny want="5050"
play sum_to(white rook n) -> white rook {
    checkmate asm(
        "xor eax, eax"          // rax = 0
        ".again:"
        "add rax, rcx"
        "dec rcx"
        "jnz .again",           // until rcx is 0
        rcx: n) to white rook;
}

opening { print_int(sum_to(100)); }
```

!!! blunder "A mistake here has no safety net"
    Wrong assembly can crash the program or quietly give wrong numbers. Keep each `asm` short, in a function of its own, and test it.

## Looking at what the compiler writes

{ix:`-S`}`pwnyc game.pwny -S` writes the assembly of your program into `game.asm`. This function:

```pwny asm from="fn_double:" to="; write rdx"
play double(white rook n) -> white rook {
    checkmate n + n;
}

opening { print_int(double(21)); }
```

You don't need to understand all of it to learn something:

- {ix:calling convention}A function `name` is called `fn_name`.
- Parameters are on the {ix:stack}stack. The caller puts them there from right to left, so the first is at `[rbp + 16]`, the second at `[rbp + 24]`, and so on.
- `[rbp - 8]` and below are the function's own variables.
- The result goes back in `rax`.

There is no optimizer yet, so the sum is stored and loaded again right away.

```exercises
asm-pid | Linux gives every running program a number. Print yours.
asm-swap | The instruction `bswap rax` turns the order of 8 bytes around. Which number do you get from `bswap` with 1?
```
