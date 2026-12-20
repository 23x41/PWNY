# Set up your board

You need a Linux computer with a 64-bit Intel or AMD processor, and about ten minutes.

## Install the tools

Pwny uses four things that other people made:

| Tool | What it does | Needed for |
|---|---|---|
| Rust 1.82 or newer | builds the compiler | everything |
| `nasm` | turns assembly into machine code | everything |
| `ld` | finishes Linux programs | Linux programs |
| `qemu-system-x86_64` | a virtual PC | programs with no operating system |

On {ix:installing}Debian, Ubuntu, Kali and similar systems, this installs all but Rust:

```sh norun
$ sudo apt install git nasm binutils qemu-system-x86
```

`binutils` is the package that contains `ld`. On other systems the packages have the same or similar names.

Now check whether you have {ix:Rust}Rust, and which version:

```sh norun
$ cargo --version
```

If the command isn't found or the version is below 1.82, install Rust by following the instructions at `https://rustup.rs`.

## Get Pwny and build it

```sh norun
$ git clone https://github.com/23x41/PWNY.git
$ cd PWNY
$ cargo install --path .
```

The last command builds the compiler and puts it in `~/.cargo/bin`, so you can run {ix:`pwnyc`}`pwnyc` from any folder. Check that it worked:

```sh ok
$ pwnyc --help
```

!!! dubious "If `pwnyc` isn't found"
    Your shell doesn't look in `~/.cargo/bin` yet. Run `export PATH="$HOME/.cargo/bin:$PATH"` and try again. To make it permanent, add that line to the file `~/.zshrc` if your shell is zsh, or `~/.bashrc` if it is bash.

## Check that everything works

The project comes with a large set of tests. Run them in the `PWNY` folder:

```sh norun
$ cargo test
```

Every line that starts with `test result` should say `ok`. Some of the tests start virtual PCs, so they need QEMU. One checks every program in this manual, so it needs Python 3.

## Set up your editor

Any text editor works. No editor knows Pwny yet, but its shape is close to C, so choosing C for `.pwny` files gives you matching brackets and sensible indenting. Ignore any errors the editor reports: it thinks it's reading C.

!!! good "Staying up to date"
    To get the newest version later, run `git pull` in the `PWNY` folder, then `cargo install --path .` again.
