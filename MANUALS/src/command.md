# The pwnyc command

`pwnyc` takes one source file and makes one result. It has three options.

{ix:`pwnyc`, options}This is its whole help text:

```sh ok
$ pwnyc --help
```

## Options

<div class="wide" markdown="1">

| Option | What it does |
|---|---|
| (none) | Makes a Linux program next to the source: `game.pwny` becomes `game`. |
| {ix:`-o`}`-o NAME` | Uses another name or folder for the result. |
| {ix:`-S`}`-S` | Writes the assembly instead: `game.asm`. This doesn't need `nasm` or `ld`. |
| {ix:`--bare`}`--bare` | Makes a disk image that starts a PC: `game.img`. With `-S`, it writes the assembly of that. |
| {ix:`--task`}`--task` | Makes a program for PwnSlopSy: `game.task` ({ref:pwnslopsy}). |
| `-h` or `--help` | Shows the help above. |

</div>

Options can come before or after the file name.

## Results and messages

- The {ix:exit status}exit status is 0 if the program was built and 1 if it wasn't. So `pwnyc game.pwny && ./game` runs the program only if it was built.
- If there are blunders, nothing is written, and an older result stays as it was.
- Warnings don't change the exit status.
- `pwnyc` shows at most 20 blunders at once, and says how many more there are.
- In a terminal, messages are in color. {ix:color, in messages}Set `NO_COLOR` to turn that off: `NO_COLOR=1 pwnyc game.pwny`.

## Running a disk image

{ix:QEMU}{ref:bare} explains this command:

```sh norun
$ qemu-system-x86_64 -cpu max -drive format=raw,file=game.img -serial stdio
```

| Useful additions | What they do |
|---|---|
| `-serial stdio` | shows what `print` sends to the serial port |
| `-no-reboot` | stops after a crash and doesn't start over |
| `-m 256M` | gives the PC 256 MiB of memory |
| `-display none` | opens no window, if you only need the serial port |
