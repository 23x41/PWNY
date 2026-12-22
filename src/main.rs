use std::io::IsTerminal;
use pwnyc::Target;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{env, fs};

/// More blunders than this are counted but not shown.
const MAX_SHOWN: usize = 20;

const USAGE: &str = "usage: pwnyc FILE.pwny [-o OUTPUT] [-S] [--bare | --task]
  -o OUTPUT  where to write the result (default: FILE without .pwny)
  -S         write assembly (FILE.asm) instead of a program
  --bare     make a disk image (FILE.img) that starts a PC by itself
  --task     make a program for PwnSlopSy (FILE.task)";

struct Options {
    input: PathBuf,
    output: PathBuf,
    assembly_only: bool,
    target: Target,
}

fn main() -> ExitCode {
    if env::args().skip(1).any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    // Long expressions make deep syntax trees, so compile with a roomy stack.
    let compile = || options().and_then(|o| run(&o));
    let result = std::thread::Builder::new()
        .stack_size(pwnyc::STACK_SIZE)
        .spawn(compile)
        .map_err(|e| format!("could not start the compiler: {e}"))
        .and_then(|t| t.join().unwrap_or_else(|_| Err("pwnyc crashed: this is a bug".into())));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{}", message.trim_end());
            ExitCode::FAILURE
        }
    }
}

fn options() -> Result<Options, String> {
    let (mut input, mut output, mut assembly_only) = (None, None, false);
    let mut target = Target::Linux;
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "-S" {
            assembly_only = true;
        } else if arg == "--bare" {
            target = Target::Bare;
        } else if arg == "--task" {
            target = Target::Task;
        } else if arg == "-o" {
            output = Some(PathBuf::from(args.next().ok_or("-o needs a file name")?));
        } else if arg.to_string_lossy().starts_with('-') {
            return Err(format!("unknown option {}\n{USAGE}", arg.to_string_lossy()));
        } else if input.replace(PathBuf::from(arg)).is_some() {
            return Err(format!("only one source file is supported\n{USAGE}"));
        }
    }
    let input = input.ok_or(USAGE)?;
    if input.extension().is_none_or(|e| e != "pwny") {
        return Err(format!("{} is not a .pwny file", input.display()));
    }
    let extension = match (assembly_only, target) {
        (true, _) => "asm",
        (false, Target::Linux) => "",
        (false, Target::Bare) => "img",
        (false, Target::Task) => "task",
    };
    let output = output.unwrap_or_else(|| input.with_extension(extension));
    // Compare real paths so `./a.pwny` and links to the source are caught too.
    if let (Ok(a), Ok(b)) = (input.canonicalize(), output.canonicalize()) {
        if a == b {
            return Err("the output would overwrite the source file".into());
        }
    }
    Ok(Options { input, output, assembly_only, target })
}

fn run(options: &Options) -> Result<(), String> {
    let (asm, programs) = compile(&options.input, options.target)?;
    if options.assembly_only {
        return write(&options.output, &asm);
    }

    let dir = env::temp_dir().join(format!("pwnyc-{}", std::process::id()));
    fs::create_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let result = build(&dir, &asm, &programs, options);
    let _ = fs::remove_dir_all(&dir);
    result
}

/// The assembly for a file, and the programs that it carries. Shows warnings right away.
fn compile(input: &Path, target: Target) -> Result<(String, Vec<PathBuf>), String> {
    let name = input.display().to_string();
    let source = fs::read_to_string(input).map_err(|e| format!("{name}: {e}"))?;
    let color = std::io::stderr().is_terminal() && env::var_os("NO_COLOR").is_none();
    let read = |path: &Path| fs::read_to_string(path).map_err(|e| e.to_string());
    let (source, result) = pwnyc::compile(input, &source, target, &read);
    let (asm, warnings) = result.map_err(|blunders| {
        let shown = blunders.iter().take(MAX_SHOWN);
        let mut text: String = shown.map(|d| d.render(&source, color) + "\n").collect();
        let count = blunders.len();
        if count > MAX_SHOWN {
            text += &format!("and {} more\n", count - MAX_SHOWN);
        }
        text + &format!("{count} blunder{}, nothing was built", if count == 1 { "" } else { "s" })
    })?;
    for warning in warnings {
        eprintln!("{}", warning.render(&source, color));
    }
    Ok((asm, source.programs))
}

fn build(dir: &Path, asm: &str, programs: &[PathBuf], options: &Options) -> Result<(), String> {
    // Each program that this one carries becomes a file that its assembly includes.
    let results: Vec<Result<(), String>> = std::thread::scope(|scope| {
        let mut threads = Vec::new();
        for (id, path) in programs.iter().enumerate() {
            let work = move || {
                let (asm, _) = compile(path, Target::Task)?;
                let file = dir.join(format!("program_{id}.asm"));
                write(&file, &asm)?;
                tool(Command::new("nasm").args(["-O1", "-f", "bin", "-o"]).arg(file.with_extension("")).arg(&file))
            };
            threads.push(std::thread::Builder::new().stack_size(pwnyc::STACK_SIZE).spawn_scoped(scope, work));
        }
        let crashed = || Err("pwnyc crashed: this is a bug".into());
        threads.into_iter().map(|t| t.map_or_else(|e| Err(e.to_string()), |t| t.join().unwrap_or_else(|_| crashed()))).collect()
    });
    results.into_iter().collect::<Result<(), String>>()?;
    let (asm_file, object) = (dir.join("out.asm"), dir.join("out.o"));
    let output = &options.output;
    write(&asm_file, asm)?;
    // By default nasm makes many passes to shorten jumps, which takes minutes on huge programs.
    if options.target == Target::Task {
        let image = dir.join("out.task");
        tool(Command::new("nasm").args(["-O1", "-f", "bin", "-o"]).arg(&image).arg(&asm_file))?;
        fs::copy(&image, output).map_err(|e| format!("{}: {e}", output.display()))?;
        return Ok(());
    }
    if options.target == Target::Bare {
        let image = dir.join("out.img");
        let mut nasm = Command::new("nasm");
        nasm.args(["-O1", "-f", "bin", "-i"]).arg(dir).arg("-o").arg(&image).arg(&asm_file);
        tool(&mut nasm)?;
        // The boot sector comes on top of the program itself.
        let size = fs::metadata(&image).map_err(|e| format!("{}: {e}", image.display()))?.len();
        if size > pwnyc::MAX_BARE_SIZE + 512 {
            let limit = pwnyc::MAX_BARE_SIZE;
            return Err(format!("the program is too big to boot: {size} bytes, limit {limit}"));
        }
        fs::copy(&image, output).map_err(|e| format!("{}: {e}", output.display()))?;
        return Ok(());
    }
    tool(Command::new("nasm").args(["-O1", "-f", "elf64", "-i"]).arg(dir).arg("-o").arg(&object).arg(&asm_file))?;
    tool(Command::new("ld").arg("-o").arg(output).arg(&object))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn tool(command: &mut Command) -> Result<(), String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let out = command.output().map_err(|e| format!("could not run {name}: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    Err(format!("{name} failed:\n{}", String::from_utf8_lossy(&out.stderr)))
}
